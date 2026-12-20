//! XDG paths and persisted preferences.
//!
//! Settings are stored in `settings.json` (`0600`). Discovered tokens are only
//! persisted when `remember_accounts` is enabled, in the AES-256-GCM encrypted
//! `tokens.enc` vault (`0600`).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::core::i18n::Lang;

const APP_DIR: &str = "discord-quest-gtk";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ColorScheme {
    #[default]
    System,
    Light,
    Dark,
}

impl ColorScheme {
    pub fn index(self) -> u32 {
        match self {
            Self::System => 0,
            Self::Light => 1,
            Self::Dark => 2,
        }
    }

    pub fn from_index(index: u32) -> Self {
        match index {
            1 => Self::Light,
            2 => Self::Dark,
            _ => Self::System,
        }
    }
}

pub fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/"))
}

pub fn config_home() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join(".config"))
}

pub fn app_config_dir() -> PathBuf {
    config_home().join(APP_DIR)
}

pub fn settings_path() -> PathBuf {
    app_config_dir().join("settings.json")
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Call `GET /users/@me` for every discovered account right after a scan.
    pub verify_on_start: bool,
    /// Show profile and LevelDB paths in the account rows.
    pub show_paths: bool,
    /// Start the quest engine as soon as an account verifies.
    pub auto_complete: bool,
    /// Claim the reward right after Discord marks a quest complete.
    pub claim_rewards: bool,
    /// Random gaps between quests and drifting heartbeats instead of a fixed
    /// machine cadence.
    pub realistic_pacing: bool,
    /// Interface language (`en` / `ru` / `uk` / `de` / `es` / `fr` / `zh`).
    pub language: Lang,
    /// Adwaita color scheme preference (`system` / `light` / `dark`).
    pub color_scheme: ColorScheme,
    /// Hide window to system tray instead of quitting on close.
    pub minimize_to_tray: bool,
    /// Start hidden in the system tray.
    pub start_minimized: bool,
    /// Create/remove XDG autostart desktop entry.
    pub autostart: bool,
    /// Stop immediately if Discord reports quest suspension/block.
    pub respect_suspension: bool,
    /// Maximum number of log lines kept in the Log view.
    pub log_limit: usize,
    /// Enabled quest strategies.
    pub run_desktop: bool,
    pub run_video: bool,
    pub run_activity: bool,
    /// Only run quests that reward Discord Orbs.
    pub only_orbs: bool,
    /// Save discovered accounts encrypted on disk (AES-256-GCM).
    pub remember_accounts: bool,
    /// Numeric anti-fraud timing windows (seconds).
    pub heartbeat_min_s: u64,
    pub heartbeat_max_s: u64,
    pub between_min_s: u64,
    pub between_max_s: u64,
    pub warmup_max_s: u64,
    /// Background auto-poll interval in minutes (0 = disabled).
    pub auto_poll_minutes: u32,
    /// Maximum quests to complete per account per day (0 = unlimited).
    pub max_quests_per_day: u32,
    /// Random +/- jitter applied to `max_quests_per_day`.
    pub daily_limit_jitter: u32,
    /// Restrict autonomous quest runs to a local time-of-day window.
    pub active_hours_enabled: bool,
    pub active_start_hour: u8,
    pub active_end_hour: u8,
    /// Random +/- offset in minutes applied to active window boundaries.
    pub active_window_jitter_min: u32,
    /// Take a longer break after completing this many quests in a pass (0 = disabled).
    pub session_break_after: u32,
    pub session_break_min_s: u64,
    pub session_break_max_s: u64,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            verify_on_start: true,
            show_paths: false,
            auto_complete: true,
            claim_rewards: true,
            realistic_pacing: true,
            language: Lang::En,
            color_scheme: ColorScheme::System,
            minimize_to_tray: true,
            start_minimized: false,
            autostart: false,
            respect_suspension: true,
            log_limit: 250,
            run_desktop: true,
            run_video: true,
            run_activity: true,
            only_orbs: false,
            remember_accounts: false,
            heartbeat_min_s: 28,
            heartbeat_max_s: 52,
            between_min_s: 180,
            between_max_s: 600,
            warmup_max_s: 75,
            auto_poll_minutes: 0,
            max_quests_per_day: 0,
            daily_limit_jitter: 1,
            active_hours_enabled: false,
            active_start_hour: 9,
            active_end_hour: 23,
            active_window_jitter_min: 30,
            session_break_after: 3,
            session_break_min_s: 600,
            session_break_max_s: 1800,
        }
    }
}

impl Settings {
    pub fn load() -> Self {
        let path = settings_path();
        let Ok(bytes) = fs::read(&path) else {
            return Self::default();
        };
        let mut settings: Self = serde_json::from_slice(&bytes).unwrap_or_else(|_| Self::default());
        settings.normalize();
        settings
    }

