<div align="center">

<!-- <img src="assets/logo.png" alt="Discord-Quest-GTK Logo" width="110" /> -->

# Discord-Quest-GTK

**Native Linux Discord Quest manager and auto-completer.**  
*Pure Rust • GTK4 + Libadwaita • REST quest engine • Wayland & X11 • x86_64 & ARM64*

[![Version](https://img.shields.io/badge/Version-v0.1.0-0ea5e9.svg)](https://github.com/Qyzom/Discord-Quest-GTK/releases)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-2021_Edition-orange.svg)](https://www.rust-lang.org/)
[![UI](https://img.shields.io/badge/UI-GTK4_%2B_Libadwaita-blueviolet.svg)](https://gnome.pages.gitlab.gnome.org/libadwaita/)
[![Platform](https://img.shields.io/badge/Platform-Linux_x86__64%20%7C%20ARM64-brightgreen.svg)]()

</div>

---

### Overview

**Discord-Quest-GTK** is a lightweight, native Linux desktop application built in pure Rust with **GTK4** and **Libadwaita** to browse, enroll in, and complete Discord Quests without downloading massive game binaries or running laggy Electron/browser wrappers.

---

### Project status

`v0.1.0` is the first working build. It does two things end to end:

1. **Account discovery** — finds every logged-in Discord session on the machine,
   from the official client and from forks, and verifies which tokens are alive.
2. **Autonomous quests** — parses the full quest feed, enrols, drives progress and
   claims the reward without the game installed.

What works today:

- Scans native (`~/.config`), Flatpak (`~/.var/app`) and Snap (`~/snap`) profiles.
- Finds Discord Stable/PTB/Canary/Development, Vesktop, Equibop, Equicord,
  ArmCord, Legcord, WebCord, Dorion, GoofCord and unknown `*cord` forks by
  profile name, so a fork released tomorrow is picked up too.
- Reads tokens out of Chromium LevelDB in both UTF-8 and UTF-16LE, decodes the
  account id from the token itself (no network needed), and merges the same
  account seen in several clients into one card with several sources.
- Verifies tokens with a single `GET /users/@me` and shows the account name.
- Fetches `GET /quests/@me` and understands every task type Discord sends:
  `PLAY_ON_DESKTOP`, `WATCH_VIDEO`, `WATCH_VIDEO_ON_MOBILE`, `PLAY_ACTIVITY`,
  `ACHIEVEMENT_IN_ACTIVITY`, `PLAY_ON_XBOX`, `PLAY_ON_PLAYSTATION` and
  `STREAM_ON_DESKTOP`.
- Completes **video** quests with `/video-progress` ticks on the native player
  cadence. Discord has not handed out a `WATCH_VIDEO` quest to the test account
  yet, so this path follows the client's request contract but has not been
  exercised against a live video quest; desktop quests are fully proven.
- Completes **desktop and activity** quests with `/heartbeat` using a DM call
  stream key and the same `application_id` field the official client sends.
- Auto-enrols, auto-claims, runs in the background, one quest at a time per
  account, and reports live progress in the GTK window.
- **Realistic pacing**, on by default: a random 20–120 s wait before the first
  quest, 45–240 s between quests, a 5–30 s warm-up before the first heartbeat,
  26–38 s heartbeat drift, a shuffled quest order and a 20–120 s pause before
  claiming. It is not an anti-detection
  guarantee — nothing is — but a run no longer looks like a metronome.
  `--fast` restores the fixed cadence.
- If Discord challenges a reward claim with hCaptcha, the app says so instead of
  failing silently: the quest is marked complete and the reward is collected
  with one click in the Discord client. The app does not try to solve captchas.
- Console (`Xbox`, `PlayStation`) tasks and `STREAM_ON_DESKTOP` (a real Go Live
  with a viewer) are detected and skipped with an explanation: they cannot be
  driven from a Linux desktop.
- Keeps every token in memory only: `Zeroizing` buffers, redacted `Debug`, no
  token in the settings file, the log or any UI string.

Not implemented: `/proc` process spoofing, CDP injection and the OAuth /
Discord Says bypass. The public application metadata for every current quest has
**no `linux` executable entry**, so a fake `/proc` process cannot match Discord's
detectable-games database. The heartbeat path is the one that actually moves the
progress bar, and that is what this build uses.

---

### Screenshots

![Quests page with live progress](assets/screenshots/quests.png)

---

### Key Features

- **Native GTK4 + Libadwaita UI:** Fast, responsive GNOME-native interface with dark/light theme support, zero WebView/Electron overhead, and minimal memory footprint.
- **Automatic Token Discovery:** Locates Discord session tokens across native installs, Flatpak sandboxes, Snap confinement and client forks (Vesktop, Equibop, Equicord, ArmCord, Legcord, WebCord and any future `*cord`), reading Chromium LevelDB directly. Values that are encrypted (`v10`/`v11`, Secret Service) are reported instead of guessed.
- **Every Quest Type Parsed:** The dashboard shows the actual task, target, reward and expiry for desktop, video, activity and console quests. Unsupported ones say why instead of pretending to work.
- **Autonomous Completion Engine:** Enrols, sends progress, waits out the target time with a natural cadence, and claims the reward. Runs in the background while the window is open, and headless from the CLI.
- **Safety Rails:** One quest at a time per account, no retry storms, `429` is honoured, and every request uses the official Linux client's user agent and `X-Super-Properties`.

---

### How It Works

1. **Discovery:** Reads Discord tokens locally (strictly in-memory; never written to logs or sent to third-party servers).
2. **Verification:** One `GET /users/@me` per account, so a dead token is marked dead instead of producing silent failures later.
3. **Feed:** `GET /quests/@me` is parsed into a typed model, including `task_config_v2`, `user_status.progress` and the sealed traffic metadata.
4. **Enrolment:** `POST /quests/{id}/enroll` with the same body the client sends.
5. **Completion:**
   - **Video quests:** `POST /quests/{id}/video-progress` every 7–9.5 seconds, advancing the timestamp by real elapsed time.
   - **Desktop / activity quests:** `POST /quests/{id}/heartbeat` every 26–38 seconds with a `call:<dm>:<user_id>` stream key and the quest's `application_id`, then a terminal beat when Discord marks the quest complete.
   - **Console / Go Live quests:** skipped with a visible reason.
6. **Reward:** `POST /quests/{id}/claim-reward` immediately after completion, unless disabled in the UI.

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

---

### Installation

v0.1.0 ships as source. GTK4 and Libadwaita are needed on the system, the rest is
in `Cargo.lock`:

```bash
git clone https://github.com/Qyzom/Discord-Quest-GTK.git
cd Discord-Quest-GTK
cargo build --release

./target/release/discord-quest-gtk           # GUI
./target/release/discord-quest-gtk --scan    # headless: find accounts, no tokens printed
./target/release/discord-quest-gtk --quests  # headless: show the quest feed
./target/release/discord-quest-gtk --run-quests  # headless: run the engine
```

Prebuilt AppImage / .deb / .rpm / PKGBUILD packages are **not published yet**;
`packaging/` does not exist in this repository.

---

### Headless mode

Discovery and the quest engine run without a display server, which is useful for
scripting, servers and for checking what the GUI will see:

```bash
cargo run -- --scan                  # find accounts, print ids and sources, no tokens
cargo run -- --scan --verify         # also call GET /users/@me for each account
cargo run -- --quests                # verify, fetch and print the quest feed
cargo run -- --run-quests            # complete every supported quest
cargo run -- --run-quests --only ID  # complete one quest by id
cargo run -- --run-quests --fast     # same, with the fixed 30 s cadence
```

---

### Disclaimer

Automating Discord Quests may violate Discord's Terms of Service. This tool executes all requests locally using your own client session. Use at your own risk.

---

### License

Licensed under **MIT** — see [LICENSE](LICENSE).
