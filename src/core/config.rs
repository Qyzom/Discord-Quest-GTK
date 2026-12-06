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
        }
    }
}

impl Settings {
    pub fn load() -> Self {
        let path = settings_path();
        let Ok(bytes) = fs::read(&path) else {
            return Self::default();
        };
        serde_json::from_slice(&bytes).unwrap_or_else(|_| Self::default())
    }

    pub fn save(&self) -> io::Result<()> {
        let dir = app_config_dir();
        fs::create_dir_all(&dir)?;
        let target = settings_path();
        let temporary = dir.join("settings.json.tmp");
        let payload = serde_json::to_vec_pretty(self)
            .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;

        fs::write(&temporary, payload)?;
        set_private_permissions(&temporary)?;
        fs::rename(&temporary, &target)?;
        Ok(())
    }

    /// Creates or removes `~/.config/autostart/io.github.qyzom.DiscordQuestGtk.desktop`.
    pub fn sync_autostart(&self) -> io::Result<()> {
        let dir = config_home().join("autostart");
        let path = dir.join("io.github.qyzom.DiscordQuestGtk.desktop");
        if !self.autostart {
            if path.exists() {
                fs::remove_file(path)?;
            }
            return Ok(());
        }
        fs::create_dir_all(&dir)?;
        let exe = std::env::current_exe()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|_| "discord-quest-gtk".to_string());
        let exec_line = if self.start_minimized {
            format!("{exe} --minimized")
        } else {
            exe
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

#[cfg(unix)]
fn set_private_permissions(path: &Path) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o600))
}

#[cfg(not(unix))]
fn set_private_permissions(_path: &Path) -> io::Result<()> {
    Ok(())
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
