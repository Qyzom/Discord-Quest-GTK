# AGENTS.md — Discord-Quest-GTK Architecture & Maintenance Guide

Technical architecture memo and maintenance guide for **Discord-Quest-GTK**, a native Linux GTK4/Libadwaita Discord Quest manager and process spoofer built in pure Rust.

---

## Version Changelog

- **v0.1.1 (QQuests UI polish, i18n, tray & multi-account fixes, released)**:
  - **Rebranded shell (`QQuests`):** Icon-free text tabs, single header `Refresh` button, inline `About` rows in Settings, bounded internal Log scroll with `100`/`250`/`500` line limit, and real Discord CDN avatars in `Accounts` (no placeholder initials).
  - **7-language live i18n (`core/i18n.rs`):** English default + Russian, Ukrainian, German, Spanish, French, Simplified Chinese with instant switching.
  - **System tray & autostart (`ui/tray.rs`, `core/config.rs`):** StatusNotifierItem via `ksni`, minimize-to-tray on close, `--minimized` / start minimized, and XDG autostart `.desktop` sync.
  - **Token & antifraud hardening:** Odd+even UTF-16LE LevelDB scanning, `fallback_tokens` retry on `401`, immediate stop on `questAccessSuspendedUntil` / `questEnrollmentBlockedUntil`, and aligned single-account Quests view with running spinner.
- **v0.1.0 (discovery + autonomous quests, implemented)**:
  - **Native GTK4 / Libadwaita shell:** `AdwApplicationWindow`, `AdwViewStack` with `Аккаунты` / `Журнал` / `Настройки`, `AdwPreferencesGroup` cards, `AdwAvatar`, status bar with a spinner, `AdwAboutDialog`.
  - **Multi-client token discovery:** native XDG, Flatpak (`~/.var/app/*/config/*`), Snap (`~/snap/*/current/.config/*`), known clients plus a `*cord` heuristic. LevelDB tables are parsed in UTF-8 and UTF-16LE, the account id is decoded from the token, duplicate sessions are merged into one account with several sources.
  - **Identity check:** one `GET /users/@me` per account on a worker thread; `401` marks the token dead, `429`/network failures are reported without retry storms.
  - **Quest feed:** `GET /quests/@me` is parsed into typed models (`core/quest.rs`), including `task_config_v2`, `user_status.progress`, rewards and the sealed traffic metadata. Every task type Discord sends is recognised.
  - **Autonomous engine:** `core/engine.rs` enrols with `POST /quests/{id}/enroll`, completes video quests with `/video-progress` on the native 7–9.5 s cadence, and desktop/activity quests with `/heartbeat` every 30 s using a `call:<dm>:<user_id>` stream key plus the quest's `application_id`. Rewards are claimed with `/claim-reward`.
  - **Unsupported by design:** console tasks (`PLAY_ON_XBOX`, `PLAY_ON_PLAYSTATION`) and `STREAM_ON_DESKTOP` are shown and skipped with a reason. No `/proc` spoofing, no CDP, no OAuth bypass.
  - **Headless mode:** `--scan [--verify]`, `--quests`, `--run-quests [--only <id>]` print the same information without a display server.
- **v0.2.0 (planned)**:
  - **CDP store injection:** attach to a client launched with `--remote-debugging-port` and patch the in-memory running-game store, for quests where the REST heartbeat is rejected.
  - **Secret Service decryption:** read `v10`/`v11` LevelDB values through `org.freedesktop.secrets` instead of reporting them as encrypted.
  - **Linux executable spike follow-up:** if Discord ever ships `os: "linux"` entries for quest applications, revisit a native `/proc` spoofer.

---

## 1. Repository Layout

```text
Discord-Quest-GTK/
├── Cargo.toml                      # Dependencies, release profile
├── Cargo.lock                      # Committed: this is an application, not a library
├── assets/
│   ├── icons/discord-quest-gtk.svg # Scalable Adwaita application icon
│   └── screenshots/quests.png      # README screenshot (rendered with DQGTK_SNAPSHOT)
├── src/
│   ├── lib.rs
│   ├── main.rs                     # AdwApplication entrypoint, --scan dispatch
│   ├── core/
│   │   ├── mod.rs
│   │   ├── api.rs                  # Discord REST client (identity, quests, heartbeat, claim)
│   │   ├── cli.rs                  # --scan / --quests / --run-quests / --help headless mode
│   │   ├── config.rs               # XDG paths, settings.json, autostart .desktop sync
│   │   ├── engine.rs               # autonomous quest loop, fetch_quests_snapshot, claim_quest
│   │   ├── i18n.rs                 # Native 7-language i18n (EN default, RU/UK/DE/ES/FR/ZH)
│   │   ├── log.rs                  # Level/LogEntry + token redaction
│   │   ├── quest.rs                # Quest/task models, strategy selection, RFC 3339
│   │   └── token.rs                # LevelDB token discovery, client table, grouping
│   └── ui/
│       ├── mod.rs                  # Adw shell, ToastOverlay, State, worker bridge, snapshot hook
│       ├── accounts.rs             # Account + client rows (Pango-escaped)
│       ├── design.rs               # GNOME HIG design system (6pt spacing, tones, AdwStyleManager)
│       ├── log.rs                  # Log panel with clear button
│       ├── quests.rs               # Quest cards, filtering, incremental progress updates
│       ├── settings.rs             # Preferences, i18n/theme, tray/autostart & About dialog
│       ├── shell.rs                # HeaderBar, ViewSwitcher, non-shifting bottom status_bar
│       └── tray.rs                 # System tray (StatusNotifierItem via ksni)
└── tests/
    └── core_tests.rs               # Token parsing, extraction, scan walk, redaction
```

