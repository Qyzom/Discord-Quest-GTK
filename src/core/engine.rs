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
use crate::core::log::LogEntry;
use crate::core::quest::{now_epoch, parse_rfc3339, Quest, Strategy, TaskChoice};
use crate::core::token::SecretToken;

/// Discord's own heartbeat cadence for desktop/activity quests.
const HEARTBEAT: Duration = Duration::from_secs(30);
/// Video progress ticks are 7–9.5 seconds, like the native player.
const VIDEO_TICK_MIN_MS: u64 = 7_000;
const VIDEO_TICK_MAX_MS: u64 = 9_500;
/// Give up on a quest after this much wall clock beyond its target.
const GRACE: Duration = Duration::from_secs(300);
/// Consecutive network failures before a job is abandoned.
const MAX_FAILURES: u32 = 5;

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
            Self::Available => "доступен",
            Self::Running => "выполняется",
            Self::Completed => "выполнен",
            Self::Claimed => "награда получена",
            Self::Expired => "истёк",
            Self::Skipped => "пропущен",
            Self::Failed => "ошибка",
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
                "готово".to_string()
            } else {
                "—".to_string()
            };
        }
        let done = self.value.max(0.0).round() as i64;
        let total = self.target.round() as i64;
        format!("{done} / {total}")
    }

    pub fn expires_in(&self) -> Option<i64> {
        parse_rfc3339(&self.expires_at).map(|expires| expires - now_epoch())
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
    /// `Some(id)` runs a single quest, `None` runs the whole feed.
    pub only_quest: Option<String>,
    pub stop: Arc<AtomicBool>,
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

    if feed.quest_access_suspended_until.is_some() {
        emit(EngineEvent::Log(LogEntry::warn(format!(
            "{who}: доступ к квестам приостановлен Discord до {}",
            feed.quest_access_suspended_until.as_deref().unwrap_or("?")
        ))));
    }
    if feed.quest_enrollment_blocked_until.is_some() {
        emit(EngineEvent::Log(LogEntry::warn(format!(
            "{who}: запись в квесты заблокирована до {}",
            feed.quest_enrollment_blocked_until
                .as_deref()
                .unwrap_or("?")
        ))));
    }

    let mut jobs: Vec<Job> = feed
        .quests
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
        .filter(|quest| {
            config
                .only_quest
                .as_ref()
                .is_none_or(|only| &quest.id == only)
        })
        .map(Job::new)
        .collect();
    jobs.sort_by_key(|job| {
        let priority = match job.choice.as_ref().map(|choice| choice.strategy) {
            Some(Strategy::Video) => 0,
            Some(Strategy::Activity) => 1,
            Some(Strategy::Desktop) => 2,
            Some(Strategy::Unsupported(_)) => 3,
            None => 4,
        };
        let expires = parse_rfc3339(&job.quest.config.expires_at).unwrap_or(i64::MAX);
        (priority, expires)
    });

    emit_snapshot(&emit, &account_key, &jobs);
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
        "{who}: квестов в ленте — {}, к разбору — {}, доступных к выполнению — {supported}",
        feed.quests.len(),
        jobs.len()
    ))));

    let mut stream_key: Option<Result<String, ApiError>> = None;
    let user_id = config.user_id.clone();

    for index in 0..jobs.len() {
        if stop.load(Ordering::Relaxed) {
            break;
        }
        if !job_should_run(&jobs[index]) {
            continue;
        }

        let (quest_id, task_name, target, application_id, strategy) = {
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
                        "{who}: запись в «{}»",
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
                    emit_snapshot(&emit, &account_key, &jobs);
                    continue;
                }
            }
        }

        // Already complete: there is nothing to drive, only a reward to claim.
        if jobs[index].view.completed {
            if config.claim_rewards && !jobs[index].view.claimed {
                claim(&api, &mut jobs[index], &who, &emit);
                emit_snapshot(&emit, &account_key, &jobs);
            }
            continue;
        }

        jobs[index].view.state = QuestState::Running;
        jobs[index].view.detail = None;
        emit_snapshot(&emit, &account_key, &jobs);
        emit(EngineEvent::Log(LogEntry::info(format!(
            "{who}: выполняю «{}» ({}, {} с)",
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
                &stop,
                &emit,
                &account_key,
                &mut jobs[index],
            ),
            Strategy::Desktop | Strategy::Activity => {
                if stream_key.is_none() {
                    stream_key = Some(api.stream_key(&user_id));
                }
                match stream_key.as_ref().and_then(|key| key.as_ref().ok()) {
                    Some(key) => run_heartbeat(
                        &api,
                        &quest_id,
                        &task_name,
                        &application_id,
                        key,
                        target,
                        &stop,
                        &emit,
                        &account_key,
                        &mut jobs[index],
                    ),
                    None => {
                        let detail = stream_key
                            .as_ref()
                            .and_then(|key| key.as_ref().err())
                            .map(|error| error.message())
                            .unwrap_or_else(|| "нет stream_key".into());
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
                    "{who}: «{}» пропущен — {reason}",
                    jobs[index].view.name
                ))));
                Ok(())
            }
        };

        if let Err(error) = outcome {
            jobs[index].view.state = QuestState::Failed;
            jobs[index].view.detail = Some(error.message());
            emit(EngineEvent::Log(
                error.log_entry(&format!("{who}: «{}»", jobs[index].view.name)),
            ));
        } else if jobs[index].view.state == QuestState::Running && !jobs[index].view.completed {
            // The loop ended without Discord marking the quest complete (stop
            // request, deadline, or a partial pass). Leave it available.
            jobs[index].view.state = QuestState::Available;
        }

        if jobs[index].view.completed && !jobs[index].view.claimed && config.claim_rewards {
            claim(&api, &mut jobs[index], &who, &emit);
        }

        emit_snapshot(&emit, &account_key, &jobs);
    }

    emit_snapshot(&emit, &account_key, &jobs);
    emit(EngineEvent::Log(LogEntry::success(format!(
        "{who}: проход по квестам завершён"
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
                "{who}: награда за «{}» получена{}",
                job.view.name,
                job.view
                    .reward
                    .as_deref()
                    .map(|reward| format!(" — {reward}"))
                    .unwrap_or_default()
            ))));
        }
        Err(ApiError::Captcha) => {
            job.view.detail = Some("награда ждёт подтверждения в Discord (капча)".to_string());
            emit(EngineEvent::Log(LogEntry::warn(format!(
                "{who}: награда за «{}» ждёт подтверждения — откройте квесты в клиенте Discord",
                job.view.name
            ))));
        }
        Err(error) => {
            job.view.detail = Some(error.message());
            emit(EngineEvent::Log(error.log_entry(&format!(
                "{who}: награда за «{}»",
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
    stop: &Arc<AtomicBool>,
    emit: &Arc<impl Fn(EngineEvent) + Send>,
    account_key: &str,
    job: &mut Job,
) -> Result<(), ApiError> {
    let mut value = job.quest.progress_value(task_name);
    let deadline = Instant::now() + Duration::from_secs(target.max(0.0) as u64) + GRACE;
    let mut failures = 0u32;
    let mut last_emit = Instant::now();

    while value < target {
        if stop.load(Ordering::Relaxed) || Instant::now() > deadline {
            break;
        }
        let tick = jitter_ms(VIDEO_TICK_MIN_MS, VIDEO_TICK_MAX_MS);
        if !sleep_interruptible(Duration::from_millis(tick), stop) {
            break;
        }
        value = (value + tick as f64 / 1000.0).min(target);
        match api.video_progress(quest_id, value) {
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
                if server_value > value {
                    value = server_value.min(target);
                }
                if completed {
                    job.quest.user_status = Some(status);
                    job.refresh();
                    return Ok(());
                }
                job.view.value = value;
                if last_emit.elapsed() >= Duration::from_secs(10) {
                    emit(EngineEvent::Progress {
                        account_key: account_key.to_string(),
                        quest: Box::new(job.view.clone()),
                    });
                    last_emit = Instant::now();
                }
            }
            Err(error) if error.retry_after().is_some() => {
                let wait = error.retry_after().unwrap_or(5.0).min(60.0);
                if !sleep_interruptible(Duration::from_secs_f64(wait), stop) {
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
    if value >= target {
        match api.video_progress(quest_id, target) {
            Ok(status) => {
                let completed = status.completed_at.is_some()
                    || status
                        .progress
                        .get(task_name)
                        .is_some_and(|progress| progress.completed_at.is_some());
                if completed {
                    job.quest.user_status = Some(status);
                    job.refresh();
                }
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
    stop: &Arc<AtomicBool>,
    emit: &Arc<impl Fn(EngineEvent) + Send>,
    account_key: &str,
    job: &mut Job,
) -> Result<(), ApiError> {
    let deadline = Instant::now() + Duration::from_secs(target.max(0.0) as u64) + GRACE;
    let mut failures = 0u32;
    let mut value = job.quest.progress_value(task_name);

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
                let wait = error.retry_after().unwrap_or(5.0).min(60.0);
                if !sleep_interruptible(Duration::from_secs_f64(wait), stop) {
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

        if !sleep_interruptible(HEARTBEAT, stop) {
            let _ = api.heartbeat(quest_id, application_id, stream_key, true);
            break;
        }
    }

    job.view.value = value;
    Ok(())
}

fn emit_snapshot(emit: &Arc<impl Fn(EngineEvent) + Send>, account_key: &str, jobs: &[Job]) {
    emit(EngineEvent::Snapshot {
        account_key: account_key.to_string(),
        quests: jobs.iter().map(|job| job.view.clone()).collect(),
    });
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

fn jitter_ms(min: u64, max: u64) -> u64 {
    // A tiny xorshift seeded from the clock: no rand dependency for this.
    use std::cell::Cell;
    thread_local! {
        static STATE: Cell<u64> = const { Cell::new(0) };
    }
    STATE.with(|state| {
        let mut value = state.get();
        if value == 0 {
            value = now_epoch() as u64 ^ (Instant::now().elapsed().as_nanos() as u64) | 1;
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

    let (task_name, task_label, strategy, target, value, detail) = match choice {
        Some(choice) => (
            choice.name.clone(),
            choice.strategy.label().to_string(),
            choice.strategy,
            choice.target,
            quest.progress_value(&choice.name),
            match choice.strategy {
                Strategy::Unsupported(reason) => Some(reason.to_string()),
                _ => None,
            },
        ),
        None => (
            String::new(),
            "нет задач".to_string(),
            Strategy::Unsupported("в конфиге квеста нет задач"),
            0.0,
            0.0,
            Some("в конфиге квеста нет задач".to_string()),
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
