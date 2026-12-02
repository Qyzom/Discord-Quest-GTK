//! Diagnostic log panel.
//!
//! Every line is already redacted by [`crate::core::log::LogEntry`], so the view
//! only has to colour it. Lines are capped: the log is for the current session,
//! not a transcript.

use std::cell::RefCell;
use std::rc::Rc;

use adw::prelude::*;

use crate::core::log::{Level, LogEntry};

const MAX_LINES: usize = 400;

pub struct LogPanel {
    pub scroll: gtk::ScrolledWindow,
    list: gtk::ListBox,
    lines: Rc<RefCell<usize>>,
}

impl LogPanel {
    pub fn new() -> Self {
        let list = gtk::ListBox::new();
        list.set_selection_mode(gtk::SelectionMode::None);
        list.add_css_class("boxed-list");
        list.set_margin_top(18);
        list.set_margin_bottom(18);
        list.set_margin_start(18);
        list.set_margin_end(18);

        let clamp = adw::Clamp::new();
        clamp.set_child(Some(&list));

        let scroll = gtk::ScrolledWindow::builder()
            .vexpand(true)
            .hexpand(true)
            .child(&clamp)
            .build();

        Self {
            scroll,
            list,
            lines: Rc::new(RefCell::new(0)),
        }
    }

    pub fn append(&self, entry: &LogEntry) {
        let row = gtk::ListBoxRow::new();
        row.set_activatable(false);
        row.set_selectable(false);

        let label = gtk::Label::new(Some(&format!("{}  {}", stamp(), entry.text)));
        label.set_xalign(0.0);
        label.set_wrap(true);
        label.set_wrap_mode(gtk::pango::WrapMode::WordChar);
        label.set_selectable(true);
        label.set_margin_top(6);
        label.set_margin_bottom(6);
        label.set_margin_start(12);
        label.set_margin_end(12);
        label.add_css_class("monospace");
        label.add_css_class(level_class(entry.level));
        row.set_child(Some(&label));

        self.list.append(&row);
        *self.lines.borrow_mut() += 1;

        while *self.lines.borrow() > MAX_LINES {
            let Some(first) = self.list.row_at_index(0) else {
                break;
            };
            self.list.remove(&first);
            *self.lines.borrow_mut() -= 1;
        }

        let adjustment = self.scroll.vadjustment();
        glib::idle_add_local_once(move || adjustment.set_value(adjustment.upper()));
    }
}

fn level_class(level: Level) -> &'static str {
    match level {
        Level::Info => "dim-label",
        Level::Success => "success",
        Level::Warn => "warning",
        Level::Error => "error",
    }
}

fn stamp() -> String {
    glib::DateTime::now_local()
        .ok()
        .and_then(|date_time| date_time.format("%H:%M:%S").ok())
        .map(|text| text.to_string())
        .unwrap_or_default()
}
