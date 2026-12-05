# Changelog

All notable changes to **Discord-Quest-GTK** will be documented in this file.

## [0.1.0] - 2026-12-05

### Highlights
- Native Linux GTK4 + Libadwaita GUI (`QQuests`) and headless CLI runner for Discord Quests.
- Automatic local token discovery across Discord clients and forks (Stable, PTB, Canary, Vesktop, Vencord, Equibop, Flatpak/Snap).
- Opt-in AES-256-GCM encrypted token vault (`tokens.enc`) with zeroized plaintext buffers and derived keys.
- Supported quest strategies: `WATCH_VIDEO`, `WATCH_VIDEO_ON_MOBILE`, `PLAY_ON_DESKTOP`, `STREAM_ON_DESKTOP`, and `ACHIEVEMENT_IN_ACTIVITY` with realistic jittered heartbeat pacing and antifraud guards.
- 7-language UI localization (`en`, `ru`, `uk`, `de`, `es`, `fr`, `zh`), `ksni` system tray integration with dynamic language updates, `--minimized` autostart, and async GitHub Releases update check.

### Packaging & Release
- Added automated Linux release packaging for `.AppImage`, `.deb`, `.rpm`, and `.tar.gz` with `SHA256SUMS.txt`.
