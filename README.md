<div align="center">

<img src="assets/icons/discord-quest-gtk.svg" alt="Discord-Quest-GTK Logo" width="96" />

# QQuests (Discord-Quest-GTK)

[![Version](https://img.shields.io/badge/Version-v0.1.2-blue.svg)](https://github.com/Qyzom/Discord-Quest-GTK/releases/latest)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-2021_Edition-orange.svg)](https://www.rust-lang.org/)
[![UI](https://img.shields.io/badge/UI-GTK4_%2B_Libadwaita-blueviolet.svg)](https://gnome.pages.gitlab.gnome.org/libadwaita/)

Native Linux Discord Quest manager and auto-completer built with **Rust**, **GTK4**, and **Libadwaita**.

</div>

---

> [!CAUTION]
> **Disclaimer & Enforcement Notice**  
> Automating Discord Quests violates Discord's Terms of Service. **You use this tool entirely at your own risk.** Discord actively detects quest automation and has issued quest suspensions (`questAccessSuspendedUntil`) and account standing strikes. Do not run on accounts you cannot afford to lose.

---

## Overview

**QQuests (Discord-Quest-GTK)** is a native Linux desktop and CLI application written in pure Rust (`gtk4` + `libadwaita`) to inspect, enroll in, and complete Discord Quests via Discord's REST API without downloading game binaries or running Electron wrappers.

<div align="center">
  <img src="assets/screenshots/quests.png" alt="QQuests Main Window" width="760" />
</div>

---

## Features

- **Automatic Token Discovery:** Scans local Discord clients (Stable, PTB, Canary, Vesktop, Vencord, Flatpak/Snap) for active session tokens.
- **Encrypted Token Vault (`tokens.enc`):** Opt-in AES-256-GCM encrypted on-disk token storage (`0600`) when **Remember accounts** is enabled in Settings.
- **Quest Strategies:** Supports `WATCH_VIDEO`, `WATCH_VIDEO_ON_MOBILE`, `PLAY_ON_DESKTOP`, `STREAM_ON_DESKTOP`, and `ACHIEVEMENT_IN_ACTIVITY` quests via `/video-progress` and `/heartbeat`.
- **Realistic Pacing:** Configurable heartbeat jitter, warmup, and inter-quest delays (plus hardcoded `20–120s` start and pre-claim gaps).
- **7-Language UI (`i18n`):** Native localization in English, Russian, Ukrainian, German, Spanish, French, and Chinese.
- **System Tray & CLI:** Optional `ksni` StatusNotifierItem tray integration, `--minimized` autostart support, and headless CLI mode.

---

## Installation

### Prebuilt Releases

Download the latest release from [**Releases**](https://github.com/Qyzom/Discord-Quest-GTK/releases/latest) when available.

### Building from Source

```bash
cargo build --release
./target/release/discord-quest-gtk
```

Requires Rust 1.82+, GTK4 (`libgtk-4-dev`), and Libadwaita (`libadwaita-1-dev`).

---

## Usage

- **GUI:**
  ```bash
  discord-quest-gtk
  discord-quest-gtk --minimized
  ```
- **CLI:**
  ```bash
  discord-quest-gtk --help
  ```

---

## Project Structure

```text
Discord-Quest-GTK/
├── assets/
│   ├── icons/discord-quest-gtk.svg
│   ├── io.github.qyzom.DiscordQuestGtk.desktop
│   └── screenshots/{accounts,quests,settings}.png
├── src/
│   ├── core/
│   │   ├── api.rs                     # Discord REST API client
│   │   ├── cli.rs                     # Headless CLI runner
│   │   ├── config.rs                  # XDG settings & autostart
│   │   ├── engine.rs                  # Quest execution engine
│   │   ├── i18n.rs                    # 7-language localization
│   │   ├── log.rs                     # Structured logging
│   │   ├── quest.rs                   # Quest models & strategies
│   │   ├── token.rs                   # Local client token scanner
│   │   └── vault.rs                   # AES-256-GCM encrypted token vault
│   ├── ui/
│   │   ├── accounts.rs                # Accounts tab
│   │   ├── design.rs                  # Theme & styling helpers
│   │   ├── log.rs                     # Log viewer panel
│   │   ├── mod.rs                     # Main GTK4/Adwaita window & state
│   │   ├── quests.rs                  # Quests tab
│   │   ├── settings.rs                # Settings tab
│   │   ├── shell.rs                   # Window shell helpers
│   │   └── tray.rs                    # ksni system tray integration
│   ├── lib.rs
│   └── main.rs
├── tests/
│   ├── core_tests.rs
│   └── quest_tests.rs
├── CHANGELOG.md
├── AGENTS.md
├── README.md
└── LICENSE
```

---

## License

MIT License — see [LICENSE](LICENSE) for details.
