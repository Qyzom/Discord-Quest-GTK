//! Autonomous quest completion.
//!
//! The engine runs on its own thread (spawned by the UI worker) and talks to
//! Discord exactly like the desktop client: enroll, then either `/video-progress`
//! for video quests or `/heartbeat` with a DM/voice stream key for desktop and
//! activity quests. When Discord marks a quest complete the reward is claimed.
//!
//! Everything is reported as [`EngineEvent`]s made of plain data, so the GTK
//! main loop can render them without ever touching a token.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use crate::core::api::{ApiError, DiscordApi};
use crate::core::config::{local_date_and_minutes, DailyStats};
use crate::core::log::LogEntry;
use crate::core::quest::{now_epoch, parse_rfc3339, Quest, Strategy, TaskChoice};
use crate::core::token::SecretToken;

/// Discord's own heartbeat cadence for desktop/activity quests.
const HEARTBEAT: Duration = Duration::from_secs(30);
/// Randomized heartbeat window for realistic pacing. Discord credits the wall
/// clock between beats, so a wider spread reduces robotic periodicity.
const HEARTBEAT_MIN_S: u64 = 28;
const HEARTBEAT_MAX_S: u64 = 52;
/// Delay before the first quest of a pass and between two quests.
const START_GAP_S: (u64, u64) = (45, 240);
/// Delay between enrolling and the first heartbeat/video tick, like loading.
const WARMUP_S: (u64, u64) = (15, 75);
const BETWEEN_QUESTS_S: (u64, u64) = (180, 600);
/// Delay between "Discord says completed" and the claim request.
const CLAIM_GAP_S: (u64, u64) = (45, 240);
/// Video progress ticks are 8–15 seconds for irregular player updates.
const VIDEO_TICK_MIN_MS: u64 = 8_000;
const VIDEO_TICK_MAX_MS: u64 = 15_000;
/// Give up on a quest after this much wall clock beyond its target.
const GRACE: Duration = Duration::from_secs(300);
/// Consecutive network failures before a job is abandoned.
const MAX_FAILURES: u32 = 5;

/// Human-like pacing for everything the engine schedules.
///
/// This is not an anti-detection guarantee — nothing on this side of the wire
/// is. It removes the loudest machine pattern instead: a quest that starts the
/// same second the app opens, beats exactly every 30.000 s until the target and
/// then goes dead. With `realistic` on, the first quest waits, the gap between
/// quests is a minute or more, beats drift and the reward is claimed after a
/// pause, like a person noticing the quest finished.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pacing {
    pub realistic: bool,
    pub heartbeat_min_s: u64,
    pub heartbeat_max_s: u64,
    pub between_min_s: u64,
    pub between_max_s: u64,
    pub warmup_max_s: u64,
    pub session_break_after: u32,
    pub session_break_min_s: u64,
    pub session_break_max_s: u64,
}

impl Pacing {
    pub const FAST: Self = Self {
        realistic: false,
        heartbeat_min_s: 30,
        heartbeat_max_s: 30,
        between_min_s: 2,
        between_max_s: 2,
        warmup_max_s: 0,
        session_break_after: 0,
        session_break_min_s: 0,
        session_break_max_s: 0,
    };
    pub const REALISTIC: Self = Self {
        realistic: true,
        heartbeat_min_s: HEARTBEAT_MIN_S,
        heartbeat_max_s: HEARTBEAT_MAX_S,
        between_min_s: BETWEEN_QUESTS_S.0,
        between_max_s: BETWEEN_QUESTS_S.1,
        warmup_max_s: WARMUP_S.1,
        session_break_after: 3,
        session_break_min_s: 600,
        session_break_max_s: 1800,
    };

    fn first_gap(self) -> Duration {
        if self.realistic {
            rand_secs(START_GAP_S.0, START_GAP_S.1)
        } else {
            Duration::ZERO
        }
    }

    fn between_quests(self) -> Duration {
        if self.realistic {
            let min = self.between_min_s;
            let max = self.between_max_s.max(min);
            rand_secs(min, max)
        } else {
            Duration::from_secs(2)
        }
    }

    fn warmup(self) -> Duration {
        if self.realistic && self.warmup_max_s > 0 {
            let min = WARMUP_S.0.min(self.warmup_max_s);
            rand_secs(min, self.warmup_max_s)
        } else {
            Duration::ZERO
        }
    }

    fn heartbeat(self) -> Duration {
        if self.realistic {
            let min = self.heartbeat_min_s.max(5);
            let max = self.heartbeat_max_s.max(min);
            rand_secs(min, max)
        } else {
            HEARTBEAT
        }
    }

    fn before_claim(self) -> Duration {
        if self.realistic {
            rand_secs(CLAIM_GAP_S.0, CLAIM_GAP_S.1)
        } else {
            Duration::ZERO
        }
    }

