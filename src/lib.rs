//! Discord-Quest-GTK: a native GTK4 / Libadwaita front end for Discord Quests.
//!
//! Everything security sensitive lives in [`core`]: token discovery never puts
//! a token in a log line, and on-disk storage is strictly opt-in via the
//! AES-256-GCM encrypted vault ([`core::vault`]). [`ui`] is the GTK layer and
//! only ever receives redacted representations.

pub mod core;
pub mod ui;
