//! Account and client rows.
//!
//! Rows are rebuilt from [`State`] on every change. That is cheap for the handful
//! of accounts a person has, and it keeps the whole view a pure function of the
//! scanner output — no stale widgets to reconcile.
//!
//! Adwaita parses row titles and subtitles as Pango markup, so every string that
//! can contain user or filesystem data goes through [`escape`] first.

use std::rc::Rc;

use adw::prelude::*;

use crate::core::token::{Account, ClientScan, Source, Verification};
use crate::ui::{escape, State};

pub fn render(state: &Rc<State>) {
    clear(&state.accounts_box);
    clear(&state.clients_box);

    let accounts = state.accounts.borrow();
    let clients = state.clients.borrow();
    let show_paths = state.settings.borrow().show_paths;

    state
        .empty
        .set_visible(accounts.is_empty() && !state.busy.get());

    if !accounts.is_empty() {
        let group = adw::PreferencesGroup::builder()
            .title("Аккаунты")
            .description(
                "Одна карточка на аккаунт. Токен читается с диска один раз и \
                 остаётся в памяти процесса.",
            )
            .build();
        for account in accounts.iter() {
            group.add(&build_account_row(state, account, show_paths));
        }
        state.accounts_box.append(&group);
    }

    if !clients.is_empty() {
        let group = adw::PreferencesGroup::builder()
            .title("Клиенты Discord")
            .description(format!(
                "Проверено каталогов: {} · XDG-конфиг, Flatpak, Snap",
                state.profiles_checked.get()
            ))
            .build();
        for client in clients.iter() {
            group.add(&build_client_row(client, show_paths));
        }
        state.clients_box.append(&group);
    }
}

fn clear(container: &gtk::Box) {
    while let Some(child) = container.first_child() {
        container.remove(&child);
    }
}

fn build_account_row(state: &Rc<State>, account: &Account, show_paths: bool) -> adw::ExpanderRow {
    let title = escape(&account.display_name());
    let subtitle = escape(&subtitle_for_account(account, show_paths));
    let row = adw::ExpanderRow::builder()
        .title(&title)
        .subtitle(&subtitle)
        .build();

    // AdwAvatar renders a single glyph, so only a real identity gets initials;
    // an unidentified session gets the neutral person icon instead of one digit.
    let avatar = match &account.identity {
        Some(_) => adw::Avatar::new(44, Some(&account.initials()), true),
        None => adw::Avatar::new(44, None, false),
    };
    row.add_prefix(&avatar);

    let (text, css) = badge(account.verification);
    let badge = gtk::Label::new(Some(text));
    badge.add_css_class(css);
    badge.add_css_class("caption");
    badge.set_valign(gtk::Align::Center);
    row.add_suffix(&badge);

    // A refresh glyph: a checkmark next to «недействителен» would read as a
    // confirmation of the failure.
    let check = gtk::Button::from_icon_name("view-refresh-symbolic");
    check.add_css_class("flat");
    check.set_valign(gtk::Align::Center);
    check.set_tooltip_text(Some("Проверить этот токен через Discord"));
    {
        let state = state.clone();
        let key = account.key.clone();
        check.connect_clicked(move |_| state.send_verify(Some(&key)));
    }
    row.add_suffix(&check);

    for source in &account.sources {
        row.add_row(&build_source_row(source, show_paths));
    }

    let token_subtitle = escape(&format!(
        "в памяти · {} символов · на диск не пишется",
        account.token.length()
    ));
    let token_row = adw::ActionRow::builder()
        .title("Токен")
        .subtitle(&token_subtitle)
        .build();
    token_row.add_prefix(&gtk::Image::from_icon_name("dialog-password-symbolic"));
    token_row.set_activatable(false);
    row.add_row(&token_row);

    if let Some(id) = account.user_id {
        let id_row = adw::ActionRow::builder()
            .title("ID")
            .subtitle(id.to_string())
            .build();
        id_row.add_prefix(&gtk::Image::from_icon_name("avatar-default-symbolic"));
        id_row.set_activatable(false);
        row.add_row(&id_row);
    }

    if let Some(modified) = account.modified.and_then(format_system_time) {
        let modified_row = adw::ActionRow::builder()
            .title("Профиль обновлён")
            .subtitle(escape(&modified))
            .build();
        modified_row.add_prefix(&gtk::Image::from_icon_name("document-open-recent-symbolic"));
        modified_row.set_activatable(false);
        row.add_row(&modified_row);
    }

    row
}

fn build_source_row(source: &Source, show_paths: bool) -> adw::ActionRow {
    let subtitle = if show_paths {
        format!("{} · {}", source.install.label(), source.profile.display())
    } else {
        source.install.label().to_string()
    };
    let row = adw::ActionRow::builder()
        .title(source.client.label())
        .subtitle(escape(&subtitle))
        .build();
    row.add_prefix(&gtk::Image::from_icon_name("folder-symbolic"));
    row.set_activatable(false);
    row
}

fn build_client_row(client: &ClientScan, show_paths: bool) -> adw::ActionRow {
    let mut details = vec![format!("токенов: {}", client.tokens)];
    if client.encrypted_hint && client.tokens == 0 {
        details.push("значение зашифровано (нужен Secret Service)".to_string());
    }
    if show_paths {
        details.push(client.profile.display().to_string());
    }

    let title = escape(&format!(
        "{} · {}",
        client.client.label(),
        client.install.label()
    ));
    let row = adw::ActionRow::builder()
        .title(&title)
        .subtitle(escape(&details.join(" · ")))
        .build();
    row.add_prefix(&gtk::Image::from_icon_name(if client.tokens > 0 {
        "object-select-symbolic"
    } else {
        "dialog-warning-symbolic"
    }));
    row.set_activatable(false);
    row
}

fn subtitle_for_account(account: &Account, show_paths: bool) -> String {
    let mut parts = Vec::new();
    if let Some(handle) = account.handle() {
        parts.push(handle);
    }
    let clients: Vec<&str> = account
        .sources
        .iter()
        .map(|source| source.client.label())
        .collect();
    if !clients.is_empty() {
        parts.push(clients.join(", "));
    }
    if show_paths {
        if let Some(source) = account.preferred_source() {
            parts.push(source.profile.display().to_string());
        }
    }
    parts.join(" · ")
}

fn badge(verification: Verification) -> (&'static str, &'static str) {
    match verification {
        Verification::Unknown => ("не проверен", "dim-label"),
        Verification::Valid => ("подтверждён", "success"),
        Verification::Invalid => ("недействителен", "error"),
        Verification::Error => ("ошибка проверки", "warning"),
    }
}

fn format_system_time(time: std::time::SystemTime) -> Option<String> {
    let seconds = time
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_secs()
        .min(i64::MAX as u64) as i64;
    let stamp = glib::DateTime::from_unix_local(seconds).ok()?;
    stamp
        .format("%d.%m.%Y %H:%M")
        .ok()
        .map(|text| text.to_string())
}
