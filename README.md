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

### Key Features

- **Native GTK4 + Libadwaita UI:** Fast, responsive GNOME-native interface with dark/light theme support, zero WebView/Electron overhead, and minimal memory footprint.
- **Automatic Token Discovery:** Locates Discord session tokens across Native (`.deb` / `.tar.gz`), Flatpak (`com.discordapp.Discord`), Snap, and custom clients (Vesktop / ArmCord) via Secret Service (`libsecret` / KWallet) or LevelDB storage.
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
