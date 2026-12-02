<div align="center">

<!-- <img src="assets/logo.png" alt="Discord-Quest-GTK Logo" width="110" /> -->

# Discord-Quest-GTK

**Native Linux Discord Quest helper & process spoofer.**  
*Pure Rust • GTK4 + Libadwaita • Native `/proc` Spoofing • Wayland & X11 • x86_64 & ARM64*

[![Version](https://img.shields.io/badge/Version-v0.1.0--dev-0ea5e9.svg)](https://github.com/Qyzom/Discord-Quest-GTK/releases)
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

`v0.1.0-dev` is the **account discovery** milestone: the app finds every logged-in
Discord session on the machine, from the official client and from forks, and
verifies which tokens are still alive. The quest engine (enrolment, progress
heartbeats, process spoofing, CDP) is the next milestone and is **not implemented
yet** — nothing in this build touches quests.

What works today:

- Scans native (`~/.config`), Flatpak (`~/.var/app`) and Snap (`~/snap`) profiles.
- Finds Discord Stable/PTB/Canary/Development, Vesktop, Equibop, Equicord,
  ArmCord, Legcord, WebCord, Dorion, GoofCord and unknown `*cord` forks by
  profile name, so a fork released tomorrow is picked up too.
- Reads tokens out of Chromium LevelDB in both UTF-8 and UTF-16LE, decodes the
  account id from the token itself (no network needed), and merges the same
  account seen in several clients into one card with several sources.
- Verifies tokens with a single `GET /users/@me` and shows the account name.
- Keeps every token in memory only: `Zeroizing` buffers, redacted `Debug`, no
  token in the settings file, the log or any UI string.

---

### Key Features

- **Native GTK4 + Libadwaita UI:** Fast, responsive GNOME-native interface with dark/light theme support, zero WebView/Electron overhead, and minimal memory footprint.
- **Automatic Token Discovery:** Locates Discord session tokens across native installs, Flatpak sandboxes, Snap confinement and client forks (Vesktop, Equibop, Equicord, ArmCord, Legcord, WebCord and any future `*cord`), reading Chromium LevelDB directly. Values that are encrypted (`v10`/`v11`, Secret Service) are reported instead of guessed.
- **Linux-Native Process Spoofing:** Simulates detectable game processes directly through `/proc`-compatible dummy ELF spawning (`argv[0]`, `prctl(PR_SET_NAME)`, and isolated executable paths) without Wine or Windows `.exe` stubs.
- **CDP Fallback Mode:** Optional Chrome DevTools Protocol (`--remote-debugging-port`) integration for video/stream quests and environments where local process detection is restricted.
- **Quest Dashboard & Timers:** Real-time quest list, progress tracking, countdown timers, and automatic cleanup of temporary spoofed processes on completion or exit.

---

### How It Works

1. **Discovery:** Reads your active Discord token locally (strictly in-memory; never written to logs or sent to third-party servers) and fetches available quests from the Discord API.
2. **Enrollment:** Lets you enroll in supported quests directly from the UI.
3. **Completion:**
   - **Play Quests:** Spawns an isolated dummy process matching the target game's detectable binary name/path so the local Discord client registers Rich Presence and streams heartbeat progress.
   - **Watch / Stream Quests:** Dispatches quest progress heartbeats via the Discord API or CDP session.

---

### Installation

Prebuilt packages for **`x86_64`** and **`aarch64`** will be available on the [Releases](https://github.com/Qyzom/Discord-Quest-GTK/releases) page:

- **AppImage (Portable):**
  ```bash
  chmod +x Discord-Quest-GTK-x86_64.AppImage
  ./Discord-Quest-GTK-x86_64.AppImage
  ```
- **Debian / Ubuntu:**
  ```bash
  sudo apt install ./discord-quest-gtk_amd64.deb
  ```
- **Fedora / RHEL:**
  ```bash
  sudo dnf install ./discord-quest-gtk.x86_64.rpm
  ```
- **Arch Linux / CachyOS:**
  Use `packaging/arch/PKGBUILD` (`makepkg -si`).

---

### Headless scan

The discovery engine runs without a display server, which is useful for
scripting and for checking what the GUI will see:

```bash
cargo run -- --scan           # find accounts, print ids and sources, no tokens
cargo run -- --scan --verify  # also call GET /users/@me for each account
```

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

### Disclaimer

Automating Discord Quests may violate Discord's Terms of Service. This tool executes all requests locally using your own client session. Use at your own risk.

---

### License

Licensed under **MIT** — see [LICENSE](LICENSE).
