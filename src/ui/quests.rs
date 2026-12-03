//! Quests page: one card per account, one row per quest, live progress.
//!
//! The page is a pure function of [`State::quests`]: every engine snapshot
//! rebuilds the rows. That is cheap for a few dozen quests and keeps the view
//! from drifting out of sync with Discord.

use std::rc::Rc;

use adw::prelude::*;

use crate::core::engine::{QuestState, QuestView};
use crate::core::quest::Strategy;
use crate::ui::{escape, State};

pub struct AccountQuests {
    pub key: String,
    pub name: String,
    pub quests: Vec<QuestView>,
}

pub fn render(state: &Rc<State>) {
    clear(&state.quests_box);

    let accounts = state.quests.borrow();
    let total: usize = accounts.iter().map(|account| account.quests.len()).sum();
    state
        .quests_empty
        .set_visible(total == 0 && !state.busy.get());

    for account in accounts.iter() {
        if account.quests.is_empty() {
            continue;
        }
        let available = account
            .quests
            .iter()
            .filter(|quest| matches!(quest.state, QuestState::Available | QuestState::Running))
            .count();
        let group = adw::PreferencesGroup::builder()
            .title(escape(&account.name))
            .description(escape(&format!(
                "{} квестов · доступно сейчас: {available}",
                account.quests.len()
            )))
            .build();

        let running = state.runs.borrow().contains_key(&account.key);
        let action = gtk::Button::with_label(if running {
            "Остановить"
        } else {
            "Выполнить"
        });
        action.add_css_class("pill");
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

        for quest in &account.quests {
            group.add(&build_row(state, &account.key, quest));
        }
        state.quests_box.append(&group);
    }
}

fn build_row(state: &Rc<State>, account_key: &str, quest: &QuestView) -> adw::ActionRow {
    let subtitle = summary(quest);
    let row = adw::ActionRow::builder()
        .title(escape(&quest.name))
        .subtitle(escape(&subtitle))
        .build();
    row.add_prefix(&gtk::Image::from_icon_name(icon_for(quest)));
    row.set_activatable(false);

    let progress = gtk::ProgressBar::new();
    progress.set_fraction(quest.progress_ratio());
    progress.set_width_request(130);
    progress.set_valign(gtk::Align::Center);
    progress.set_show_text(false);

    let text = gtk::Label::new(Some(&quest.progress_text()));
    text.add_css_class("caption");
    text.add_css_class("dim-label");

    let (badge_text, badge_css) = badge(quest);
    let badge = gtk::Label::new(Some(badge_text));
    badge.add_css_class("caption");
    badge.add_css_class(badge_css);
    badge.set_valign(gtk::Align::Center);

    let boxed = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(10)
        .valign(gtk::Align::Center)
        .build();
    boxed.append(&progress);
    boxed.append(&text);
    boxed.append(&badge);

    if quest.state == QuestState::Available && !state.runs.borrow().contains_key(account_key) {
        let play = gtk::Button::from_icon_name("media-playback-start-symbolic");
        play.add_css_class("flat");
        play.set_tooltip_text(Some("Выполнить только этот квест"));
        {
            let state = state.clone();
            let key = account_key.to_string();
            let id = quest.id.clone();
            play.connect_clicked(move |_| {
                state.start_quests(Some(key.clone()), Some(id.clone()), true);
            });
        }
        boxed.append(&play);
    }

    row.add_suffix(&boxed);
    row
}

fn summary(quest: &QuestView) -> String {
    let mut parts = vec![quest.game.clone()];
    if !quest.task_label.is_empty() {
        parts.push(quest.task_label.clone());
    }
    if let Some(reward) = &quest.reward {
        parts.push(format!("награда: {reward}"));
    }
    if let Some(days) = quest.expires_in() {
        if days > 0 {
            parts.push(format!("ещё {} дн.", (days / 86_400).max(1)));
        } else {
            parts.push("истёк".to_string());
        }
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
        Strategy::Activity => "media-playback-start-symbolic",
        Strategy::Unsupported(_) => "dialog-warning-symbolic",
    }
}

fn badge(quest: &QuestView) -> (&'static str, &'static str) {
    match quest.state {
        QuestState::Available => ("доступен", "dim-label"),
        QuestState::Running => ("выполняется", "accent"),
        QuestState::Completed => ("выполнен", "success"),
        QuestState::Claimed => ("получено", "success"),
        QuestState::Expired => ("истёк", "dim-label"),
        QuestState::Skipped => ("пропущен", "warning"),
        QuestState::Failed => ("ошибка", "error"),
    }
}

fn clear(container: &gtk::Box) {
    while let Some(child) = container.first_child() {
        container.remove(&child);
    }
}
