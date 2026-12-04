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