Planned but absent: `core/spoof.rs`, `core/cdp.rs`, `ui/spoofer.rs`, `packaging/*`,
`.github/workflows/release.yml`. Do not document them as shipped.

---

## 2. Core Mechanics

### Token Discovery (`src/core/token.rs`, implemented)
1. Profile roots are discovered, not hardcoded per install path:
   - native: every child of `$XDG_CONFIG_HOME` (or `~/.config`) whose name maps to a client;
   - Flatpak: every `~/.var/app/<app-id>/config/<profile>`;
   - Snap: every `~/snap/<snap>/current/.config/<profile>`.
2. `ClientKind::from_dir_name` knows Discord Stable/PTB/Canary/Development, Vesktop/Vencord, Equibop, Equicord, ArmCord, Legcord, WebCord, Dorion, GoofCord, Discord ScreenAudio, and falls back to a `*cord` / `discord*` heuristic so a new fork is found by name. `discord-quest-gtk` and non-Discord Chromium profiles are explicitly rejected.
3. Inside a profile, `find_storages` walks at most five levels for `Local Storage/leveldb`, skipping Chromium caches (`Cache`, `GPUCache`, `Code Cache`, `IndexedDB`, `Session Storage`, …).
4. Every `.ldb` / `.log` / `.sst` table is read (64 MiB cap) and searched as UTF-8 and as UTF-16LE (both even and odd byte alignments, since LevelDB records are not 2-byte aligned). UTF-16 needs suffix recovery because Chromium writes the `token` key directly in front of the value.
5. A candidate is a token only if it is an `mfa.` token or a three-part token whose first segment base64url-decodes to a snowflake (`17–20` digits, `>= 1e16`). This is what keeps base64 noise out.
6. Accounts are grouped by decoded user id; the same account in two clients becomes one `Account` with several `Source`s, and the newest file wins the primary token while older unique tokens for that `user_id` are retained in `fallback_tokens` and tried if the primary returns `401`.
7. `v10`/`v11` values (Secret Service encrypted) are **detected and reported**, not decrypted: the UI says the value is encrypted. Do not claim keyring support until it exists.
8. **Security Rule:** Tokens stay in memory (`Zeroizing<String>`, redacted `Debug`). `core::log::redact` scrubs token-shaped substrings from every log line and error message. No token fragments are shown in the UI — only its length.

### Quest Engine (`src/core/quest.rs`, `src/core/engine.rs`, implemented)
1. `GET /quests/@me` is deserialised into `QuestFeed` / `Quest` / `QuestConfig` / `TaskConfig` / `UserStatus`. `task_config_v2.tasks` is a map keyed by task name; the `type` field is the authoritative kind.
2. `Quest::best_task` picks a strategy in this order: `WATCH_VIDEO` / `WATCH_VIDEO_ON_MOBILE` → `Strategy::Video`; `PLAY_ACTIVITY` / `ACHIEVEMENT_IN_ACTIVITY` → `Strategy::Activity`; `PLAY_ON_DESKTOP` → `Strategy::Desktop`; everything else → `Strategy::Unsupported(reason)`. A quest is driven through its first supported task; Discord credits any one task that reaches the target.
3. Enrolment is `POST /quests/{id}/enroll` with `{location: 11, is_targeted: false, metadata_sealed: null, traffic_metadata_sealed: <quest field>}`.
4. Video: `POST /quests/{id}/video-progress` every 7–9.5 s, timestamp advanced by real elapsed time plus jitter, matching the native player. The response carries `progress` and `completed_at`; the engine stops on completion, not merely on reaching the target. **Not exercised live yet:** no `WATCH_VIDEO` quest has appeared in the test account's feed, so only desktop/`PLAY_ON_DESKTOP` heartbeats are proven end to end. Re-verify the body the moment a video quest shows up.
5. Desktop/activity: `POST /quests/{id}/heartbeat` every 26–38 s (`Pacing::REALISTIC`) or a fixed 30 s (`Pacing::FAST`, the `--fast` flag) with `{stream_key: "call:<dm_channel>:<user_id>", application_id: "<quest app>", terminal: false}`. Discord credits wall-clock time between beats. On completion one `terminal: true` beat ends the session. The DM channel comes from `GET /users/@me/channels`; a guild voice channel (`guild:<guild>:<channel>:<user>`) is the fallback.
6. Rewards: `POST /quests/{id}/claim-reward` with `{platform: 0, location: 11, is_targeted: false, metadata_sealed: null, traffic_metadata_sealed: <quest field>}`. A `400` carrying `captcha_key` becomes `ApiError::Captcha`; the quest stays complete and the UI tells the user to collect it in the client. Never retry a captcha challenge in a loop.
7. One quest at a time per account, sequential by design. Every account gets its own `quest-engine` thread; the UI thread only receives owned `EngineEvent`s — a full `Snapshot` when the list changes, a boxed `Progress` on each tick, `Log` lines and a final `Finished`.
8. `429` is honoured with the server's `retry_after`, network errors abort after five consecutive failures, and a stop request is checked every 250 ms.
9. Pacing is a first-class parameter ([`Pacing`]): `REALISTIC` adds a 20–120 s wait before the first quest, 45–240 s between quests, a 5–30 s warm-up before the first heartbeat, 26–38 s heartbeats, a shuffled pass order and a 20–120 s pre-claim pause; `FAST` is the fixed cadence used by tests. It exists to remove the machine pattern (start on the same second, beat exactly every 30.000 s, claim instantly), not because it makes detection impossible — say so in the UI and docs.

