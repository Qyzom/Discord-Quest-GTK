//! Account and client rows using GNOME HIG `AdwPreferencesGroup` cards.

use std::rc::Rc;

use adw::prelude::*;

use crate::core::i18n::{self, Lang};
use crate::core::token::{Account, ClientScan, Source, Verification};
use crate::ui::design::{self, Tone};
use crate::ui::{escape, State};

pub fn render(state: &Rc<State>) {
    design::clear_box(&state.accounts_box);
    design::clear_box(&state.clients_box);

    let lang = state.lang();
    let accounts = state.accounts.borrow();
    let clients = state.clients.borrow();
    let show_paths = state.settings.borrow().show_paths;

    state.empty.set_visible(accounts.is_empty());

    if !accounts.is_empty() {
        let group = adw::PreferencesGroup::builder()
            .title(i18n::accounts_group_title(lang))
            .description(i18n::accounts_group_desc(lang))
            .build();
        let rows: Rc<std::cell::RefCell<Vec<glib::WeakRef<adw::ExpanderRow>>>> =
            Rc::new(std::cell::RefCell::new(Vec::new()));
        for account in accounts.iter() {
            let row = build_account_row(state, account, show_paths, lang);
            rows.borrow_mut().push(row.downgrade());
            group.add(&row);
        }
        let info_row = adw::ActionRow::builder()
            .subtitle(escape(i18n::accounts_switcher_banner(lang)))
            .subtitle_lines(3)
            .build();
        info_row.add_prefix(&gtk::Image::from_icon_name("dialog-information-symbolic"));
        info_row.set_activatable(false);
        group.add(&info_row);
        // Accordion: allow at most one expanded account card at a time.
        let count = rows.borrow().len();
        for idx in 0..count {
            let Some(row) = rows.borrow()[idx].upgrade() else {
                continue;
            };
            let rows = rows.clone();
            row.connect_expanded_notify(move |current| {
                if !current.is_expanded() {
                    return;
                }
                for (other_idx, weak_other) in rows.borrow().iter().enumerate() {
                    if other_idx != idx {
                        if let Some(other) = weak_other.upgrade() {
                            if other.is_expanded() {
                                other.set_expanded(false);
                            }
                        }
                    }
                }
            });
        }
        state.accounts_box.append(&group);
    }

    if !clients.is_empty() {
        let group = adw::PreferencesGroup::builder()
            .title(i18n::clients_group_title(lang))
            .description(i18n::clients_group_desc(lang, state.profiles_checked.get()))
            .build();
        for client in clients.iter() {
            group.add(&build_client_row(client, show_paths, lang));
        }
        state.clients_box.append(&group);
    }
}

fn build_account_row(
    state: &Rc<State>,
    account: &Account,
    show_paths: bool,
    lang: Lang,
) -> adw::ExpanderRow {
    let title = escape(&account.display_name());
    let subtitle = escape(&subtitle_for_account(account, show_paths));
    let row = adw::ExpanderRow::builder()
        .title(&title)
        .subtitle(&subtitle)
        .build();

    if let Some(bytes) = state.avatars.borrow().get(&account.key) {
        let gbytes = glib::Bytes::from_owned(bytes.clone());
        if let Ok(texture) = gtk::gdk::Texture::from_bytes(&gbytes) {
            let avatar = adw::Avatar::new(design::AVATAR_SIZE, None, false);
            avatar.set_custom_image(Some(&texture));
            row.add_prefix(&avatar);
        }
    }

    let badge = design::badge_label(
        i18n::verify_badge(lang, account.verification),
        verify_tone(account.verification),
    );
    row.add_suffix(&badge);

    let check = gtk::Button::from_icon_name("view-refresh-symbolic");
    check.add_css_class("flat");
    check.set_valign(gtk::Align::Center);
    check.set_tooltip_text(Some(i18n::tooltip_verify_account(lang)));
    {
        let state = state.clone();
        let key = account.key.clone();
        check.connect_clicked(move |_| state.send_verify(Some(&key)));
    }
    state.bind_busy_button(&check);
    row.add_suffix(&check);

    if account.verification != Verification::Valid
        && !state.runs.borrow().contains_key(&account.key)
    {
        let remove = gtk::Button::from_icon_name("edit-delete-symbolic");
        remove.add_css_class("flat");
        remove.set_valign(gtk::Align::Center);
        remove.set_tooltip_text(Some(i18n::tooltip_remove_account(lang)));
        state.bind_busy_button(&remove);
        let state = state.clone();
        let key = account.key.clone();
        remove.connect_clicked(move |_| state.remove_unverified(&key));
        row.add_suffix(&remove);
    }

    if let Some(block_reason) = state.account_blocks.borrow().get(&account.key) {
        let block_row = adw::ActionRow::builder()
            .title(escape(block_reason))
            .build();
        block_row.add_prefix(&gtk::Image::from_icon_name("dialog-warning-symbolic"));
        block_row.add_css_class("warning");
        block_row.set_activatable(false);
        row.add_row(&block_row);
    }

    for source in &account.sources {
        row.add_row(&build_source_row(source, show_paths));
    }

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
            .title(i18n::profile_updated_title(lang))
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

fn build_client_row(client: &ClientScan, show_paths: bool, lang: Lang) -> adw::ActionRow {
    let mut details = vec![i18n::client_tokens_count(lang, client.tokens)];
    if client.encrypted_hint && client.tokens == 0 {
        details.push(i18n::client_encrypted_hint(lang).to_string());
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

fn verify_tone(verification: Verification) -> Tone {
    match verification {
        Verification::Unknown => Tone::Neutral,
        Verification::Valid => Tone::Success,
        Verification::Invalid => Tone::Error,
        Verification::Error => Tone::Warning,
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
