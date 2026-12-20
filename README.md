<div align="center">

<img src="assets/icons/discord-quest-gtk.svg" alt="Discord-Quest-GTK Logo" width="96" />

# QQuests (Discord-Quest-GTK)

[![Version](https://img.shields.io/badge/Version-v1.2.0-blue.svg)](https://github.com/Qyzom/Discord-Quest-GTK/releases/latest)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-2021_Edition-orange.svg)](https://www.rust-lang.org/)
[![UI](https://img.shields.io/badge/UI-GTK4_%2B_Libadwaita-blueviolet.svg)](https://gnome.pages.gitlab.gnome.org/libadwaita/)

Native Linux Discord Quest manager and auto-completer built with **Rust**, **GTK4**, and **Libadwaita**.

> **Status:** Actively maintained as long as this repository is not archived. The project is intentionally small and self-contained, so it does not require frequent updates — patches are released primarily when Discord's anti-fraud or quest API changes.

</div>

---

> [!CAUTION]
> **Disclaimer & Enforcement Notice**  
> Automating Discord Quests violates Discord's Terms of Service. **You use this tool entirely at your own risk.** Discord actively detects quest automation and has issued quest suspensions (`questAccessSuspendedUntil`) and account standing strikes. Do not run on accounts you cannot afford to lose.

---

## Overview

**QQuests (Discord-Quest-GTK)** is a native Linux desktop application written in pure Rust (`gtk4` + `libadwaita`) to inspect, enroll in, and complete Discord Quests via Discord's REST API without downloading game binaries or running Electron wrappers.

<div align="center">
  <img src="assets/screenshots/quests.png" alt="QQuests Main Window" width="760" />
</div>

---

## Features

- **Automatic Token Discovery:** Scans local Discord clients (Stable, PTB, Canary, Vesktop, Vencord, Flatpak/Snap) for active session tokens.
- **Encrypted Token Vault (`tokens.enc`):** Opt-in AES-256-GCM encrypted on-disk token storage (`0600`) when **Save tokens encrypted on disk** is enabled in Settings.
- **Quest Strategies:** Supports `WATCH_VIDEO`, `WATCH_VIDEO_ON_MOBILE`, `PLAY_ON_DESKTOP`, `STREAM_ON_DESKTOP`, `PLAY_ACTIVITY`, and `ACHIEVEMENT_IN_ACTIVITY` quests via `/video-progress` and `/heartbeat`.
- **Realistic Pacing & Time Spoofing:** Configurable heartbeat jitter (`28–52s`), warmup (`15–75s`), inter-quest delays (`180–600s`), start/pre-claim gaps (`45–240s`), daily quest limits with per-day jitter, local active-hours windows with boundary jitter, session breaks, and jittered auto-polling.
- **7-Language UI (`i18n`):** Native localization in English, Russian, Ukrainian, German, Spanish, French, and Chinese.
- **System Tray & Autostart:** Optional `ksni` StatusNotifierItem tray integration and `--minimized` autostart support.

---

## Installation

### Prebuilt Releases

Download `.AppImage`, `.deb`, or `.rpm` packages (`x86_64` / `aarch64`) from [**Releases**](https://github.com/Qyzom/Discord-Quest-GTK/releases/latest).

### Building from Source

```bash
cargo build --release
./target/release/discord-quest-gtk
```

Requires Rust 1.82+, GTK4 (`libgtk-4-dev`), Libadwaita (`libadwaita-1-dev`), and D-Bus (`libdbus-1-dev`).

---

## Usage

```bash
discord-quest-gtk
discord-quest-gtk --minimized
```

- **Accounts:** Discovered profiles are verified against Discord (`GET /users/@me`). Use the trash button to remove an unverified account (and remove it from `tokens.enc` if vault storage is enabled). A later scan can rediscover an account still present in a client profile.
- **Quests:** Filter by status (`All`, `Available`, `Completed`), switch between verified accounts, run all eligible quests or a single quest, and claim completed rewards.
- **Settings:** Configure language, Adwaita color scheme (`System`, `Light`, `Dark`), quest type filters, realistic pacing windows, daily limits, active hours, and tray/autostart behavior. Settings are saved to `~/.config/discord-quest-gtk/settings.json` (`0600`).

---

## License

MIT License — see [LICENSE](LICENSE) for details.
