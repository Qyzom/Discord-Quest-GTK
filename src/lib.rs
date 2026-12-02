//! Discord-Quest-GTK: a native GTK4 / Libadwaita front end for Discord Quests.
//!
//! Everything security sensitive lives in [`core`]: token discovery never writes
//! a token to disk and never puts one in a log line. [`ui`] is the GTK layer and
//! only ever receives redacted representations.

pub mod core;
pub mod ui;