### Not implemented: `/proc` spoofer and CDP (`src/core/spoof.rs`, `src/core/cdp.rs`)
- **Spike result:** every current quest application in `GET /applications/public` has `executables[]` entries for `win32` (and sometimes `darwin`) but **none for `linux`**. Discord's Linux client matches `/proc` against that database, so a fake process cannot register these games. Do not add a `/proc` spoofer until a quest application actually ships a `linux` executable entry.
- A REST heartbeat with only `application_id` does not advance `PLAY_ON_DESKTOP`; the `call:` stream key does. That is why the engine uses the stream-key form.
- **CDP** (attach to `--remote-debugging-port`, patch the in-memory running-game store) is the planned fallback for quests the REST heartbeat rejects. It is not shipped.

---

## 3. UI & Build Rules

1. **Native GTK4 + Libadwaita Only:** No custom CSS hacks, no emoji characters in UI strings, only standard Adwaita symbolic icons (`*-symbolic`). Design spacing constants in `src/ui/design.rs`: `SPACE_XS = 6`, `SPACE_SM = 12`, `SPACE_MD = 18`, `SPACE_LG = 24`, `CLAMP_WIDTH = 760`. Header (`AdwHeaderBar`) and footer (`status_bar` in `ToolbarView`) both use `SPACE_XS` (6pt) outer horizontal margin so left-aligned labels align vertically. Verify an icon exists in the current Adwaita theme before using it: a missing name renders as the white "broken image" box (`emblem-ok-symbolic` is already gone from modern Adwaita; use `object-select-symbolic`).
2. **Pango markup is on for Adwaita rows:** `AdwActionRow` / `AdwExpanderRow` / `AdwSwitchRow` titles and subtitles are parsed as markup. Every dynamic string (username, path, token length, error text) must go through `ui::escape` before it reaches a row, or a `<` in a path breaks the row with a `Gtk-WARNING`.
3. **Non-Blocking UI:** All HTTP requests, LevelDB scans and quest heartbeats run off the GTK main loop. `discovery-worker` handles `Scan` / `Verify` and spawns one `quest-engine` thread per account; both send owned `Event`s through `std::sync::mpsc`, drained by `glib::timeout_add_local` (80 ms). No `await` and no blocking IO on the main loop, and no GTK type ever crosses a thread.
4. **No Secret Leakage:** Redact authorization headers and tokens in all error messages and UI diagnostic logs. Never print a token prefix or suffix "for debugging" — a fragment is a credential leak too.
5. **State ownership:** widgets, tokens and `Rc<State>` live on the main thread; workers only get cloned `SecretToken`s and plain data. If a new feature needs the reverse, it is the wrong design.
6. **Verification Gate:** Before any commit or release, run:
   ```bash
   cargo clippy --all-targets -- -D warnings
   cargo test
   ```
7. **README & Release Conventions (following `TheLongDrive-ModLoader-Linux`):**
   - Centered header with SVG logo, concise tagline, and version/license/platform shields.
   - Prominent `[!CAUTION]` disclaimer explaining Discord ToS enforcement and limitations honestly.
   - Hero main-window screenshot right below **Overview**, followed by a 3-column tab gallery (`quests.png`, `accounts.png`, `settings.png`) generated with `XDG_CONFIG_HOME=/tmp/dqgtk-shot-cfg` (English default).
   - Every release (`vX.Y.Z`) bumps `Cargo.toml`, updates the `Version` badge in `README.md` and the changelog in `AGENTS.md`, creates an annotated git tag, and publishes a release binary + changelog on GitHub.
