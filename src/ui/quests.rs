//! Quests page: clean HIG account groups, quest rows, filtering and aligned progress.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use adw::prelude::*;

use crate::core::engine::{QuestState, QuestView};
use crate::core::i18n::{self, Lang};
use crate::core::quest::Strategy;
use crate::ui::design::{self, Tone};
use crate::ui::{escape, State};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum QuestFilter {
    #[default]
    All,
    Available,
    Completed,
}

impl QuestFilter {
    pub fn from_index(index: u32) -> Self {
        match index {
            1 => Self::Available,
            2 => Self::Completed,
            _ => Self::All,
        }
    }

    pub fn matches(self, state: QuestState) -> bool {
        match self {
            Self::All => true,
            Self::Available => matches!(state, QuestState::Available | QuestState::Running),
            Self::Completed => matches!(state, QuestState::Completed | QuestState::Claimed),
        }
    }
}

pub struct AccountQuests {
    pub key: String,
    pub name: String,
    pub quests: Vec<QuestView>,
}

pub struct QuestRowWidgets {
    pub state: QuestState,
    pub progress: gtk::ProgressBar,
}

pub type RowMap = RefCell<HashMap<(String, String), QuestRowWidgets>>;

pub fn render(state: &Rc<State>) {
    design::clear_box(&state.quests_box);
    state.quest_rows.borrow_mut().clear();

    let lang = state.lang();
    let filter = state.quest_filter.get();
    let selected_acc = state.selected_account.borrow().clone();
    let accounts = state.quests.borrow();
    let total: usize = accounts.iter().map(|account| account.quests.len()).sum();
    state.quests_empty.set_visible(total == 0);

    for account in accounts.iter() {
        if let Some(ref only_key) = selected_acc {
            if &account.key != only_key {
                continue;
            }
        } else if accounts.len() > 1
            && accounts
                .first()
                .is_some_and(|first| first.key != account.key)
        {
            continue;
        }
        let filtered: Vec<&QuestView> = account
            .quests
            .iter()
            .filter(|q| filter.matches(q.state))
            .collect();
        if filtered.is_empty() {
            continue;
        }

        let available = account
            .quests
            .iter()
            .filter(|quest| matches!(quest.state, QuestState::Available | QuestState::Running))
            .count();

        let group = adw::PreferencesGroup::builder()
            .title(escape(&account.name))
            .description(escape(&i18n::account_quests_desc(
                lang,
                account.quests.len(),
                available,
            )))
            .build();

        if let Some(block_reason) = state.account_blocks.borrow().get(&account.key) {
            let block_row = adw::ActionRow::builder()
                .title(escape(block_reason))
                .build();
            block_row.add_prefix(&gtk::Image::from_icon_name("dialog-warning-symbolic"));
            block_row.add_css_class("warning");
            block_row.set_activatable(false);
            group.add(&block_row);
        }

        let running = state.runs.borrow().contains_key(&account.key);
        let action = gtk::Button::with_label(if running {
            i18n::btn_stop(lang)
        } else {
            i18n::btn_run(lang)
        });
        action.add_css_class("pill");
        if running {
            action.add_css_class("destructive-action");
        } else if available > 0 {
            action.add_css_class("suggested-action");
        }
        action.set_valign(gtk::Align::Center);
        {
            let state = state.clone();
            let key = account.key.clone();
            action.connect_clicked(move |_| {
                if state.runs.borrow().contains_key(&key) {
                    state.stop_quests(&key);
                } else {
                    state.start_quests(Some(key.clone()), None, true);
                }
            });
        }
        group.set_header_suffix(Some(&action));

        for quest in filtered {
            let (row, widgets) = build_row(state, &account.key, quest, lang);
            state
                .quest_rows
                .borrow_mut()
                .insert((account.key.clone(), quest.id.clone()), widgets);
            group.add(&row);
        }
        state.quests_box.append(&group);
    }
}

/// Updates progress in place when the quest's state is unchanged; returns `false`
/// when a state transition occurred and a full `render` is needed.
pub fn update_progress(state: &Rc<State>, account_key: &str, quest: &QuestView) -> bool {
    let rows = state.quest_rows.borrow();
    let Some(widgets) = rows.get(&(account_key.to_string(), quest.id.clone())) else {
        return false;
    };
    if widgets.state != quest.state {
        return false;
    }
    widgets.progress.set_fraction(quest.progress_ratio());
    true
}

