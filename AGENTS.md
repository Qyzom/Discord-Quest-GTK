# AGENTS.md — Discord-Quest-GTK Architecture & Maintenance Guide

Technical architecture memo and maintenance guide for **Discord-Quest-GTK**, a native Linux GTK4/Libadwaita Discord Quest manager and process spoofer built in pure Rust.

---

## Version Changelog

- **v0.1.0 (Planned)**:
  - **Native GTK4 / Libadwaita Interface:** Clean GNOME-native `AdwApplicationWindow` with navigation views (`Quests`, `Spoofer`, `Accounts`, `Settings`).
  - **Linux Discord Token Discovery:** Automatic detection across Native Discord, Flatpak (`com.discordapp.Discord`), Snap, Vesktop, and ArmCord via Secret Service (`org.freedesktop.secrets`) and LevelDB local storage.
  - **Discord Quests API Client:** Async `reqwest` client for fetching active quests, enrolling, and tracking completion progress.
  - **Native `/proc` Process Spoofing:** Isolated dummy ELF execution with `argv[0]` / `PR_SET_NAME` spoofing and automatic cleanup on completion or `SIGTERM`.
  - **CDP Fallback Mode:** WebSocket client (`tokio-tungstenite`) for `--remote-debugging-port` quest heartbeat injection when process spoofing is not applicable.

---

## 1. Repository Layout

```text
Discord-Quest-GTK/
├── .github/workflows/release.yml   # CI + x86_64 / aarch64 AppImage, DEB, RPM builds
├── Cargo.toml                      # Dependencies, release profile, packaging metadata
├── assets/
│   └── icons/discord-quest-gtk.svg # Scalable Adwaita application icon
├── packaging/
│   ├── arch/PKGBUILD               # Arch Linux / CachyOS package definition
│   ├── deb/build_deb.sh            # Debian package builder (amd64 / arm64)
│   └── linux/
│       ├── build_appimage.sh       # AppDir builder (x86_64 / aarch64)
│       └── discord-quest-gtk.desktop
├── src/
│   ├── lib.rs
│   ├── main.rs                     # AdwApplication entrypoint
│   ├── core/
│   │   ├── mod.rs
│   │   ├── config.rs               # XDG config & preferences
│   │   ├── token.rs                # Keyring (Secret Service) & LevelDB token discovery
│   │   ├── api.rs                  # Discord REST API (quests, enroll, heartbeat)
│   │   ├── spoof.rs                # Linux /proc dummy process launcher & lifecycle guard
│   │   └── cdp.rs                  # Optional Chrome DevTools Protocol WebSocket client
│   └── ui/
│       ├── mod.rs                  # Shared AppState + background worker bridge
│       ├── window.rs               # Main AdwApplicationWindow & navigation
│       ├── quests.rs               # Quest catalog, progress bars, enroll/start actions
│       ├── spoofer.rs              # Active spoofed process monitor & manual override
│       └── settings.rs             # Token source, CDP port, diagnostics log
└── tests/
    └── core_tests.rs               # Unit tests for token parsing, spoof paths, API models
```

---

## 2. Core Mechanics

### Token Discovery (`src/core/token.rs`)
1. Candidate Discord config directories checked in order:
   - `$XDG_CONFIG_HOME/discord` and `~/.config/discord`
   - `~/.config/discordcanary` and `~/.config/discordptb`
   - `~/.var/app/com.discordapp.Discord/config/discord` (Flatpak)
   - `~/snap/discord/current/.config/discord` (Snap)
   - `~/.config/vesktop/sessionData` and `~/.config/ArmCord`
2. Decrypts/extracts tokens via `org.freedesktop.secrets` (GNOME Keyring / KWallet) when encrypted with `v10`/`v11` AES-GCM, or reads plaintext tokens from `Local Storage/leveldb/*.ldb`.
3. **Security Rule:** Tokens must stay strictly in memory (`Zeroize` on drop where practical). Never write tokens to disk, config files, or diagnostic logs.

### Linux Process Spoofing (`src/core/spoof.rs`)
Discord's Linux client scans `/proc/<pid>/exe`, `/proc/<pid>/cmdline`, and `/proc/<pid>/comm` to match running binaries against its detectable games database.
1. Creates a temporary isolated directory under `$XDG_RUNTIME_DIR/discord-quest-gtk/<quest_id>/` (or `/tmp` fallback) matching the expected relative path structure if required.
2. Places or symlinks a minimal static/tiny sleep-loop binary under the target executable name.
3. Spawns the child process with `PR_SET_PDEATHSIG(SIGTERM)` (via `nix` / `libc`) so no orphan processes remain if the app crashes or exits.
4. Tracks elapsed duration and terminates + cleans up the temporary directory upon quest completion or user cancellation.

### CDP Fallback (`src/core/cdp.rs`)
- Connects to `http://127.0.0.1:<port>/json` when Discord is launched with `--remote-debugging-port=<port>`.
- Attaches via `tokio-tungstenite` to the Discord renderer target for `Runtime.evaluate` / video quest heartbeat emulation.

---

## 3. UI & Build Rules

1. **Native GTK4 + Libadwaita Only:** No custom CSS hacks, no emoji characters in UI strings, only standard Adwaita symbolic icons (`*-symbolic`).
2. **Non-Blocking UI:** All HTTP requests, LevelDB scans, Secret Service queries, and process supervision run on a background `tokio` runtime or worker threads, communicating with the GTK main loop via channels + `glib::timeout_add_local` / `glib::MainContext`.
3. **No Secret Leakage:** Redact authorization headers and tokens in all error messages and UI diagnostic logs.
4. **Verification Gate:** Before any commit or release, run:
   ```bash
   cargo clippy --all-targets -- -D warnings
   cargo test
   ```
