# Changelog

All notable changes to **Discord-Quest-GTK** will be documented in this file.

## [1.1.1] - 2026-12-14

### Highlights
- No new features.

### Bug Fixes
- Use the original AppImage path when creating the autostart entry instead of its temporary mount path.

### Documentation & Cleanup
- Updated version metadata for the release.

**Full Changelog**: https://github.com/Qyzom/Discord-Quest-GTK/compare/v1.1.0...v1.1.1

## [1.1.0] - 2026-12-13

### Highlights
- Added a remove button for unverified accounts, including removal from the optional encrypted vault.

### Bug Fixes
- Reserved enough space for the bottom spinner to render across GTK themes.
- Limited the bottom activity indicator to profile scans, account verification, and quest refreshes.
- Prevented overlapping refresh requests from leaving the indicator or refresh controls out of sync.

### Documentation & Cleanup
- Centralized refresh dispatch and batched account-list rendering after verification.
- Documented account removal and rescanning.

**Full Changelog**: https://github.com/Qyzom/Discord-Quest-GTK/compare/v1.0.1...v1.1.0

## [1.0.1] - 2026-12-12

### Fixed
- Include the version in AppImage desktop metadata so application managers can display it.

## [1.0.0] - 2026-12-10

### Highlights
- Added daily quest limits (`max_quests_per_day`) with deterministic per-day random jitter (`daily_limit_jitter`) persisted in `daily_stats.json`.
- Added local active-hours window (`active_hours_enabled`, `active_start_hour`–`active_end_hour`, `active_window_jitter_min`) so autonomous runs only execute during realistic waking hours.
- Added session breaks after N completed quests (`session_break_after`), occasional video micro-pauses, and ±25% jitter on background auto-polling.

### Bug Fixes
- Redacted `StoredToken` `Debug` output and switched `vault::save_tokens` to atomic `0600` temp-file writes.
- Extended `token_regex` in `token.rs` and `log.rs` to match 23-char 17-digit snowflake tokens, and avoided duplicating raw tokens in `scan()`.
- Guarded `retry-after` parsing against `NaN`/negative values, separated HTTP `403` from `401 Unauthorized`, stopped caching transient `stream_key` errors, and scaled `run_video` grace deadlines for slow realistic pacing.
- Fixed `accounts::render` `Rc` reference-cycle leak via `WeakRef`, synced stale `selected_account` state, avoided `"vault"` key collisions, and added `min <= max` validation in Settings.
- Quoted binary paths with spaces in XDG autostart `.desktop` entries and restricted `fetch_avatar` to `https://cdn.discordapp.com/`.

### Documentation & Cleanup
- Added project maintenance status note to `README.md` and synced version `1.0.0`.

**Full Changelog**: https://github.com/Qyzom/Discord-Quest-GTK/compare/v0.1.0...v1.0.0

## [0.1.0] - 2026-12-05

### Highlights
- Native Linux GTK4 + Libadwaita GUI (`QQuests`) for Discord Quests.
- Automatic local token discovery across Discord clients and forks (Stable, PTB, Canary, Vesktop, Vencord, Equibop, Flatpak/Snap).
- Opt-in AES-256-GCM encrypted token vault (`tokens.enc`) with zeroized plaintext buffers and derived keys.
- Supported quest strategies: `WATCH_VIDEO`, `WATCH_VIDEO_ON_MOBILE`, `PLAY_ON_DESKTOP`, `STREAM_ON_DESKTOP`, and `ACHIEVEMENT_IN_ACTIVITY` with realistic jittered heartbeat pacing and antifraud guards.
- 7-language UI localization (`en`, `ru`, `uk`, `de`, `es`, `fr`, `zh`), `ksni` system tray integration with dynamic language updates, `--minimized` autostart, and async GitHub Releases update check.

### Packaging & Release
- Added automated Linux release packaging for `.AppImage`, `.deb`, and `.rpm` (`x86_64` and `aarch64`).
