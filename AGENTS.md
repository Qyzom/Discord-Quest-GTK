# Developer Architecture & AI Agent Guidelines: Discord-Quest-GTK

This document defines the architecture, security invariants, and documentation/release standards for **Discord-Quest-GTK** (`QQuests`).

---

## 1. Architecture Overview

- `src/core/` — Pure Rust business logic (`api.rs`, `cli.rs`, `config.rs`, `engine.rs`, `i18n.rs`, `log.rs`, `quest.rs`, `token.rs`, `vault.rs`).
- `src/ui/` — GTK4 + Libadwaita UI (`mod.rs`, `accounts.rs`, `quests.rs`, `log.rs`, `settings.rs`, `shell.rs`, `design.rs`, `tray.rs`).
- `tests/` — Integration tests (`core_tests.rs`, `quest_tests.rs`).

### Key Invariants
- Never log raw Discord tokens (`SecretToken` redaction).
- On-disk token persistence (`tokens.enc`) is strictly opt-in (`Settings::remember_accounts`), encrypted with AES-256-GCM (`0600`), and plaintext buffers are zeroized after use.
- Supported quest strategies: `WATCH_VIDEO`, `WATCH_VIDEO_ON_MOBILE`, `PLAY_ON_DESKTOP`, `STREAM_ON_DESKTOP`, `ACHIEVEMENT_IN_ACTIVITY`.
- 7 UI languages supported (`en`, `ru`, `uk`, `de`, `es`, `fr`, `zh`).

---

## 2. Documentation & Release Standards

### `README.md` Structure
All updates to `README.md` must preserve the unified section order:
1. Title, badges (`Version`, `License`, `Rust`, `UI`), and one-line summary
2. `## Overview`
3. `## Features`
4. `## Installation` (Prebuilt Releases + Building from Source)
5. `## Usage`
6. `## Project Structure`
7. `## License`

Every documented feature, quest strategy, and file path must match the actual codebase.

### Version Sync Checklist
When bumping version `X.Y.Z`, update all of the following atomically:
- `Cargo.toml` (`version = "X.Y.Z"`) and `Cargo.lock`
- `README.md` (Version badge)
- `CHANGELOG.md`

### Release Format & Workflow
- **Tag:** `vX.Y.Z`
- **Release Title:** `Discord-Quest-GTK vX.Y.Z`
- **Release Notes Structure:**
  - `### Highlights`
  - `### Bug Fixes`
  - `### Documentation & Cleanup`
  - `**Full Changelog**: https://github.com/Qyzom/Discord-Quest-GTK/compare/v<prev>...vX.Y.Z`
- **Verification before release:** `cargo clippy --all-targets -- -D warnings && cargo test`.
