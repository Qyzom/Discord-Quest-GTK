//! Preferences page: Appearance & Language, Automation, Anti-Fraud & Spoofing,
//! Discovery, System Tray & Autostart, and inline About rows.

use std::rc::Rc;

use adw::prelude::*;

use crate::core::config::ColorScheme;
use crate::core::i18n::{self, Lang};
use crate::ui::{accounts, design, escape, Command, State};

const REPO_URL: &str = "https://github.com/Qyzom/Discord-Quest-GTK";
const ISSUES_URL: &str = "https://github.com/Qyzom/Discord-Quest-GTK/issues";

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

    // --- Automation --------------------------------------------------------
    let automation = adw::PreferencesGroup::builder()
        .title(escape(i18n::quests_controls_title(lang)))
        .description(escape(i18n::quests_controls_desc(lang)))
        .build();

    let auto_row = adw::SwitchRow::builder()
        .title(i18n::switch_auto_title(lang))
        .subtitle(i18n::switch_auto_sub(lang))
        .active(state.settings.borrow().auto_complete)
        .build();
    {
        let settings = state.settings();
        auto_row.connect_active_notify(move |row| {
            let mut settings = settings.borrow_mut();
            settings.auto_complete = row.is_active();
            let _ = settings.save();
        });
    }
    automation.add(&auto_row);

    let claim_row = adw::SwitchRow::builder()
        .title(i18n::switch_claim_title(lang))
        .subtitle(i18n::switch_claim_sub(lang))
        .active(state.settings.borrow().claim_rewards)
        .build();
    {
        let settings = state.settings();
        claim_row.connect_active_notify(move |row| {
            let mut settings = settings.borrow_mut();
            settings.claim_rewards = row.is_active();
            let _ = settings.save();
        });
    }
    automation.add(&claim_row);
    page.add(&automation);

    // --- Anti-Fraud & Spoofing ---------------------------------------------
    let antifraud = adw::PreferencesGroup::builder()
        .title(escape(i18n::settings_antifraud_title(lang)))
        .build();

    let pacing_row = adw::SwitchRow::builder()
        .title(i18n::switch_pacing_title(lang))
        .subtitle(i18n::switch_pacing_sub(lang))
        .active(state.settings.borrow().realistic_pacing)
        .build();
    {
        let settings = state.settings();
        pacing_row.connect_active_notify(move |row| {
            let mut settings = settings.borrow_mut();
            settings.realistic_pacing = row.is_active();
            let _ = settings.save();
        });
    }
    antifraud.add(&pacing_row);

    let suspension_row = adw::SwitchRow::builder()
        .title(i18n::settings_respect_suspension_title(lang))
        .subtitle(i18n::settings_respect_suspension_sub(lang))
        .active(state.settings.borrow().respect_suspension)
        .build();
    {
        let settings = state.settings();
        suspension_row.connect_active_notify(move |row| {
            let mut settings = settings.borrow_mut();
            settings.respect_suspension = row.is_active();
            let _ = settings.save();
        });
    }
    antifraud.add(&suspension_row);

    let spoof_row = adw::ActionRow::builder()
        .title(escape(i18n::settings_spoof_headers_title(lang)))
        .subtitle(escape(i18n::settings_spoof_headers_sub(lang)))
        .build();
    spoof_row.set_activatable(false);
    antifraud.add(&spoof_row);
    page.add(&antifraud);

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
        rescan.connect_clicked(move |btn| {
            btn.set_sensitive(false);
            state.show_toast(i18n::toast_scan_started(state.lang()));
            state.send(Command::Scan);
        });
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

    // --- About (inline rows, no modal dialog) ------------------------------
    let about_group = adw::PreferencesGroup::builder()
        .title(escape(i18n::settings_about_title(lang)))
        .build();

    let version_row = adw::ActionRow::builder()
        .title(escape(i18n::settings_version_title(lang)))
        .subtitle(escape(&format!("QQuests {} · MIT", env!("CARGO_PKG_VERSION"))))
        .build();
    version_row.add_prefix(&gtk::Image::from_icon_name("help-about-symbolic"));
    version_row.set_activatable(false);
    let check_updates = gtk::Button::with_label(i18n::settings_check_updates(lang));
    check_updates.set_valign(gtk::Align::Center);
    {
        let state = state.clone();
        check_updates.connect_clicked(move |_| {
            state.show_toast(i18n::toast_up_to_date(state.lang()));
        });
    }
    version_row.add_suffix(&check_updates);
    about_group.add(&version_row);

    let repo_row = adw::ActionRow::builder()
        .title(escape(i18n::settings_website(lang)))
        .subtitle(escape(REPO_URL))
        .build();
    repo_row.add_prefix(&gtk::Image::from_icon_name("web-browser-symbolic"));
    repo_row.add_suffix(&gtk::Image::from_icon_name("adw-external-link-symbolic"));
    repo_row.set_activatable(true);
    {
        let window = state.window.clone();
        repo_row.connect_activated(move |_| {
            let launcher = gtk::UriLauncher::new(REPO_URL);
            launcher.launch(Some(&window), gtk::gio::Cancellable::NONE, |_| {});
        });
    }
    about_group.add(&repo_row);

    let issue_row = adw::ActionRow::builder()
        .title(escape(i18n::settings_report_issue(lang)))
        .subtitle(escape(ISSUES_URL))
        .build();
    issue_row.add_prefix(&gtk::Image::from_icon_name("dialog-warning-symbolic"));
    issue_row.add_suffix(&gtk::Image::from_icon_name("adw-external-link-symbolic"));
    issue_row.set_activatable(true);
    {
        let window = state.window.clone();
        issue_row.connect_activated(move |_| {
            let launcher = gtk::UriLauncher::new(ISSUES_URL);
            launcher.launch(Some(&window), gtk::gio::Cancellable::NONE, |_| {});
        });
    }
    about_group.add(&issue_row);

    page.add(&about_group);
}
