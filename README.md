<div align="center">

<img src="assets/icons/discord-quest-gtk.svg" alt="Discord-Quest-GTK Logo" width="96" />

# QQuests (Discord-Quest-GTK)

**Native Linux Discord Quest manager and auto-completer.**  
*Pure Rust • GTK4 + Libadwaita • REST quest engine • 7 languages (EN/RU/UK/DE/ES/FR/ZH) • Wayland & X11*

[![Version](https://img.shields.io/badge/Version-v0.1.1-0ea5e9.svg)](https://github.com/Qyzom/Discord-Quest-GTK/releases)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-2021_Edition-orange.svg)](https://www.rust-lang.org/)
[![UI](https://img.shields.io/badge/UI-GTK4_%2B_Libadwaita-blueviolet.svg)](https://gnome.pages.gitlab.gnome.org/libadwaita/)
[![Platform](https://img.shields.io/badge/Platform-Linux_x86__64%20%7C%20ARM64-brightgreen.svg)]()

</div>

---

> [!CAUTION]
> **Disclaimer & Enforcement Notice / Отказ от ответственности**  
> This software is provided strictly for **educational and research purposes**. Automating Discord Quests violates Discord's Terms of Service. **You use this tool entirely at your own risk.** The authors and contributors assume no responsibility or liability for any account restrictions, strikes, or bans.
>
> - **Active Enforcement (since April 2026):** Discord actively detects and penalizes quest automation. Accounts have received system notifications, **10–15 day quest access suspensions** (`questAccessSuspendedUntil` / `"Inauthentic Quest Completion"`), and **Account Standing violations** (account-wide strikes). Enforcement is automated and unpredictable — some users are flagged within days, while others are not.
> - **Suspension Handling:** When `questAccessSuspendedUntil` or `questEnrollmentBlockedUntil` is present in `GET /quests/@me`, **Discord-Quest-GTK** logs the restriction date instead of silently hammering the API.
> - **Executable Fingerprints:** Discord's desktop client heartbeats can carry an `executable_fingerprint` attestation produced by a real running binary. External REST tools (and client-side spoofers without a real game process) do not produce this attestation.
> - **Telemetry Blockers Do Not Hide Quests:** Blocking analytics/telemetry (e.g., `NoTrack` in client mods) only stops product telemetry events. Quest progress is credited through `/quests/{id}/heartbeat` and `/quests/{id}/video-progress` — the functional requests themselves.
> - **Do Not Run on Accounts You Cannot Afford to Lose:** Realistic pacing (`20–120s` start delay, `45–240s` between quests, `26–38s` jittered heartbeats, `20–120s` pre-claim pause) removes obvious metronome patterns, **not** detection risk.
> - **Account Switcher:** Inactive accounts in Discord's built-in switcher are not stored in plaintext in LevelDB. Switch to each account once in your client and click **Refresh**, or enable **Save tokens encrypted on disk (AES-256)** in **Settings**.

---

### Overview

**QQuests** is a lightweight, native Linux desktop application built in pure Rust with **GTK4** and **Libadwaita** (following GNOME Human Interface Guidelines) to browse, enroll in, and complete Discord Quests without downloading massive game binaries or running Electron/browser wrappers.

<div align="center">
  <img src="assets/screenshots/quests.png" alt="QQuests Main Window" width="820" />
</div>

---

### Key Features

- **Native GTK4 + Libadwaita UI:** Built with a dedicated design system (`src/ui/design.rs`), `AdwViewStack`, `AdwToastOverlay`, and `AdwStyleManager` (System / Light / Dark themes).
- **7-Language Live Localization:** Native internationalization (`src/core/i18n.rs`) supporting **English** (default), **Русский**, **Українська**, **Deutsch**, **Español**, **Français**, and **中文** with instant switching in Settings.
- **Multi-Client Token Discovery:** Scans native (`~/.config`), Flatpak (`~/.var/app`), and Snap (`~/snap`) profiles for Discord Stable/PTB/Canary/Development, Vesktop, Equibop, Equicord, ArmCord, Legcord, WebCord, Dorion, GoofCord, and `*cord` forks.
- **In-Memory Security:** Tokens are stored in `Zeroizing<String>` buffers, redacted from all logs and error messages, and never written to disk.
- **Quest Support (Honest Scope):**
  - **Supported via REST:** `PLAY_ON_DESKTOP` (via `/heartbeat`), `PLAY_ACTIVITY` (via `/heartbeat`), and `WATCH_VIDEO` / `WATCH_VIDEO_ON_MOBILE` (via `/video-progress`).
  - **Not supported without client injection / risky forgery:** `STREAM_ON_DESKTOP` (requires a live Go Live stream and `ApplicationStreamingStore` client injection) and `ACHIEVEMENT_IN_ACTIVITY` (requires forging OAuth2 activity grants on `discordsays.com`, which carries the highest ban risk).
  - **Unsupported:** `PLAY_ON_XBOX` and `PLAY_ON_PLAYSTATION` console quests cannot be run from Linux and are skipped.
- **Realistic Pacing:** Randomized gaps between quests, warm-up delays, and jittered heartbeat intervals (with `--fast` available for CLI testing).
- **Headless CLI:** Full terminal support via `--scan`, `--verify`, `--quests`, `--run-quests`, `--only <id>`, `--fast`, `--help`, and `--version`.

---

### Screenshots

| Quests | Accounts | Settings |
| :---: | :---: | :---: |
| ![Quests](assets/screenshots/quests.png) | ![Accounts](assets/screenshots/accounts.png) | ![Settings](assets/screenshots/settings.png) |

---

### Building from Source

```bash
# Arch / CachyOS
sudo pacman -S gtk4 libadwaita pkgconf base-devel rust

# Ubuntu / Debian
sudo apt install libgtk-4-dev libadwaita-1-dev pkg-config build-essential

# Build & Test
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```

### Usage

```bash
./target/release/discord-quest-gtk               # Launch GTK4 GUI
./target/release/discord-quest-gtk --scan        # Find local sessions (no tokens printed)
./target/release/discord-quest-gtk --scan --verify
./target/release/discord-quest-gtk --quests      # List quests in terminal
./target/release/discord-quest-gtk --run-quests  # Run quests headlessly
./target/release/discord-quest-gtk --help        # Show all CLI options
```

---

### Architecture

```text
src/
├── core/
│   ├── api.rs       # Discord REST v10 client (identity, quests, heartbeat, video-progress, claim)
│   ├── cli.rs       # Headless CLI (--scan, --quests, --run-quests, --help)
│   ├── config.rs    # XDG paths & settings.json (language, color_scheme, automation toggles)
│   ├── engine.rs    # Autonomous quest loop, pacing, and UI view models
│   ├── i18n.rs      # Native RU / EN localization
│   ├── log.rs       # LogEntry + token redaction
│   ├── quest.rs     # Quest/task models, strategy selection, RFC 3339 parser
│   └── token.rs     # LevelDB token discovery & account grouping
└── ui/
    ├── design.rs    # GTK4/Adwaita design system (6pt spacing, tones, AdwStyleManager)
    ├── mod.rs       # AdwApplicationWindow shell, ToastOverlay, worker bridge
    ├── quests.rs    # Quest cards, filtering, incremental progress updates
    ├── accounts.rs  # Account & client cards
    ├── log.rs       # Diagnostic log panel
    ├── settings.rs  # Preferences, tray/autostart toggles & About dialog
    └── tray.rs      # System tray (StatusNotifierItem via ksni)
```