    fn session_break(self) -> Duration {
        if self.realistic && self.session_break_after > 0 && self.session_break_max_s > 0 {
            let min = self.session_break_min_s;
            let max = self.session_break_max_s.max(min);
            rand_secs(min, max)
        } else {
            Duration::ZERO
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuestState {
    Available,
    Running,
    Completed,
    Claimed,
    Expired,
    Skipped,
    Failed,
}

impl QuestState {
    pub fn label(self) -> &'static str {
        match self {
            Self::Available => "available",
            Self::Running => "running",
            Self::Completed => "completed",
            Self::Claimed => "claimed",
            Self::Expired => "expired",
            Self::Skipped => "skipped",
            Self::Failed => "failed",
        }
    }
}

/// A quest as the UI needs it. No token, no sealed metadata, no raw API blob.
#[derive(Debug, Clone)]
pub struct QuestView {
    pub id: String,
    pub name: String,
    pub game: String,
    pub task_name: String,
    pub task_label: String,
    pub strategy: Strategy,
    pub is_count_based: bool,
    pub target: f64,
    pub value: f64,
    pub reward: Option<String>,
    pub expires_at: String,
    pub enrolled: bool,
    pub completed: bool,
    pub claimed: bool,
    pub state: QuestState,
    pub detail: Option<String>,
}

impl QuestView {
    pub fn progress_ratio(&self) -> f64 {
        if self.target <= 0.0 {
            return if self.completed { 1.0 } else { 0.0 };
        }
        (self.value / self.target).clamp(0.0, 1.0)
    }

    pub fn progress_text(&self) -> String {
        if self.target <= 0.0 {
            return if self.completed {
                "done".to_string()
            } else {
                "—".to_string()
            };
        }
        let done = self.value.max(0.0).round() as i64;
        let total = self.target.round() as i64;
        if self.is_count_based {
            format!("{done} / {total}")
        } else {
            format!("{} / {}", format_duration(done), format_duration(total))
        }
    }

    pub fn expires_in(&self) -> Option<i64> {
        parse_rfc3339(&self.expires_at).map(|expires| expires - now_epoch())
    }
}

fn format_duration(seconds: i64) -> String {
    let secs = seconds.max(0);
    let hours = secs / 3600;
    let mins = (secs % 3600) / 60;
    let rem = secs % 60;
    if hours > 0 {
        format!("{hours}:{mins:02}:{rem:02}")
    } else {
        format!("{mins:02}:{rem:02}")
    }
}

#[derive(Debug, Clone)]
pub enum EngineEvent {
    /// Full quest list for one account after a change.
    Snapshot {
        account_key: String,
        quests: Vec<QuestView>,
    },
    /// One quest changed while the full list is stable (progress ticks).
    Progress {
        account_key: String,
        quest: Box<QuestView>,
    },
    Log(LogEntry),
    Finished {
        account_key: String,
    },
}

pub struct RunConfig {
    pub account_key: String,
    pub token: SecretToken,
    pub user_id: String,
    pub display_name: String,
    pub claim_rewards: bool,
    pub respect_suspension: bool,
    pub run_desktop: bool,
    pub run_video: bool,
    pub run_activity: bool,
    pub only_orbs: bool,
    /// `Some(id)` runs a single quest, `None` runs the whole feed.
    pub only_quest: Option<String>,
    /// Realistic gaps and drifting heartbeats, or the fixed fast cadence.
    pub pacing: Pacing,
    pub max_quests_per_day: u32,
    pub daily_limit_jitter: u32,
    pub active_hours_enabled: bool,
    pub active_start_hour: u8,
    pub active_end_hour: u8,
    pub active_window_jitter_min: u32,
    pub stop: Arc<AtomicBool>,
}

/// Fetches and builds the quest list for one account without starting any task.
pub fn fetch_quests_snapshot(token: &SecretToken) -> Result<Vec<QuestView>, ApiError> {
    let api = DiscordApi::new(token.clone())?;
    let feed = api.fetch_quests()?;
    let mut jobs = build_jobs(&feed.quests, None);
    sort_jobs(&mut jobs);
    Ok(jobs.into_iter().map(|job| job.view).collect())
}

/// Claims a single completed quest reward and emits a progress update + log.
pub fn claim_quest(
    token: &SecretToken,
    account_key: &str,
    quest_id: &str,
    display_name: &str,
    emit: impl Fn(EngineEvent) + Send + 'static,
) {
    let emit = Arc::new(emit);
    let api = match DiscordApi::new(token.clone()) {
        Ok(api) => api,
        Err(error) => {
            emit(EngineEvent::Log(error.log_entry(display_name)));
            return;
        }
    };
    let feed = match api.fetch_quests() {
        Ok(feed) => feed,
        Err(error) => {
            emit(EngineEvent::Log(error.log_entry(display_name)));
            return;
        }
    };
    let Some(quest) = feed.quests.iter().find(|q| q.id == quest_id) else {
        emit(EngineEvent::Log(LogEntry::warn(format!(
            "{display_name}: quest not found in feed"
        ))));
        return;
    };
    let mut job = Job::new(quest);
    claim(&api, &mut job, display_name, &emit);
    emit(EngineEvent::Progress {
        account_key: account_key.to_string(),
        quest: Box::new(job.view),
    });
}

fn build_jobs(quests: &[Quest], only_quest: Option<&str>) -> Vec<Job> {
    quests
        .iter()
        .filter(|quest| !quest.preview)
        // Expired quests cannot be started. A completed but unclaimed one still
        // needs a pass so the reward can be collected after the deadline.
        .filter(|quest| {
            !quest.is_expired()
                || quest
                    .status()
                    .is_some_and(|status| status.is_completed() && !status.is_claimed())
        })
        .filter(|quest| only_quest.is_none_or(|only| quest.id == only))
        .map(Job::new)
        .collect()
}

fn sort_jobs(jobs: &mut [Job]) {
    jobs.sort_by_key(|job| {
        let priority = match job.choice.as_ref().map(|choice| choice.strategy) {
            Some(Strategy::Video) => 0,
            Some(Strategy::Activity) => 1,
            Some(Strategy::Desktop) => 2,
            Some(Strategy::Stream) => 3,
            Some(Strategy::Unsupported(_)) => 4,
            None => 5,
        };
        let expires = parse_rfc3339(&job.quest.config.expires_at).unwrap_or(i64::MAX);
        (priority, expires)
    });
}

/// Runs every supported quest for one account, sequentially.
///
/// Sequential is intentional: each token has its own rate limit, but a burst of
/// parallel heartbeats is exactly the pattern a normal client never produces.
pub fn run(config: RunConfig, emit: impl Fn(EngineEvent) + Send + 'static) {
    let account_key = config.account_key.clone();
    let who = config.display_name.clone();
    let stop = config.stop.clone();
    let emit = Arc::new(emit);
    let single_mode = config.only_quest.is_some();

    let api = match DiscordApi::new(config.token.clone()) {
        Ok(api) => api,
        Err(error) => {
            emit(EngineEvent::Log(error.log_entry(&who)));
            emit(EngineEvent::Finished {
                account_key: account_key.clone(),
            });
            return;
        }
    };

    let feed = match api.fetch_quests() {
        Ok(feed) => feed,
        Err(error) => {
            emit(EngineEvent::Log(error.log_entry(&who)));
            emit(EngineEvent::Finished {
                account_key: account_key.clone(),
            });
            return;
        }
    };

    if let Some(until) = feed.quest_access_suspended_until.as_deref() {
        emit(EngineEvent::Log(LogEntry::warn(format!(
            "{who}: quest access suspended by Discord until {until}"
        ))));
        if config.respect_suspension {
            emit(EngineEvent::Finished { account_key });
            return;
        }
    }
    if let Some(until) = feed.quest_enrollment_blocked_until.as_deref() {
        emit(EngineEvent::Log(LogEntry::warn(format!(
            "{who}: quest enrollment blocked until {until}"
        ))));
        if config.respect_suspension {
            emit(EngineEvent::Finished { account_key });
            return;
        }
    }

    let mut jobs = build_jobs(&feed.quests, config.only_quest.as_deref());
    sort_jobs(&mut jobs);

    emit_jobs(&emit, &account_key, &jobs, single_mode);
    let supported = jobs
        .iter()
        .filter(|job| {
            job.choice
                .as_ref()
                .is_some_and(|choice| choice.strategy.is_supported())
                && !job.view.completed
                && !job.view.claimed
        })
        .count();
    emit(EngineEvent::Log(LogEntry::info(format!(
        "{who}: {} quests in feed, {} actionable, {supported} ready",
        feed.quests.len(),
        jobs.len()
    ))));

    let mut dm_stream_key: Option<String> = None;
    let mut guild_stream_key: Option<String> = None;
    let user_id = config.user_id.clone();
    let pacing = config.pacing;
    let mut started_any = false;
    let mut completed_in_pass = 0u32;
    let (today, now_min) = local_date_and_minutes();
    let mut daily_stats = DailyStats::load();

    if !single_mode && config.active_hours_enabled {
        let (start_off, end_off) =
            daily_window_offsets(config.active_window_jitter_min, &account_key, &today);
        if !is_within_active_hours(
            config.active_start_hour,
            config.active_end_hour,
            now_min,
            start_off,
            end_off,
        ) {
            emit(EngineEvent::Log(LogEntry::info(format!(
                "{who}: outside active hours ({:02}:00–{:02}:00 ±{}m), skipping pass",
                config.active_start_hour, config.active_end_hour, config.active_window_jitter_min
            ))));
            emit(EngineEvent::Finished { account_key });
            return;
        }
    }

    let daily_limit = if !single_mode && config.max_quests_per_day > 0 {
        Some(effective_daily_limit(
            config.max_quests_per_day,
            config.daily_limit_jitter,
            &account_key,
            &today,
        ))
    } else {
        None
    };

    // The feed always arrives in the same order. A person works through quests
    // in whatever order they feel like, so realistic pacing shuffles the pass.
    let mut order: Vec<usize> = (0..jobs.len()).collect();
    if pacing.realistic {
        shuffle(&mut order);
    }

    for index in order {
        if stop.load(Ordering::Relaxed) {
            break;
        }
        if !job_should_run(&jobs[index]) {
            continue;
        }
        if jobs[index].view.completed && !config.claim_rewards {
            continue;
        }
        // Already complete: there is nothing to drive, only a reward to claim.
        if jobs[index].view.completed {
            if config.claim_rewards && !jobs[index].view.claimed {
                if !sleep_interruptible(pacing.before_claim(), &stop) {
                    break;
                }
                claim(&api, &mut jobs[index], &who, &emit);
                emit_jobs(&emit, &account_key, &jobs, single_mode);
            }
            continue;
        }

        let Some(strategy) = jobs[index].choice.as_ref().map(|c| c.strategy) else {
            continue;
        };
        let strategy_allowed = match strategy {
            Strategy::Video => config.run_video,
            Strategy::Desktop | Strategy::Stream => config.run_desktop,
            Strategy::Activity => config.run_activity,
            Strategy::Unsupported(_) => true,
        };
        if !strategy_allowed {
            continue;
        }
        if config.only_orbs
            && !jobs[index]
                .view
                .reward
                .as_deref()
                .is_some_and(|r| r.to_ascii_lowercase().contains("orb"))
        {
            continue;
        }

        if !jobs[index].view.completed {
            if let Some(limit) = daily_limit {
                let done_today = daily_stats.count_for(&account_key, &today);
                if done_today >= limit {
                    emit(EngineEvent::Log(LogEntry::info(format!(
                        "{who}: daily quest limit reached ({done_today}/{limit}), stopping pass"
                    ))));
                    break;
                }
            }
        }

        // A person does not start the next quest on the second the previous one
        // ended, and does not start the first one the moment the app opens.
        let gap = if !started_any {
            pacing.first_gap()
        } else if pacing.realistic
            && pacing.session_break_after > 0
            && completed_in_pass > 0
            && completed_in_pass % pacing.session_break_after == 0
        {
            let brk = pacing.session_break();
            if !brk.is_zero() {
                emit(EngineEvent::Log(LogEntry::info(format!(
                    "{who}: taking a {}s session break after {completed_in_pass} quests",
                    brk.as_secs()
                ))));
                if !sleep_interruptible(brk, &stop) {
                    break;
                }
            }
            Duration::ZERO
        } else {
            pacing.between_quests()
        };
        if !gap.is_zero() {
            emit(EngineEvent::Log(LogEntry::info(format!(
                "{who}: waiting {}s before «{}»",
                gap.as_secs(),
                jobs[index].view.name
            ))));
            if !sleep_interruptible(gap, &stop) {
                break;
            }
        }
        started_any = true;

        let (quest_id, task_name, target, application_id, strategy, is_count_based) = {
            let job = &jobs[index];
            let Some(choice) = job.choice.clone() else {
                continue;
            };
            (
                job.quest.id.clone(),
                choice.name,
                choice.target,
                choice.application_id,
                choice.strategy,
                choice.is_count_based,
            )
        };

        // Enroll first; Discord refuses heartbeats for quests you are not in.
        if !jobs[index].quest.status().is_some_and(|s| s.is_enrolled()) {
            let sealed = jobs[index].quest.traffic_metadata_sealed.clone();
            match api.enroll(&quest_id, sealed.as_deref()) {
                Ok(status) => {
                    jobs[index].quest.user_status = Some(status);
                    jobs[index].refresh();
                    emit(EngineEvent::Log(LogEntry::success(format!(
                        "{who}: enrolling in \"{}\"",
                        jobs[index].view.name
                    ))));
                }
                Err(error) => {
                    jobs[index].view.state = if error.message().contains("expired") {
                        QuestState::Expired
                    } else {
                        QuestState::Failed
                    };
                    jobs[index].view.detail = Some(error.message());
                    emit(EngineEvent::Log(
                        error.log_entry(&format!("{who}: «{}»", jobs[index].view.name)),
                    ));
                    emit_jobs(&emit, &account_key, &jobs, single_mode);
                    if error.is_unauthorized() {
                        break;
                    }
                    continue;
                }
            }
        }

        jobs[index].view.state = QuestState::Running;
        jobs[index].view.detail = None;
        emit_jobs(&emit, &account_key, &jobs, single_mode);
        let goal_unit = if is_count_based { "pts" } else { "s" };
        emit(EngineEvent::Log(LogEntry::info(format!(
            "{who}: running \"{}\" ({}, {} {goal_unit})",
            jobs[index].view.name,
            strategy.label(),
            target.round() as i64
        ))));

        let outcome = match strategy {
            Strategy::Video => run_video(
                &api,
                &quest_id,
                &task_name,
                target,
                pacing,
                &stop,
                &emit,
                &account_key,
                &mut jobs[index],
            ),
            Strategy::Desktop | Strategy::Activity | Strategy::Stream => {
                let prefer_guild = strategy == Strategy::Stream;
                let cached = if prefer_guild {
                    &mut guild_stream_key
                } else {
                    &mut dm_stream_key
                };
                let key_res = match cached.as_ref() {
                    Some(key) => Ok(key.clone()),
                    None => match api.stream_key_for(&user_id, prefer_guild) {
                        Ok(key) => {
                            *cached = Some(key.clone());
                            Ok(key)
                        }
                        Err(err) => Err(err),
                    },
                };
                match key_res {
                    Ok(key) => run_heartbeat(
                        &api,
                        &quest_id,
                        &task_name,
                        &application_id,
                        &key,
                        target,
                        pacing,
                        &stop,
                        &emit,
                        &account_key,
                        &mut jobs[index],
                    ),
                    Err(err) => {
                        let detail = err.message();
                        jobs[index].view.state = QuestState::Failed;
                        jobs[index].view.detail = Some(detail.clone());
                        emit(EngineEvent::Log(LogEntry::warn(format!(
                            "{who}: «{}» — {detail}",
                            jobs[index].view.name
                        ))));
                        Ok(())
                    }
                }
            }
            Strategy::Unsupported(reason) => {
                jobs[index].view.state = QuestState::Skipped;
                jobs[index].view.detail = Some(reason.to_string());
                emit(EngineEvent::Log(LogEntry::warn(format!(
                    "{who}: \"{}\" skipped — {reason}",
                    jobs[index].view.name
                ))));
                Ok(())
            }
        };

        if let Err(error) = outcome {
            let unauthorized = error.is_unauthorized();
            jobs[index].view.state = QuestState::Failed;
            jobs[index].view.detail = Some(error.message());
            emit(EngineEvent::Log(
                error.log_entry(&format!("{who}: «{}»", jobs[index].view.name)),
            ));
            if unauthorized {
                emit_jobs(&emit, &account_key, &jobs, single_mode);
                break;
            }
        } else if jobs[index].view.state == QuestState::Running && !jobs[index].view.completed {
            // The loop ended without Discord marking the quest complete (stop
            // request, deadline, or a partial pass). Leave it available.
            jobs[index].view.state = QuestState::Available;
        }

        if jobs[index].view.completed {
            completed_in_pass = completed_in_pass.saturating_add(1);
            daily_stats.increment(&account_key, &today);
            let _ = daily_stats.save();
            if !jobs[index].view.claimed && config.claim_rewards {
                if !sleep_interruptible(pacing.before_claim(), &stop) {
                    break;
                }
                claim(&api, &mut jobs[index], &who, &emit);
            }
        }

        emit_jobs(&emit, &account_key, &jobs, single_mode);
    }

    emit_jobs(&emit, &account_key, &jobs, single_mode);
    emit(EngineEvent::Log(LogEntry::success(format!(
        "{who}: quest pass finished"
    ))));
    emit(EngineEvent::Finished { account_key });
}

fn job_should_run(job: &Job) -> bool {
    let status = job.quest.status();
    if status.is_some_and(|status| status.is_claimed()) {
        return false;
    }
    // Completed but unclaimed still needs a pass so the reward gets claimed,
    // even when the deadline has already passed.
    if status.is_some_and(|status| status.is_completed()) {
        return true;
    }
    if job.quest.is_expired() {
        return false;
    }
    job.choice
        .as_ref()
        .is_some_and(|choice| choice.strategy.is_supported())
}

fn claim(api: &DiscordApi, job: &mut Job, who: &str, emit: &Arc<impl Fn(EngineEvent) + Send>) {
    let sealed = job.quest.traffic_metadata_sealed.clone();
    match api.claim(&job.quest.id, sealed.as_deref()) {
        Ok(_) => {
            job.view.claimed = true;
            job.view.state = QuestState::Claimed;
            emit(EngineEvent::Log(LogEntry::success(format!(
                "{who}: claimed reward for \"{}\"{}",
                job.view.name,
                job.view
                    .reward
                    .as_deref()
                    .map(|reward| format!(" — {reward}"))
                    .unwrap_or_default()
            ))));
        }
        Err(ApiError::Captcha) => {
            job.view.detail = Some("hCaptcha required in Discord".to_string());
            emit(EngineEvent::Log(LogEntry::warn(format!(
                "{who}: reward for «{}» requires hCaptcha — claim it in the Discord client",
                job.view.name
            ))));
        }
        Err(error) => {
            job.view.detail = Some(error.message());
            emit(EngineEvent::Log(error.log_entry(&format!(
                "{who}: reward for \"{}\"",
                job.view.name
            ))));
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn run_video(
    api: &DiscordApi,
    quest_id: &str,
    task_name: &str,
    target: f64,
    pacing: Pacing,
    stop: &Arc<AtomicBool>,
    emit: &Arc<impl Fn(EngineEvent) + Send>,
    account_key: &str,
    job: &mut Job,
) -> Result<(), ApiError> {
    if !sleep_interruptible(pacing.warmup(), stop) {
        return Ok(());
    }
    let mut value = job.quest.progress_value(task_name);
    let grace = Duration::from_secs((target.max(0.0) as u64 / 3).max(GRACE.as_secs()));
    let deadline = Instant::now() + Duration::from_secs(target.max(0.0) as u64) + grace;
    let mut failures = 0u32;

    while value < target {
        if stop.load(Ordering::Relaxed) || Instant::now() > deadline {
            break;
        }
        if pacing.realistic && jitter_ms(1, 25) == 1 {
            let pause = Duration::from_millis(jitter_ms(3_000, 12_000));
            if !sleep_interruptible(pause, stop) {
                break;
            }
        }
        let tick = jitter_ms(VIDEO_TICK_MIN_MS, VIDEO_TICK_MAX_MS);
        if !sleep_interruptible(Duration::from_millis(tick), stop) {
            break;
        }
        let advance_ratio = if pacing.realistic {
            jitter_ms(85, 100) as f64 / 100.0
        } else {
            1.0
        };
        let next_value = (value + (tick as f64 / 1000.0) * advance_ratio).min(target);
        match api.video_progress(quest_id, next_value) {
            Ok(status) => {
                failures = 0;
                let server_value = status
                    .progress
                    .get(task_name)
                    .map(|progress| progress.value)
                    .unwrap_or(0.0);
                let completed = status.completed_at.is_some()
                    || status
                        .progress
                        .get(task_name)
                        .is_some_and(|progress| progress.completed_at.is_some());
                value = next_value.max(server_value).min(target);
                job.quest.user_status = Some(status);
                job.refresh();
                if !job.view.completed {
                    job.view.state = QuestState::Running;
                }
                job.view.value = value;
                emit(EngineEvent::Progress {
                    account_key: account_key.to_string(),
                    quest: Box::new(job.view.clone()),
                });
                if completed {
                    return Ok(());
                }
            }
            Err(error) if error.retry_after().is_some() => {
                if !sleep_interruptible(safe_retry_wait(error.retry_after()), stop) {
                    break;
                }
            }
            Err(error) if error.is_unauthorized() => return Err(error),
            Err(error) => {
                failures += 1;
                emit(EngineEvent::Log(error.log_entry(&job.view.name)));
                if failures >= MAX_FAILURES {
                    return Err(error);
                }
            }
        }
    }

    job.view.value = value;

    // The last tick can land exactly on the target without Discord reporting
    // completion in the same response. Send one explicit target timestamp and
    // let the server settle the quest.
    if value >= target && !job.view.completed {
        match api.video_progress(quest_id, target) {
            Ok(status) => {
                job.quest.user_status = Some(status);
                job.refresh();
            }
            Err(error) => emit(EngineEvent::Log(error.log_entry(&job.view.name))),
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn run_heartbeat(
    api: &DiscordApi,
    quest_id: &str,
    task_name: &str,
    application_id: &str,
    stream_key: &str,
    target: f64,
    pacing: Pacing,
    stop: &Arc<AtomicBool>,
    emit: &Arc<impl Fn(EngineEvent) + Send>,
    account_key: &str,
    job: &mut Job,
) -> Result<(), ApiError> {
    let deadline = Instant::now() + Duration::from_secs(target.max(0.0) as u64) + GRACE;
    let mut failures = 0u32;
    let mut value = job.quest.progress_value(task_name);

    // The first heartbeat does not land the same second the quest is enrolled:
    // a real session spends a few seconds starting the game.
    if !sleep_interruptible(pacing.warmup(), stop) {
        return Ok(());
    }

    loop {
        if stop.load(Ordering::Relaxed) || Instant::now() > deadline {
            break;
        }
        match api.heartbeat(quest_id, application_id, stream_key, false) {
            Ok(status) => {
                failures = 0;
                value = status
                    .progress
                    .get(task_name)
                    .map(|p| p.value)
                    .unwrap_or(value);
                let completed = status.completed_at.is_some()
                    || status
                        .progress
                        .get(task_name)
                        .is_some_and(|progress| progress.completed_at.is_some());
                job.quest.user_status = Some(status);
                job.refresh();
                if !job.view.completed {
                    job.view.state = QuestState::Running;
                }
                job.view.value = value;
                emit(EngineEvent::Progress {
                    account_key: account_key.to_string(),
                    quest: Box::new(job.view.clone()),
                });
                if completed {
                    // One terminal beat tells Discord the session ended cleanly.
                    let _ = api.heartbeat(quest_id, application_id, stream_key, true);
                    return Ok(());
                }
            }
            Err(error) if error.retry_after().is_some() => {
                if !sleep_interruptible(safe_retry_wait(error.retry_after()), stop) {
                    break;
                }
                continue;
            }
            Err(error) if error.is_unauthorized() => return Err(error),
            Err(error) => {
                failures += 1;
                emit(EngineEvent::Log(error.log_entry(&job.view.name)));
                if failures >= MAX_FAILURES {
                    return Err(error);
                }
            }
        }

        if !sleep_interruptible(pacing.heartbeat(), stop) {
            let _ = api.heartbeat(quest_id, application_id, stream_key, true);
            break;
        }
    }

    job.view.value = value;
    Ok(())
}

fn emit_jobs(
    emit: &Arc<impl Fn(EngineEvent) + Send>,
    account_key: &str,
    jobs: &[Job],
    single_mode: bool,
) {
    if single_mode {
        for job in jobs {
            emit(EngineEvent::Progress {
                account_key: account_key.to_string(),
                quest: Box::new(job.view.clone()),
            });
        }
    } else {
        emit(EngineEvent::Snapshot {
            account_key: account_key.to_string(),
            quests: jobs.iter().map(|job| job.view.clone()).collect(),
        });
    }
}

/// Sleeps in short slices so a stop request is honoured quickly.
fn sleep_interruptible(duration: Duration, stop: &Arc<AtomicBool>) -> bool {
    let deadline = Instant::now() + duration;
    while Instant::now() < deadline {
        if stop.load(Ordering::Relaxed) {
            return false;
        }
        thread::sleep(Duration::from_millis(250));
    }
    !stop.load(Ordering::Relaxed)
}

/// Fisher–Yates over the same clock-seeded generator [`jitter_ms`] uses.
fn shuffle(items: &mut [usize]) {
    for index in (1..items.len()).rev() {
        let pick = jitter_ms(0, index as u64) as usize;
        items.swap(index, pick);
    }
}

/// Inclusive random duration in whole seconds.
fn rand_secs(min: u64, max: u64) -> Duration {
    Duration::from_millis(jitter_ms(
        min.saturating_mul(1_000),
        max.saturating_mul(1_000),
    ))
}

fn safe_retry_wait(retry_after: Option<f64>) -> Duration {
    let secs = retry_after
        .filter(|value| value.is_finite() && *value >= 0.0)
        .unwrap_or(5.0)
        .clamp(1.0, 60.0);
    Duration::from_secs_f64(secs)
}

pub fn is_within_active_hours(
    start_hour: u8,
    end_hour: u8,
    now_min: u32,
    start_offset_min: i32,
    end_offset_min: i32,
) -> bool {
    let start_m = (start_hour.min(23) as i32 * 60 + start_offset_min).rem_euclid(1440) as u32;
    let end_m = (end_hour.min(23) as i32 * 60 + end_offset_min).rem_euclid(1440) as u32;
    if start_m == end_m {
        return true;
    }
    if start_m < end_m {
        now_min >= start_m && now_min < end_m
    } else {
        now_min >= start_m || now_min < end_m
    }
}

fn deterministic_seed(seed_key: &str, date: &str) -> u64 {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(seed_key.as_bytes());
    hasher.update(b":");
    hasher.update(date.as_bytes());
    let digest: [u8; 32] = hasher.finalize().into();
    u64::from_le_bytes(digest[..8].try_into().unwrap_or([0; 8]))
}

pub fn effective_daily_limit(base: u32, jitter: u32, seed_key: &str, date: &str) -> u32 {
    if base == 0 || jitter == 0 {
        return base;
    }
    let span = (jitter as u64) * 2 + 1;
    let raw = deterministic_seed(seed_key, date) % span;
    let offset = raw as i64 - jitter as i64;
    (base as i64 + offset).max(1) as u32
}

fn daily_window_offsets(jitter_min: u32, seed_key: &str, date: &str) -> (i32, i32) {
    if jitter_min == 0 {
        return (0, 0);
    }
    let span = (jitter_min as u64) * 2 + 1;
    let s1 = deterministic_seed(seed_key, date);
    let s2 = deterministic_seed(date, seed_key);
    let start_off = (s1 % span) as i32 - jitter_min as i32;
    let end_off = (s2 % span) as i32 - jitter_min as i32;
    (start_off, end_off)
}

fn jitter_ms(min: u64, max: u64) -> u64 {
    if max <= min {
        return min;
    }
    // Xorshift64 seeded via OS entropy (`getrandom`) per thread.
    use std::cell::Cell;
    thread_local! {
        static STATE: Cell<u64> = const { Cell::new(0) };
    }
    STATE.with(|state| {
        let mut value = state.get();
        if value == 0 {
            let mut seed = [0u8; 8];
            if getrandom::getrandom(&mut seed).is_ok() {
                value = u64::from_le_bytes(seed);
            }
            if value == 0 {
                value = (now_epoch() as u64) | 1;
            }
        }
        value ^= value << 13;
        value ^= value >> 7;
        value ^= value << 17;
        state.set(value);
        min + value % (max - min + 1)
    })
}

struct Job {
    quest: Quest,
    choice: Option<TaskChoice>,
    view: QuestView,
}

impl Job {
    fn new(quest: &Quest) -> Self {
        let choice = quest.best_task();
        let view = view_for(quest, choice.as_ref());
        Self {
            quest: quest.clone(),
            choice,
            view,
        }
    }

    fn refresh(&mut self) {
        self.view = view_for(&self.quest, self.choice.as_ref());
    }
}

fn view_for(quest: &Quest, choice: Option<&TaskChoice>) -> QuestView {
    let status = quest.status();
    let enrolled = status.is_some_and(|status| status.is_enrolled());
    let completed = status.is_some_and(|status| status.is_completed());
    let claimed = status.is_some_and(|status| status.is_claimed());
    let expired = quest.is_expired();

    let (task_name, task_label, strategy, is_count_based, target, value, detail) = match choice {
        Some(choice) => (
            choice.name.clone(),
            choice.strategy.label().to_string(),
            choice.strategy,
            choice.is_count_based,
            choice.target,
            quest.progress_value(&choice.name),
            match choice.strategy {
                Strategy::Unsupported(reason) => Some(reason.to_string()),
                _ => None,
            },
        ),
        None => (
            String::new(),
            "no tasks".to_string(),
            Strategy::Unsupported("no tasks in quest config"),
            false,
            0.0,
            0.0,
            Some("no tasks in quest config".to_string()),
        ),
    };

    let state = if claimed {
        QuestState::Claimed
    } else if completed {
        QuestState::Completed
    } else if expired {
        QuestState::Expired
    } else if choice.is_some_and(|choice| choice.strategy.is_supported()) {
        QuestState::Available
    } else {
        QuestState::Skipped
    };

    QuestView {
        id: quest.id.clone(),
        name: quest.display_name(),
        game: quest.game_title().to_string(),
        task_name,
        task_label,
        strategy,
        is_count_based,
        target,
        value,
        reward: quest.reward_name(),
        expires_at: quest.config.expires_at.clone(),
        enrolled,
        completed,
        claimed,
        state,
        detail,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn fast_pacing_keeps_the_fixed_cadence() {
        assert_eq!(Pacing::FAST.heartbeat(), HEARTBEAT);
        assert!(Pacing::FAST.first_gap().is_zero());
        assert!(Pacing::FAST.before_claim().is_zero());
        assert_eq!(Pacing::FAST.between_quests(), Duration::from_secs(2));
    }

    #[test]
    fn realistic_pacing_stays_inside_the_documented_windows() {
        for _ in 0..200 {
            let beat = Pacing::REALISTIC.heartbeat().as_secs();
            assert!((HEARTBEAT_MIN_S..=HEARTBEAT_MAX_S).contains(&beat));
            let first = Pacing::REALISTIC.first_gap().as_secs();
            assert!((START_GAP_S.0..=START_GAP_S.1).contains(&first));
            let between = Pacing::REALISTIC.between_quests().as_secs();
            assert!((BETWEEN_QUESTS_S.0..=BETWEEN_QUESTS_S.1).contains(&between));
            let claim = Pacing::REALISTIC.before_claim().as_secs();
            assert!((CLAIM_GAP_S.0..=CLAIM_GAP_S.1).contains(&claim));
        }
    }

    #[test]
    fn realistic_warmup_precedes_the_first_heartbeat() {
        for _ in 0..100 {
            let warmup = Pacing::REALISTIC.warmup().as_secs();
            assert!((WARMUP_S.0..=WARMUP_S.1).contains(&warmup));
        }
        assert!(Pacing::FAST.warmup().is_zero());
    }

    #[test]
    fn shuffle_keeps_every_quest_exactly_once() {
        let mut order: Vec<usize> = (0..64).collect();
        shuffle(&mut order);
        let mut sorted = order.clone();
        sorted.sort_unstable();
        assert_eq!(sorted, (0..64).collect::<Vec<_>>());
    }

    #[test]
    fn realistic_beats_are_not_one_fixed_interval() {
        let mut seen = HashSet::new();
        for _ in 0..50 {
            seen.insert(Pacing::REALISTIC.heartbeat().as_millis());
        }
        assert!(seen.len() > 1, "pacing must not collapse to a constant");
    }
}
