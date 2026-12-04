//! Preferences and About dialog with live language and color scheme switching.

use std::rc::Rc;

use adw::prelude::*;

use crate::core::config::ColorScheme;
use crate::core::i18n::{self, Lang};
use crate::ui::{accounts, design, escape, Command, State};

pub fn build(state: &Rc<State>) -> adw::PreferencesPage {
    let page = adw::PreferencesPage::new();
    populate(&page, state);
    page
}

fn populate(page: &adw::PreferencesPage, state: &Rc<State>) {
    let lang = state.lang();

    // --- Appearance & Language ---------------------------------------------
    let appearance = adw::PreferencesGroup::builder()
        .title(escape(i18n::settings_appearance_title(lang)))
        .build();

    let lang_labels: Vec<&str> = Lang::ALL.iter().map(|l| l.label()).collect();
    let lang_model = gtk::StringList::new(&lang_labels);
    let lang_row = adw::ComboRow::builder()
        .title(i18n::settings_language_title(lang))
        .subtitle(i18n::settings_language_sub(lang))
        .model(&lang_model)
        .selected(lang.index())
        .build();
    {
        let state = state.clone();
        lang_row.connect_selected_notify(move |row| {
            let new_lang = Lang::from_index(row.selected());
            if new_lang == state.lang() {
                return;
            }
            {
                let mut settings = state.settings.borrow_mut();
                settings.language = new_lang;
                let _ = settings.save();
            }
            state.apply_language();
        });
    }
    appearance.add(&lang_row);

    let theme_model = gtk::StringList::new(&[
        i18n::settings_theme_system(lang),
        i18n::settings_theme_light(lang),
        i18n::settings_theme_dark(lang),
    ]);
    let current_scheme = state.settings.borrow().color_scheme;
    let theme_row = adw::ComboRow::builder()
        .title(i18n::settings_theme_title(lang))
        .model(&theme_model)
        .selected(current_scheme.index())
        .build();
    {
        let state = state.clone();
        theme_row.connect_selected_notify(move |row| {
            let scheme = ColorScheme::from_index(row.selected());
            {
                let mut settings = state.settings.borrow_mut();
                settings.color_scheme = scheme;
                let _ = settings.save();
            }
            design::apply_color_scheme(scheme);
        });
    }
    appearance.add(&theme_row);
    page.add(&appearance);

    // --- Discovery ---------------------------------------------------------
    let discovery = adw::PreferencesGroup::builder()
        .title(i18n::settings_discovery_title(lang))
        .description(i18n::settings_discovery_desc(lang))
        .build();

    let verify_row = adw::SwitchRow::builder()
        .title(i18n::settings_verify_start_title(lang))
        .subtitle(i18n::settings_verify_start_sub(lang))
        .active(state.settings.borrow().verify_on_start)
        .build();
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
        .title(i18n::settings_show_paths_title(lang))
        .subtitle(i18n::settings_show_paths_sub(lang))
        .active(state.settings.borrow().show_paths)
        .build();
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
        .title(i18n::settings_rescan_title(lang))
        .subtitle(i18n::settings_rescan_sub(lang))
        .build();
    rescan_row.set_activatable(false);
    let rescan = gtk::Button::with_label(i18n::btn_scan_now(lang));
    rescan.set_valign(gtk::Align::Center);
    {
        let state = state.clone();
        rescan.connect_clicked(move |_| state.send(Command::Scan));
    }
    rescan_row.add_suffix(&rescan);
    discovery.add(&rescan_row);
    page.add(&discovery);

    // --- System Tray & Autostart -------------------------------------------
    let tray_group = adw::PreferencesGroup::builder()
        .title(escape(i18n::settings_tray_title(lang)))
        .build();

    let min_tray_row = adw::SwitchRow::builder()
        .title(i18n::settings_minimize_tray_title(lang))
        .subtitle(i18n::settings_minimize_tray_sub(lang))
        .active(state.settings.borrow().minimize_to_tray)
        .build();
    {
        let settings = state.settings();
        min_tray_row.connect_active_notify(move |row| {
            let mut settings = settings.borrow_mut();
            settings.minimize_to_tray = row.is_active();
            let _ = settings.save();
        });
    }
    tray_group.add(&min_tray_row);

    let start_min_row = adw::SwitchRow::builder()
        .title(i18n::settings_start_minimized_title(lang))
        .subtitle(i18n::settings_start_minimized_sub(lang))
        .active(state.settings.borrow().start_minimized)
        .build();
    {
        let settings = state.settings();
        start_min_row.connect_active_notify(move |row| {
            let mut settings = settings.borrow_mut();
            settings.start_minimized = row.is_active();
            let _ = settings.save();
            let _ = settings.sync_autostart();
        });
    }
    tray_group.add(&start_min_row);

    let autostart_row = adw::SwitchRow::builder()
        .title(i18n::settings_autostart_title(lang))
        .subtitle(i18n::settings_autostart_sub(lang))
        .active(state.settings.borrow().autostart)
        .build();
    {
        let settings = state.settings();
        autostart_row.connect_active_notify(move |row| {
            let mut settings = settings.borrow_mut();
            settings.autostart = row.is_active();
            let _ = settings.save();
            let _ = settings.sync_autostart();
        });
    }
    tray_group.add(&autostart_row);
    page.add(&tray_group);

    // --- Privacy -----------------------------------------------------------
    let privacy = adw::PreferencesGroup::builder()
        .title(escape(i18n::settings_privacy_title(lang)))
        .build();
    privacy.add(&info_row(
        i18n::settings_privacy_mem_title(lang),
        i18n::settings_privacy_mem_sub(lang),
    ));
    privacy.add(&info_row(
        i18n::settings_privacy_risk_title(lang),
        i18n::settings_privacy_risk_sub(lang),
    ));
    page.add(&privacy);

    // --- About -------------------------------------------------------------
    let about_group = adw::PreferencesGroup::builder()
        .title(escape(i18n::settings_about_title(lang)))
        .build();
    let about_row = adw::ActionRow::builder()
        .title(escape(i18n::settings_version_title(lang)))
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
