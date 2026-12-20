//! Diagnostic log panel with bounded internal scrolling and configurable line limit.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use adw::prelude::*;

use crate::core::i18n::{self, Lang};
use crate::core::log::{Level, LogEntry};
use crate::ui::design::{self, Tone};

const LIMIT_OPTIONS: [usize; 3] = [100, 250, 500];

pub struct LogPanel {
    pub container: gtk::ScrolledWindow,
    inner_scroll: gtk::ScrolledWindow,
    list: gtk::ListBox,
    empty: adw::StatusPage,
    clear_button: gtk::Button,
    limit_dropdown: gtk::DropDown,
    header_group: adw::PreferencesGroup,
    lines: Rc<RefCell<usize>>,
    max_lines: Rc<Cell<usize>>,
}

impl LogPanel {
    pub fn new(
        lang: Lang,
        initial_limit: usize,
        on_limit_change: impl Fn(usize) + 'static,
    ) -> Self {
        let (outer_scroll, content) = design::page_container();

        let max_lines = Rc::new(Cell::new(initial_limit.max(50)));
        let lines = Rc::new(RefCell::new(0usize));

        let limit_model = gtk::StringList::new(&["100", "250", "500"]);
        let limit_idx = LIMIT_OPTIONS
            .iter()
            .position(|&v| v == initial_limit)
            .unwrap_or(1) as u32;
        let limit_dropdown = gtk::DropDown::new(Some(limit_model), gtk::Expression::NONE);
        limit_dropdown.set_selected(limit_idx);
        limit_dropdown.set_valign(gtk::Align::Center);
        limit_dropdown.set_tooltip_text(Some(i18n::log_limit_label(lang)));

        let clear_button = gtk::Button::with_label(i18n::btn_clear_log(lang));
        clear_button.set_valign(gtk::Align::Center);

        let header_actions = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .spacing(design::SPACE_XS)
            .valign(gtk::Align::Center)
            .build();
        header_actions.append(&limit_dropdown);
        header_actions.append(&clear_button);

        let header_group = adw::PreferencesGroup::builder()
            .title(i18n::tab_log(lang))
            .build();
        header_group.set_header_suffix(Some(&header_actions));

        let list = gtk::ListBox::new();
        list.set_selection_mode(gtk::SelectionMode::None);
        list.add_css_class("boxed-list");

        let inner_scroll = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .vscrollbar_policy(gtk::PolicyType::Automatic)
            .min_content_height(420)
            .vexpand(true)
            .child(&list)
            .build();
        header_group.add(&inner_scroll);

        let empty = adw::StatusPage::builder()
            .icon_name("text-x-generic-symbolic")
            .title(i18n::log_empty_title(lang))
            .description(i18n::log_empty_desc(lang))
            .build();

        content.append(&empty);
        content.append(&header_group);
        header_group.set_visible(false);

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

        {
            let max_lines = max_lines.clone();
            let list = list.clone();
            let lines = lines.clone();
            limit_dropdown.connect_selected_notify(move |dd| {
                let limit = LIMIT_OPTIONS
                    .get(dd.selected() as usize)
                    .copied()
                    .unwrap_or(250);
                max_lines.set(limit);
                trim_list(&list, &lines, limit);
                on_limit_change(limit);
            });
        }

        Self {
            container: outer_scroll,
            inner_scroll,
            list,
            empty,
            clear_button,
            limit_dropdown,
            header_group,
            lines,
            max_lines,
        }
    }

    pub fn apply_lang(&self, lang: Lang) {
        self.header_group.set_title(i18n::tab_log(lang));
        self.clear_button.set_label(i18n::btn_clear_log(lang));
        self.limit_dropdown
            .set_tooltip_text(Some(i18n::log_limit_label(lang)));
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

        trim_list(&self.list, &self.lines, self.max_lines.get());

        let adjustment = self.inner_scroll.vadjustment();
        glib::idle_add_local_once(move || adjustment.set_value(adjustment.upper()));
    }
}

fn trim_list(list: &gtk::ListBox, lines: &Rc<RefCell<usize>>, limit: usize) {
    while *lines.borrow() > limit {
        let Some(first) = list.row_at_index(0) else {
            break;
        };
        list.remove(&first);
        *lines.borrow_mut() -= 1;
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