    pub fn normalize(&mut self) {
        self.heartbeat_min_s = self.heartbeat_min_s.max(5);
        if self.heartbeat_max_s < self.heartbeat_min_s {
            self.heartbeat_max_s = self.heartbeat_min_s;
        }
        if self.between_max_s < self.between_min_s {
            self.between_max_s = self.between_min_s;
        }
        if self.session_break_max_s < self.session_break_min_s {
            self.session_break_max_s = self.session_break_min_s;
        }
        self.active_start_hour = self.active_start_hour.min(23);
        self.active_end_hour = self.active_end_hour.min(23);
    }

    pub fn save(&self) -> io::Result<()> {
        let dir = app_config_dir();
        fs::create_dir_all(&dir)?;
        let target = settings_path();
        let payload = serde_json::to_vec_pretty(self)
            .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
        write_private_atomic(&target, &payload)
    }

    /// Creates or removes `~/.config/autostart/io.github.qyzom.DiscordQuestGtk.desktop`.
    pub fn sync_autostart(&self) -> io::Result<()> {
        let dir = config_home().join("autostart");
        let path = dir.join("io.github.qyzom.DiscordQuestGtk.desktop");
        if !self.autostart {
            match fs::remove_file(&path) {
                Ok(()) => return Ok(()),
                Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(()),
                Err(err) => return Err(err),
            }
        }
        fs::create_dir_all(&dir)?;
        // `current_exe()` points inside AppImage's temporary mount. Use the
        // original AppImage path when available so the entry survives logout.
        let exe = std::env::var_os("APPIMAGE")
            .map(PathBuf::from)
            .or_else(|| std::env::current_exe().ok())
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "discord-quest-gtk".to_string());
        let quoted_exe = if exe.contains(' ') && !exe.starts_with('"') {
            format!("\"{exe}\"")
        } else {
            exe
        };
        let exec_line = if self.start_minimized {
            format!("{quoted_exe} --minimized")
        } else {
            quoted_exe
        };
        let content = format!(
            "[Desktop Entry]\n\
             Type=Application\n\
             Name=QQuests\n\
             Comment=Native GTK4 / Libadwaita Discord Quest manager\n\
             Exec={exec_line}\n\
             Icon=io.github.qyzom.DiscordQuestGtk\n\
             Terminal=false\n\
             X-GNOME-Autostart-enabled=true\n"
        );
        fs::write(path, content)
    }
}

pub fn daily_stats_path() -> PathBuf {
    app_config_dir().join("daily_stats.json")
}

/// Returns `(YYYY-MM-DD, minutes_since_midnight)` in the user's local timezone.
pub fn local_date_and_minutes() -> (String, u32) {
    if let Ok(now) = glib::DateTime::now_local() {
        let date = now
            .format("%Y-%m-%d")
            .map(|s| s.to_string())
            .unwrap_or_else(|_| "1970-01-01".to_string());
        let minutes = (now.hour().max(0) as u32) * 60 + (now.minute().max(0) as u32);
        return (date, minutes);
    }
    ("1970-01-01".to_string(), 0)
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DailyAccountStat {
    pub date: String,
    pub count: u32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DailyStats {
    #[serde(default)]
    pub accounts: std::collections::HashMap<String, DailyAccountStat>,
}

impl DailyStats {
    pub fn load() -> Self {
        let path = daily_stats_path();
        let Ok(bytes) = fs::read(&path) else {
            return Self::default();
        };
        serde_json::from_slice(&bytes).unwrap_or_default()
    }

    pub fn save(&self) -> io::Result<()> {
        let dir = app_config_dir();
        fs::create_dir_all(&dir)?;
        let target = daily_stats_path();
        let payload = serde_json::to_vec_pretty(self)
            .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
        write_private_atomic(&target, &payload)
    }

    pub fn count_for(&self, account_key: &str, date: &str) -> u32 {
        self.accounts
            .get(account_key)
            .filter(|entry| entry.date == date)
            .map(|entry| entry.count)
            .unwrap_or(0)
    }

    pub fn increment(&mut self, account_key: &str, date: &str) -> u32 {
        let entry = self.accounts.entry(account_key.to_string()).or_default();
        if entry.date != date {
            entry.date = date.to_string();
            entry.count = 0;
        }
        entry.count = entry.count.saturating_add(1);
        entry.count
    }
}

/// Atomically writes `bytes` to `path` with `0o600` permissions from creation.
pub(crate) fn write_private_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    use std::io::Write;
    let tmp_path = path.with_extension("tmp");
    {
        let mut opts = fs::OpenOptions::new();
        opts.write(true).create(true).truncate(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        let mut file = opts.open(&tmp_path)?;
        file.write_all(bytes)?;
        file.sync_all()?;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&tmp_path, fs::Permissions::from_mode(0o600))?;
    }
    fs::rename(&tmp_path, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_roundtrip_keeps_tokens_out() {
        let json = serde_json::to_string(&Settings::default()).unwrap();
        assert!(!json.contains("token"));
        assert!(json.contains("verify_on_start"));
    }
}
