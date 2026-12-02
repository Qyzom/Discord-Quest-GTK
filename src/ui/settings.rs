//! Preferences and the About dialog.

use std::rc::Rc;

use adw::prelude::*;

use crate::ui::{accounts, escape, Command, State};

pub fn build(state: &Rc<State>) -> adw::PreferencesPage {
    let page = adw::PreferencesPage::new();

    let discovery = adw::PreferencesGroup::builder()
        .title("Обнаружение")
        .description(
            "Скан читает только локальные файлы клиентов. Сеть нужна лишь для \
             проверки токена.",
        )
        .build();

    let verify_row = adw::SwitchRow::builder()
        .title("Проверять токены при запуске")
        .subtitle("Один GET /users/@me на аккаунт: имя, аватар, статус сессии")
        .build();
    verify_row.set_active(state.settings.borrow().verify_on_start);
    {
        let settings = state.settings();
        verify_row.connect_active_notify(move |row| {
            let mut settings = settings.borrow_mut();
            settings.verify_on_start = row.is_active();
            let _ = settings.save();
        });
    }
    discovery.add(&verify_row);

    let paths_row = adw::SwitchRow::builder()
        .title("Показывать пути профилей")
        .subtitle("Путь к Local Storage в карточке аккаунта и в списке клиентов")
        .build();
    paths_row.set_active(state.settings.borrow().show_paths);
    {
        let state = state.clone();
        paths_row.connect_active_notify(move |row| {
            {
                let mut settings = state.settings.borrow_mut();
                settings.show_paths = row.is_active();
                let _ = settings.save();
            }
            accounts::render(&state);
        });
    }
    discovery.add(&paths_row);

    let rescan_row = adw::ActionRow::builder()
        .title("Пересканировать сейчас")
        .subtitle("Заново обойти XDG-конфиг, Flatpak и Snap")
        .build();
    rescan_row.set_activatable(false);
    let rescan = gtk::Button::with_label("Сканировать");
    rescan.set_valign(gtk::Align::Center);
    {
        let state = state.clone();
        rescan.connect_clicked(move |_| state.send(Command::Scan));
    }
    rescan_row.add_suffix(&rescan);
    discovery.add(&rescan_row);

    page.add(&discovery);

    let privacy = adw::PreferencesGroup::builder()
        .title("Приватность")
        .build();
    privacy.add(&info_row(
        "Токены не покидают память",
        "Скан читает Local Storage, токен живёт в Zeroizing<String> и обнуляется \
         при выходе. В конфиг, журнал и на диск он не попадает.",
    ));
    privacy.add(&info_row(
        "Свой аккаунт — свои риски",
        "Автоматизация квестов нарушает ToS Discord. С апреля 2026 Discord \
         выписывает Account Standing violation и блокирует квесты на 10–15 дней. \
         Гарантий «не палиться» не существует ни у одного инструмента.",
    ));
    page.add(&privacy);

    let about_group = adw::PreferencesGroup::builder()
        .title("О приложении")
        .build();
    let about_row = adw::ActionRow::builder()
        .title("Версия и лицензия")
        .subtitle(escape(&format!(
            "Discord Quest GTK {} · MIT",
            env!("CARGO_PKG_VERSION")
        )))
        .build();
    about_row.add_prefix(&gtk::Image::from_icon_name("help-about-symbolic"));
    about_row.set_activatable(true);
    {
        let window = state.window.clone();
        about_row.connect_activated(move |_| show_about(&window));
    }
    about_group.add(&about_row);
    page.add(&about_group);

    page
}

fn info_row(title: &str, subtitle: &str) -> adw::ActionRow {
    let row = adw::ActionRow::builder()
        .title(title)
        .subtitle(escape(subtitle))
        .build();
    row.set_activatable(false);
    row.set_subtitle_lines(0);
    row
}

fn show_about(window: &adw::ApplicationWindow) {
    let dialog = adw::AboutDialog::new();
    dialog.set_application_name("Discord Quest GTK");
    dialog.set_application_icon("io.github.qyzom.DiscordQuestGtk");
    dialog.set_version(env!("CARGO_PKG_VERSION"));
    dialog.set_developer_name("Qyzom");
    dialog.set_developers(&["Qyzom"]);
    dialog.set_website("https://github.com/Qyzom/Discord-Quest-GTK");
    dialog.set_issue_url("https://github.com/Qyzom/Discord-Quest-GTK/issues");
    dialog.set_license_type(gtk::License::MitX11);
    dialog.present(Some(window));
}
