//! GTK4 / Libadwaita design system tokens and layout builders.
//!
//! Follows GNOME Human Interface Guidelines (6pt spacing grid, native Adwaita
//! semantic classes, `AdwClamp` content width, and `AdwStyleManager` theming).

use adw::prelude::*;

use crate::core::config::ColorScheme;

/// GNOME HIG 6pt spacing grid.
pub const SPACE_XS: i32 = 6;
pub const SPACE_SM: i32 = 12;
pub const SPACE_MD: i32 = 18;
pub const SPACE_LG: i32 = 24;

/// Standard `AdwClamp` maximum width for preference/list pages.
pub const CLAMP_WIDTH: i32 = 760;

/// Compact progress bar width inside `AdwActionRow` suffixes.
pub const PROGRESS_WIDTH: i32 = 108;

/// Standard account avatar diameter inside `AdwExpanderRow`.
pub const AVATAR_SIZE: i32 = 40;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Neutral,
    Accent,
    Success,
    Warning,
    Error,
}

impl Tone {
    pub fn css_class(self) -> &'static str {
        match self {
            Self::Neutral => "dim-label",
            Self::Accent => "accent",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Error => "error",
        }
    }
}

/// Applies the user's color scheme preference to `AdwStyleManager`.
pub fn apply_color_scheme(scheme: ColorScheme) {
    let manager = adw::StyleManager::default();
    let adw_scheme = match scheme {
        ColorScheme::System => adw::ColorScheme::Default,
        ColorScheme::Light => adw::ColorScheme::ForceLight,
        ColorScheme::Dark => adw::ColorScheme::ForceDark,
    };
    manager.set_color_scheme(adw_scheme);
}

/// Creates a scrollable, clamped vertical page container with standard HIG margins.
pub fn page_container() -> (gtk::ScrolledWindow, gtk::Box) {
    let content = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(SPACE_LG)
        .margin_top(SPACE_MD)
        .margin_bottom(SPACE_LG)
        .margin_start(SPACE_SM)
        .margin_end(SPACE_SM)
        .build();

    let clamp = adw::Clamp::new();
    clamp.set_maximum_size(CLAMP_WIDTH);
    clamp.set_tightening_threshold(520);
    clamp.set_child(Some(&content));

    let scroll = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vexpand(true)
        .child(&clamp)
        .build();

    (scroll, content)
}

/// Creates a semantic caption label for row statuses.
pub fn badge_label(text: &str, tone: Tone) -> gtk::Label {
    let label = gtk::Label::new(Some(text));
    label.add_css_class("caption");
    label.add_css_class(tone.css_class());
    label.set_valign(gtk::Align::Center);
    label
}

/// Removes all children from a `GtkBox`.
pub fn clear_box(container: &gtk::Box) {
    while let Some(child) = container.first_child() {
        container.remove(&child);
    }
}
