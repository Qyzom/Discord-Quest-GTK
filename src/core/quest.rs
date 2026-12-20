//! Discord Quests data model and the rules that decide what can be completed.
//!
//! The shape mirrors `GET /api/v10/quests/@me` (snake_case, `task_config_v2`).
//! Everything here is plain data: no token, no network, no GTK. The engine in
//! [`crate::core::engine`] turns a [`Quest`] plus a [`Strategy`] into requests.
//!
//! Task support is deliberately honest. Discord hands out quests for several
//! platforms; a Linux client can only drive some of them. [`Strategy::Unsupported`]
//! carries the reason that is shown in the UI instead of silently pretending to
//! work.

use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct QuestFeed {
    #[serde(default)]
    pub quests: Vec<Quest>,
    #[serde(default)]
    pub excluded_quests: Vec<serde_json::Value>,
    #[serde(default)]
    pub quest_access_suspended_until: Option<String>,
    #[serde(default)]
    pub quest_enrollment_blocked_until: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Quest {
    pub id: String,
    pub config: QuestConfig,
    #[serde(default)]
    pub user_status: Option<UserStatus>,
    #[serde(default)]
    pub traffic_metadata_sealed: Option<String>,
    #[serde(default)]
    pub preview: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct QuestConfig {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub config_version: u32,
    #[serde(default)]
    pub starts_at: String,
    #[serde(default)]
    pub expires_at: String,
    pub application: QuestApplication,
    #[serde(default)]
    pub messages: QuestMessages,
    #[serde(default)]
    pub task_config_v2: Option<TaskConfig>,
    #[serde(default)]
    pub rewards_config: Option<RewardsConfig>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct QuestApplication {
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub link: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct QuestMessages {
    #[serde(default)]
    pub quest_name: Option<String>,
    #[serde(default)]
    pub game_title: Option<String>,
    #[serde(default)]
    pub game_publisher: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct TaskConfig {
    #[serde(default)]
    pub tasks: BTreeMap<String, Task>,
    #[serde(default)]
    pub join_operator: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Task {
    #[serde(rename = "type", default)]
    pub kind: String,
    #[serde(default)]
    pub target: f64,
    #[serde(default)]
    pub applications: Vec<TaskApplication>,
    #[serde(default)]
    pub external_ids: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TaskApplication {
    pub id: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct RewardsConfig {
    #[serde(default)]
    pub rewards: Vec<Reward>,
    #[serde(default)]
    pub rewards_expire_at: Option<String>,
    #[serde(default)]
    pub platforms: Vec<i64>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Reward {
    #[serde(rename = "type", default)]
    pub kind: i64,
    #[serde(default)]
    pub sku_id: Option<String>,
    #[serde(default)]
    pub messages: RewardMessages,
    #[serde(default)]
    pub orb_quantity: Option<i64>,
    #[serde(default)]
    pub premium_orb_quantity: Option<i64>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct RewardMessages {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub name_with_article: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UserStatus {
    #[serde(default)]
    pub user_id: String,
    #[serde(default)]
    pub quest_id: String,
    #[serde(default)]
    pub enrolled_at: Option<String>,
    #[serde(default)]
    pub completed_at: Option<String>,
    #[serde(default)]
    pub claimed_at: Option<String>,
    #[serde(default)]
    pub claimed_tier: Option<i64>,
    #[serde(default)]
    pub stream_progress_seconds: i64,
    #[serde(default)]
    pub progress: BTreeMap<String, Progress>,
}

impl UserStatus {
    pub fn is_enrolled(&self) -> bool {
        self.enrolled_at.is_some()
    }

    pub fn is_completed(&self) -> bool {
        self.completed_at.is_some()
    }

    pub fn is_claimed(&self) -> bool {
        self.claimed_at.is_some()
    }

    pub fn value(&self, task: &str) -> f64 {
        self.progress.get(task).map(|p| p.value).unwrap_or(0.0)
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Progress {
    #[serde(default)]
    pub value: f64,
    #[serde(default)]
    pub event_name: Option<String>,
    #[serde(default)]
    pub completed_at: Option<String>,
    #[serde(default)]
    pub heartbeat: Option<Heartbeat>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Heartbeat {
    #[serde(default)]
    pub last_beat_at: Option<String>,
    #[serde(default)]
    pub expires_at: Option<String>,
}

/// How a quest can be driven from this machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Strategy {
    /// `WATCH_VIDEO` / `WATCH_VIDEO_ON_MOBILE`: POST `/video-progress`.
    Video,
    /// `PLAY_ON_DESKTOP`: heartbeat with a voice/DM stream key, which Discord
    /// credits as desktop play time.
    Desktop,
    /// `STREAM_ON_DESKTOP`: heartbeat with a voice/DM stream key.
    Stream,
    /// `PLAY_ACTIVITY` / `ACHIEVEMENT_IN_ACTIVITY`: heartbeat with a stream key.
    Activity,
    /// Technically impossible here, with a human readable reason.
    Unsupported(&'static str),
}

impl Strategy {
    pub fn is_supported(self) -> bool {
        !matches!(self, Self::Unsupported(_))
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Video => "video",
            Self::Desktop => "play on desktop",
            Self::Stream => "stream on desktop",
            Self::Activity => "activity",
            Self::Unsupported(_) => "unsupported",
        }
    }

    fn priority(self) -> u8 {
        match self {
            Self::Video => 0,
            Self::Activity => 1,
            Self::Desktop => 2,
            Self::Stream => 3,
            Self::Unsupported(_) => 4,
        }
    }
}

/// One task the engine could run, chosen from the quest's task map.
#[derive(Debug, Clone)]
pub struct TaskChoice {
    pub name: String,
    pub target: f64,
    pub application_id: String,
    pub strategy: Strategy,
    /// True for count-based tasks like `ACHIEVEMENT_IN_ACTIVITY` (target in units, not seconds).
    pub is_count_based: bool,
}

impl Quest {
    pub fn is_expired(&self) -> bool {
        self.is_expired_at(now_epoch())
    }

    pub fn is_expired_at(&self, now: i64) -> bool {
        match parse_rfc3339(&self.config.expires_at) {
            Some(expires) => now >= expires,
            None => false,
        }
    }

    pub fn display_name(&self) -> String {
        self.config
            .messages
            .quest_name
            .clone()
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| self.config.application.name.clone())
    }

    pub fn game_title(&self) -> &str {
        &self.config.application.name
    }

    pub fn reward_name(&self) -> Option<String> {
        let rewards = &self.config.rewards_config.as_ref()?.rewards;
        let first = rewards.first()?;
        first
            .messages
            .name
            .clone()
            .filter(|s| !s.is_empty())
            .or_else(|| {
                first
                    .messages
                    .name_with_article
                    .clone()
                    .filter(|s| !s.is_empty())
            })
            .or_else(|| {
                first
                    .orb_quantity
                    .filter(|&q| q > 0)
                    .map(|q| format!("{q} Orbs"))
            })
            .or_else(|| {
                first
                    .premium_orb_quantity
                    .filter(|&q| q > 0)
                    .map(|q| format!("{q} Premium Orbs"))
            })
    }

    pub fn status(&self) -> Option<&UserStatus> {
        self.user_status.as_ref()
    }

    /// Picks the task that is most likely to finish quickly and safely.
    ///
    /// Video is first because it is a plain REST progress call with no process or
    /// voice dependency, then activity, then desktop, then stream. Console tasks
    /// are only chosen when nothing else exists, so the UI can explain why the
    /// quest cannot be driven from Linux.
    pub fn best_task(&self) -> Option<TaskChoice> {
        let tasks = &self.config.task_config_v2.as_ref()?.tasks;
        let mut best: Option<TaskChoice> = None;

        for (name, task) in tasks {
            let choice = self.task_choice(name, task);
            if choice.strategy == Strategy::Video {
                return Some(choice);
            }
            if best
                .as_ref()
                .is_none_or(|current| choice.strategy.priority() < current.strategy.priority())
            {
                best = Some(choice);
            }
        }
        best
    }

    fn task_choice(&self, name: &str, task: &Task) -> TaskChoice {
        let kind = if task.kind.is_empty() {
            name
        } else {
            task.kind.as_str()
        };
        let application_id = task
            .applications
            .first()
            .map(|app| app.id.clone())
            .unwrap_or_else(|| self.config.application.id.clone());

        TaskChoice {
            name: name.to_string(),
            target: task.target,
            application_id,
            strategy: strategy_for(kind),
            is_count_based: kind.contains("ACHIEVEMENT"),
        }
    }

    pub fn progress_value(&self, task: &str) -> f64 {
        self.user_status
            .as_ref()
            .map(|status| status.value(task))
            .unwrap_or(0.0)
    }
}

fn strategy_for(kind: &str) -> Strategy {
    if kind.contains("WATCH_VIDEO") {
        return Strategy::Video;
    }
    if kind.contains("PLAY_ON_DESKTOP") {
        return Strategy::Desktop;
    }
    if kind.contains("STREAM_ON_DESKTOP") {
        return Strategy::Stream;
    }
    if kind.contains("PLAY_ACTIVITY") || kind.contains("ACHIEVEMENT_IN_ACTIVITY") {
        return Strategy::Activity;
    }
    if kind.contains("PLAY_ON_XBOX") {
        return Strategy::Unsupported("Xbox console task");
    }
    if kind.contains("PLAY_ON_PLAYSTATION") {
        return Strategy::Unsupported("PlayStation console task");
    }
    Strategy::Unsupported("unknown task type")
}

/// Seconds since the Unix epoch.
pub fn now_epoch() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs().min(i64::MAX as u64) as i64)
        .unwrap_or(0)
}

/// Minimal RFC 3339 parser (the format Discord uses: `2026-12-08T04:00:00+00:00`).
///
/// Pulling a date crate in for one field is not worth the dependency, and this
/// stays testable without a clock.
pub fn parse_rfc3339(input: &str) -> Option<i64> {
    if input.len() < 20 {
        return None;
    }
    let bytes = input.as_bytes();
    if bytes[4] != b'-'
        || bytes[7] != b'-'
        || !matches!(bytes[10], b'T' | b't' | b' ')
        || bytes[13] != b':'
        || bytes[16] != b':'
    {
        return None;
    }
    let year: i64 = input.get(0..4)?.parse().ok()?;
    let month: i64 = input.get(5..7)?.parse().ok()?;
    let day: i64 = input.get(8..10)?.parse().ok()?;
    let hour: i64 = input.get(11..13)?.parse().ok()?;
    let minute: i64 = input.get(14..16)?.parse().ok()?;
    let second: i64 = input.get(17..19)?.parse().ok()?;
    if !(1..=12).contains(&month)
        || !(1..=31).contains(&day)
        || hour > 23
        || minute > 59
        || second > 60
    {
        return None;
    }

    let mut rest = &input[19..];
    if let Some(after_dot) = rest.strip_prefix('.') {
        let digits = after_dot.bytes().take_while(|b| b.is_ascii_digit()).count();
        if digits == 0 {
            return None;
        }
        rest = &after_dot[digits..];
    }

    let offset = if let Some(stripped) = rest.strip_prefix(['Z', 'z']) {
        if !stripped.is_empty() {
            return None;
        }
        0
    } else {
        let sign = match rest.as_bytes().first() {
            Some(b'+') => 1,
            Some(b'-') => -1,
            _ => return None,
        };
        if rest.len() != 6 || rest.as_bytes().get(3) != Some(&b':') {
            return None;
        }
        let hours: i64 = rest.get(1..3)?.parse().ok()?;
        let minutes: i64 = rest.get(4..6)?.parse().ok()?;
        if hours > 23 || minutes > 59 {
            return None;
        }
        sign * (hours * 3600 + minutes * 60)
    };

    let days = days_from_civil(year, month, day);
    Some(days * 86_400 + hour * 3_600 + minute * 60 + second - offset)
}

/// Days since 1970-01-01 for a proleptic Gregorian date (Howard Hinnant).
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let year_of_era = year - era * 400;
    let shifted_month = (month + 9) % 12;
    let day_of_year = (153 * shifted_month + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_discord_timestamp() {
        assert_eq!(parse_rfc3339("1970-01-01T00:00:00+00:00"), Some(0));
        assert_eq!(
            parse_rfc3339("2026-12-08T04:00:00+00:00"),
            Some(1_796_702_400)
        );
        assert_eq!(
            parse_rfc3339("2026-12-08T07:00:00+03:00"),
            Some(1_796_702_400)
        );
    }

    #[test]
    fn rejects_garbage() {
        assert_eq!(parse_rfc3339(""), None);
        assert_eq!(parse_rfc3339("not a date"), None);
        assert_eq!(parse_rfc3339("2026-12-08T04:00:00"), None);
        assert_eq!(parse_rfc3339("2026x12x08T04:00:00Z"), None);
    }

    #[test]
    fn parses_lowercase_z() {
        assert_eq!(parse_rfc3339("1970-01-01t00:00:00z"), Some(0));
    }
}
