# Changelog

All notable changes to **Discord-Quest-GTK** will be documented in this file.

## [0.1.2] - 2026-12-04

### Bug Fixes
- Pass empty args to `adw::Application::run_with_args` so `--minimized` autostart no longer fails in `GApplication`.
- Deduplicate `user_id: None` (`mfa.`) tokens by token value when merging from the encrypted vault.
- Persist `log_limit` dropdown selection to `settings.json`.
- Replace the stubbed "Check for updates" action with an async GitHub Releases API check.
- Store `ksni::Handle` in UI state to update tray menu language dynamically and unify tray/autostart title to `QQuests`.
- Zeroize plaintext buffers and derived keys in `src/core/vault.rs`.

### Documentation & Cleanup
- Fix `README.md` and `AGENTS.md` inaccuracies regarding `STREAM_ON_DESKTOP` / `ACHIEVEMENT_IN_ACTIVITY` support, encrypted `tokens.enc` vault behavior, 7-language `i18n`, and architecture trees.
- Standardize `README.md`, `AGENTS.md`, and release formatting (`Discord-Quest-GTK v0.1.2`).

## [0.1.1] - 2026-12-04

### Added
- Redesigned GTK4/Libadwaita UI (`QQuests` branding, real avatars, quest type & only-orbs filters, cooldown badges, and `ui/shell.rs` refactor).
- Opt-in AES-256-GCM encrypted token vault (`tokens.enc`) when **Remember accounts** is enabled.
- 7-language UI localization (`en`, `ru`, `uk`, `de`, `es`, `fr`, `zh`), `ksni` system tray integration, `--minimized` autostart, and auto-poll.
- Odd-aligned UTF-16LE + fallback token scanner and antifraud warmup/timing guards.

### Fixed
- Aligned quest row columns, footer status bar, and account switcher refresh on snapshot.

## [0.1.0] - 2026-12-03

### Added
- Initial native Linux GTK4 + Libadwaita application and headless CLI runner for Discord Quests.
- Local token discovery across Discord clients and forks (Stable, PTB, Canary, Vesktop, Vencord, Flatpak/Snap).
- Autonomous quest engine with realistic heartbeat pacing and live progress in the GTK shell.

### Fixed
- Handle reward pass for expired quests, detect captcha before 401 responses, and report accurate quest counters.
