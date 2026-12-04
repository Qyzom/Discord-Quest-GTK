//! Diagnostic log panel.
//!
//! Every line is already redacted by [`crate::core::log::LogEntry`]. Lines are
//! capped at [`MAX_LINES`] and presented inside a standard Adwaita `boxed-list`.

use std::cell::RefCell;
use std::rc::Rc;

use adw::prelude::*;

use crate::core::i18n::{self, Lang};
use crate::core::log::{Level, LogEntry};
use crate::ui::design::{self, Tone};

const MAX_LINES: usize = 400;

pub struct LogPanel {
    pub container: gtk::ScrolledWindow,
    list: gtk::ListBox,
    empty: adw::StatusPage,
    clear_button: gtk::Button,
    header_group: adw::PreferencesGroup,
    lines: Rc<RefCell<usize>>,
}

impl LogPanel {
    pub fn new(lang: Lang) -> Self {
        let (scroll, content) = design::page_container();

        let clear_button = gtk::Button::with_label(i18n::btn_clear_log(lang));
        clear_button.add_css_class("flat");
        clear_button.set_valign(gtk::Align::Center);

        let header_group = adw::PreferencesGroup::builder()
            .title(i18n::tab_log(lang))
            .build();
        header_group.set_header_suffix(Some(&clear_button));

        let list = gtk::ListBox::new();
        list.set_selection_mode(gtk::SelectionMode::None);
        list.add_css_class("boxed-list");
        header_group.add(&list);

        let empty = adw::StatusPage::builder()
            .icon_name("text-x-generic-symbolic")
            .title(i18n::log_empty_title(lang))
            .description(i18n::log_empty_desc(lang))
            .build();

        content.append(&empty);
        content.append(&header_group);
        header_group.set_visible(false);

        let lines = Rc::new(RefCell::new(0usize));
        {
            let list = list.clone();
            let empty = empty.clone();
            let header_group = header_group.clone();
            let lines = lines.clone();
            clear_button.connect_clicked(move |_| {
                while let Some(row) = list.row_at_index(0) {
                    list.remove(&row);
                }
                *lines.borrow_mut() = 0;
                header_group.set_visible(false);
                empty.set_visible(true);
            });
        }

        Self {
            container: scroll,
            list,
            empty,
            clear_button,
            header_group,
            lines,
        }
    }

    pub fn apply_lang(&self, lang: Lang) {
        self.header_group.set_title(i18n::tab_log(lang));
        self.clear_button.set_label(i18n::btn_clear_log(lang));
        self.empty.set_title(i18n::log_empty_title(lang));
        self.empty.set_description(Some(i18n::log_empty_desc(lang)));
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
        label.set_margin_top(design::SPACE_XS);
        label.set_margin_bottom(design::SPACE_XS);
        label.set_margin_start(design::SPACE_SM);
        label.set_margin_end(design::SPACE_SM);
        label.add_css_class("monospace");
        label.add_css_class("caption");
        label.add_css_class(level_tone(entry.level).css_class());
        row.set_child(Some(&label));

        self.list.append(&row);
        *self.lines.borrow_mut() += 1;
        self.empty.set_visible(false);
        self.header_group.set_visible(true);

        while *self.lines.borrow() > MAX_LINES {
            let Some(first) = self.list.row_at_index(0) else {
                break;
            };
            self.list.remove(&first);
            *self.lines.borrow_mut() -= 1;
        }

        let adjustment = self.container.vadjustment();
        glib::idle_add_local_once(move || adjustment.set_value(adjustment.upper()));
    }
}

fn level_tone(level: Level) -> Tone {
    match level {
        Level::Info => Tone::Neutral,
        Level::Success => Tone::Success,
        Level::Warn => Tone::Warning,
        Level::Error => Tone::Error,
    }
}

fn stamp() -> String {
    glib::DateTime::now_local()
        .ok()
        .and_then(|date_time| date_time.format("%H:%M:%S").ok())
        .map(|text| text.to_string())
        .unwrap_or_default()
}
