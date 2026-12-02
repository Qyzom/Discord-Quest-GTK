# AGENTS.md — Discord-Quest-GTK Architecture & Maintenance Guide

Technical architecture memo and maintenance guide for **Discord-Quest-GTK**, a native Linux GTK4/Libadwaita Discord Quest manager and process spoofer built in pure Rust.

---

## Version Changelog

- **v0.1.0 (account discovery, implemented)**:
  - **Native GTK4 / Libadwaita shell:** `AdwApplicationWindow`, `AdwViewStack` with `Аккаунты` / `Журнал` / `Настройки`, `AdwPreferencesGroup` cards, `AdwAvatar`, status bar with a spinner, `AdwAboutDialog`.
  - **Multi-client token discovery:** native XDG, Flatpak (`~/.var/app/*/config/*`), Snap (`~/snap/*/current/.config/*`), known clients plus a `*cord` heuristic. LevelDB tables are parsed in UTF-8 and UTF-16LE, the account id is decoded from the token, duplicate sessions are merged into one account with several sources.
  - **Identity check:** one `GET /users/@me` per account on a worker thread; `401` marks the token dead, `429`/network failures are reported without retry storms.
  - **Headless mode:** `--scan [--verify]` prints the same report without a display server.
  - **Not implemented yet:** quest fetching/enrolment, progress heartbeats, `/proc` spoofing, CDP. The README/AGENTS sections below describe the intended design for those, not shipped code.
- **v0.2.0 (planned)**:
  - **Discord Quests API Client:** `reqwest` client for fetching active quests, enrolling, and tracking completion progress.
  - **Native `/proc` Process Spoofing:** isolated dummy ELF execution with `argv[0]` / `PR_SET_NAME` spoofing and cleanup on completion or `SIGTERM` — only after the Linux executable-entry experiment described in section 2.
  - **CDP Fallback Mode:** `tokio-tungstenite` client for `--remote-debugging-port` store injection.

---

## 1. Repository Layout

```text
Discord-Quest-GTK/
├── Cargo.toml                      # Dependencies, release profile
├── Cargo.lock                      # Committed: this is an application, not a library
├── assets/
│   └── icons/discord-quest-gtk.svg # Scalable Adwaita application icon
├── src/
│   ├── lib.rs
│   ├── main.rs                     # AdwApplication entrypoint, --scan dispatch
│   ├── core/
│   │   ├── mod.rs
│   │   ├── api.rs                  # GET /users/@me identity check (blocking, worker thread)
│   │   ├── cli.rs                  # --scan [--verify] headless report
│   │   ├── config.rs               # XDG paths + settings.json (never contains a token)
│   │   ├── log.rs                  # Level/LogEntry + token redaction
│   │   └── token.rs                # LevelDB token discovery, client table, grouping
│   └── ui/
│       ├── mod.rs                  # Adw shell, State, worker bridge, snapshot hook
│       ├── accounts.rs             # Account + client rows (Pango-escaped)
│       ├── log.rs                  # Log panel
│       └── settings.rs             # Preferences + About dialog
└── tests/
    └── core_tests.rs               # Token parsing, extraction, scan walk, redaction
```

Planned but absent: `core/spoof.rs`, `core/cdp.rs`, `ui/quests.rs`, `ui/spoofer.rs`,
`packaging/*`, `.github/workflows/release.yml`. Do not document them as shipped.

---

## 2. Core Mechanics

### Token Discovery (`src/core/token.rs`, implemented)
1. Profile roots are discovered, not hardcoded per install path:
   - native: every child of `$XDG_CONFIG_HOME` (or `~/.config`) whose name maps to a client;
   - Flatpak: every `~/.var/app/<app-id>/config/<profile>`;
   - Snap: every `~/snap/<snap>/current/.config/<profile>`.
2. `ClientKind::from_dir_name` knows Discord Stable/PTB/Canary/Development, Vesktop/Vencord, Equibop, Equicord, ArmCord, Legcord, WebCord, Dorion, GoofCord, Discord ScreenAudio, and falls back to a `*cord` / `discord*` heuristic so a new fork is found by name. `discord-quest-gtk` and non-Discord Chromium profiles are explicitly rejected.
3. Inside a profile, `find_storages` walks at most five levels for `Local Storage/leveldb`, skipping Chromium caches (`Cache`, `GPUCache`, `Code Cache`, `IndexedDB`, `Session Storage`, …).
4. Every `.ldb` / `.log` / `.sst` table is read (64 MiB cap) and searched twice: as UTF-8 and as a UTF-16LE ASCII view. UTF-16 needs suffix recovery because Chromium writes the `token` key directly in front of the value.
5. A candidate is a token only if it is an `mfa.` token or a three-part token whose first segment base64url-decodes to a snowflake (`17–20` digits, `>= 1e16`). This is what keeps base64 noise out.
6. Accounts are grouped by decoded user id; the same account in two clients becomes one `Account` with several `Source`s, and the newest file wins the token.
7. `v10`/`v11` values (Secret Service encrypted) are **detected and reported**, not decrypted: the UI says the value is encrypted. Do not claim keyring support until it exists.
8. **Security Rule:** Tokens stay in memory (`Zeroizing<String>`, redacted `Debug`). `core::log::redact` scrubs token-shaped substrings from every log line and error message. No token fragments are shown in the UI — only its length.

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

1. **Native GTK4 + Libadwaita Only:** No custom CSS hacks, no emoji characters in UI strings, only standard Adwaita symbolic icons (`*-symbolic`). Verify an icon exists in the current Adwaita theme before using it: a missing name renders as the white "broken image" box (`emblem-ok-symbolic` is already gone from modern Adwaita; use `object-select-symbolic`).
2. **Pango markup is on for Adwaita rows:** `AdwActionRow` / `AdwExpanderRow` / `AdwSwitchRow` titles and subtitles are parsed as markup. Every dynamic string (username, path, token length, error text) must go through `ui::escape` before it reaches a row, or a `<` in a path breaks the row with a `Gtk-WARNING`.
3. **Non-Blocking UI:** All HTTP requests, LevelDB scans, Secret Service queries, and process supervision run on worker threads, communicating with the GTK main loop through `std::sync::mpsc` drained by `glib::timeout_add_local` (80 ms). No `await` and no blocking IO on the main loop. The only worker today is `discovery-worker`; it receives owned `Command`s and sends owned `Event`s, so no GTK type ever crosses a thread.
4. **No Secret Leakage:** Redact authorization headers and tokens in all error messages and UI diagnostic logs. Never print a token prefix or suffix "for debugging" — a fragment is a credential leak too.
5. **State ownership:** widgets, tokens and `Rc<State>` live on the main thread; workers only get cloned `SecretToken`s and plain data. If a new feature needs the reverse, it is the wrong design.
6. **Verification Gate:** Before any commit or release, run:
   ```bash
   cargo clippy --all-targets -- -D warnings
   cargo test
   ```