fn build_row(
    state: &Rc<State>,
    account_key: &str,
    quest: &QuestView,
    lang: Lang,
) -> (gtk::ListBoxRow, QuestRowWidgets) {
    let row = gtk::ListBoxRow::new();
    row.set_activatable(false);
    row.set_selectable(false);

    let icon = gtk::Image::from_icon_name(icon_for(quest));
    icon.set_valign(gtk::Align::Center);

    let title_label = gtk::Label::new(Some(&quest.name));
    title_label.set_xalign(0.0);
    title_label.set_ellipsize(gtk::pango::EllipsizeMode::End);
    title_label.set_single_line_mode(true);

    let subtitle_label = gtk::Label::new(Some(&summary(quest, lang)));
    subtitle_label.set_xalign(0.0);
    subtitle_label.set_ellipsize(gtk::pango::EllipsizeMode::End);
    subtitle_label.set_single_line_mode(true);
    subtitle_label.add_css_class("caption");
    subtitle_label.add_css_class("dim-label");

    let text_box = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(2)
        .hexpand(true)
        .valign(gtk::Align::Center)
        .build();
    text_box.append(&title_label);
    text_box.append(&subtitle_label);

    let progress = gtk::ProgressBar::new();
    progress.set_fraction(quest.progress_ratio());
    progress.set_width_request(design::PROGRESS_WIDTH);
    progress.set_valign(gtk::Align::Center);
    progress.set_show_text(false);

    let status_area = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(design::SPACE_XS)
        .valign(gtk::Align::Center)
        .width_request(146)
        .build();

    let badge = design::badge_label(
        i18n::state_label(lang, quest.state),
        state_tone(quest.state),
    );

    if quest.state == QuestState::Claimed {
        badge.add_css_class("heading");
        badge.add_css_class("dim-label");
        badge.add_css_class("card");
        badge.set_hexpand(true);
        badge.set_xalign(0.5);
        badge.set_margin_top(2);
        badge.set_margin_bottom(2);
        status_area.append(&badge);
    } else {
        badge.set_hexpand(true);
        badge.set_xalign(0.5);
        if matches!(quest.state, QuestState::Completed | QuestState::Running) {
            badge.add_css_class("heading");
        }
        status_area.append(&badge);

        let action_slot = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .halign(gtk::Align::End)
            .valign(gtk::Align::Center)
            .width_request(34)
            .build();

        if quest.state == QuestState::Running {
            let spinner = gtk::Spinner::new();
            spinner.start();
            action_slot.append(&spinner);
        } else if quest.state == QuestState::Available
            && !state.runs.borrow().contains_key(account_key)
        {
            let play = gtk::Button::from_icon_name("media-playback-start-symbolic");
            play.add_css_class("flat");
            play.set_tooltip_text(Some(i18n::tooltip_run_single(lang)));
            {
                let state = state.clone();
                let key = account_key.to_string();
                let id = quest.id.clone();
                play.connect_clicked(move |_| {
                    state.start_quests(Some(key.clone()), Some(id.clone()), true);
                });
            }
            action_slot.append(&play);
        } else if quest.state == QuestState::Completed && !quest.claimed {
            let claim = gtk::Button::from_icon_name("object-select-symbolic");
            claim.add_css_class("flat");
            claim.set_tooltip_text(Some(i18n::tooltip_claim_reward(lang)));
            {
                let state = state.clone();
                let key = account_key.to_string();
                let id = quest.id.clone();
                claim.connect_clicked(move |_| {
                    state.claim_quest(&key, &id);
                });
            }
            action_slot.append(&claim);
        }
        status_area.append(&action_slot);
    }

    let right_box = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(design::SPACE_SM)
        .hexpand(false)
        .valign(gtk::Align::Center)
        .build();
    right_box.append(&progress);
    right_box.append(&status_area);

    let container = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(design::SPACE_SM)
        .margin_top(10)
        .margin_bottom(10)
        .margin_start(14)
        .margin_end(14)
        .build();
    container.append(&icon);
    container.append(&text_box);
    container.append(&right_box);
    row.set_child(Some(&container));

    let widgets = QuestRowWidgets {
        state: quest.state,
        progress,
    };
    (row, widgets)
}

fn summary(quest: &QuestView, lang: Lang) -> String {
    let mut parts = Vec::new();
    if let Some(reward) = &quest.reward {
        parts.push(i18n::reward_prefix(lang, reward));
    }
    if let Some(secs) = quest.expires_in() {
        parts.push(i18n::expires_label(lang, secs));
    }
    if let Some(detail) = &quest.detail {
        parts.push(detail.clone());
    }
    parts.join(" · ")
}

fn icon_for(quest: &QuestView) -> &'static str {
    match quest.strategy {
        Strategy::Video => "video-x-generic-symbolic",
        Strategy::Desktop => "applications-games-symbolic",
        Strategy::Stream => "video-display-symbolic",
        Strategy::Activity => "media-playback-start-symbolic",
        Strategy::Unsupported(_) => "dialog-warning-symbolic",
    }
}

fn state_tone(state: QuestState) -> Tone {
    match state {
        QuestState::Available => Tone::Neutral,
        QuestState::Running => Tone::Accent,
        QuestState::Completed => Tone::Accent,
        QuestState::Claimed => Tone::Neutral,
        QuestState::Expired => Tone::Neutral,
        QuestState::Skipped => Tone::Warning,
        QuestState::Failed => Tone::Error,
    }
}
