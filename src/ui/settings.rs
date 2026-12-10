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

    let save_tokens_row = adw::SwitchRow::builder()
        .title(i18n::settings_save_tokens_title(lang))
        .subtitle(i18n::settings_save_tokens_sub(lang))
        .active(state.settings.borrow().remember_accounts)
        .build();
    {
        let settings = state.settings();
        save_tokens_row.connect_active_notify(move |row| {
            let active = row.is_active();
            let mut settings = settings.borrow_mut();
            settings.remember_accounts = active;
            let _ = settings.save();
            if !active {
                crate::core::vault::clear_tokens();
            }
        });
    }
    automation.add(&save_tokens_row);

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

    let poll_options = [0u32, 15, 30, 60];
    let poll_labels = [
        i18n::settings_autopoll_off(lang).to_string(),
        "15 min".to_string(),
        "30 min".to_string(),
        "60 min".to_string(),
    ];
    let poll_refs: Vec<&str> = poll_labels.iter().map(|s| s.as_str()).collect();
    let poll_model = gtk::StringList::new(&poll_refs);
    let current_poll = state.settings.borrow().auto_poll_minutes;
    let poll_idx = poll_options
        .iter()
        .position(|&m| m == current_poll)
        .unwrap_or(0) as u32;
    let poll_row = adw::ComboRow::builder()
        .title(i18n::settings_autopoll_title(lang))
        .model(&poll_model)
        .selected(poll_idx)
        .build();
    {
        let settings = state.settings();
        poll_row.connect_selected_notify(move |row| {
            let mins = poll_options
                .get(row.selected() as usize)
                .copied()
                .unwrap_or(0);
            let mut settings = settings.borrow_mut();
            settings.auto_poll_minutes = mins;
            let _ = settings.save();
        });
    }
    automation.add(&poll_row);
    page.add(&automation);

    // --- Quest Types -------------------------------------------------------
    let quest_types = adw::PreferencesGroup::builder()
        .title(escape(i18n::settings_quest_types_title(lang)))
        .build();

    let desktop_row = adw::SwitchRow::builder()
        .title(i18n::settings_type_desktop(lang))
        .active(state.settings.borrow().run_desktop)
        .build();
    {
        let settings = state.settings();
        desktop_row.connect_active_notify(move |row| {
            let mut s = settings.borrow_mut();
            s.run_desktop = row.is_active();
            let _ = s.save();
        });
    }
    quest_types.add(&desktop_row);

    let video_row = adw::SwitchRow::builder()
        .title(i18n::settings_type_video(lang))
        .active(state.settings.borrow().run_video)
        .build();
    {
        let settings = state.settings();
        video_row.connect_active_notify(move |row| {
            let mut s = settings.borrow_mut();
            s.run_video = row.is_active();
            let _ = s.save();
        });
    }
    quest_types.add(&video_row);

    let activity_row = adw::SwitchRow::builder()
        .title(i18n::settings_type_activity(lang))
        .active(state.settings.borrow().run_activity)
        .build();
    {
        let settings = state.settings();
        activity_row.connect_active_notify(move |row| {
            let mut s = settings.borrow_mut();
            s.run_activity = row.is_active();
            let _ = s.save();
        });
    }
    quest_types.add(&activity_row);

    let only_orbs_row = adw::SwitchRow::builder()
        .title(i18n::settings_only_orbs(lang))
        .active(state.settings.borrow().only_orbs)
        .build();
    {
        let settings = state.settings();
        only_orbs_row.connect_active_notify(move |row| {
            let mut s = settings.borrow_mut();
            s.only_orbs = row.is_active();
            let _ = s.save();
        });
    }
    quest_types.add(&only_orbs_row);
    page.add(&quest_types);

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

    let hb_min_row = spin_row(
        i18n::settings_hb_min(lang),
        state.settings.borrow().heartbeat_min_s as f64,
        10.0,
        120.0,
        1.0,
    );
    let hb_max_row = spin_row(
        i18n::settings_hb_max(lang),
        state.settings.borrow().heartbeat_max_s as f64,
        10.0,
        180.0,
        1.0,
    );
    {
        let settings = state.settings();
        let hb_max = hb_max_row.clone();
        hb_min_row.connect_value_notify(move |row| {
            let val = row.value() as u64;
            if hb_max.value() < val as f64 {
                hb_max.set_value(val as f64);
            }
            let mut s = settings.borrow_mut();
            s.heartbeat_min_s = val;
            s.heartbeat_max_s = s.heartbeat_max_s.max(val);
            let _ = s.save();
        });
    }
    antifraud.add(&hb_min_row);
    {
        let settings = state.settings();
        let hb_min = hb_min_row.clone();
        hb_max_row.connect_value_notify(move |row| {
            let val = row.value() as u64;
            if hb_min.value() > val as f64 {
                hb_min.set_value(val as f64);
            }
            let mut s = settings.borrow_mut();
            s.heartbeat_max_s = val;
            s.heartbeat_min_s = s.heartbeat_min_s.min(val);
            let _ = s.save();
        });
    }
    antifraud.add(&hb_max_row);

    let gap_min_row = spin_row(
        i18n::settings_gap_min(lang),
        state.settings.borrow().between_min_s as f64,
        0.0,
        900.0,
        5.0,
    );
    let gap_max_row = spin_row(
        i18n::settings_gap_max(lang),
        state.settings.borrow().between_max_s as f64,
        0.0,
        1800.0,
        5.0,
    );
    {
        let settings = state.settings();
        let gap_max = gap_max_row.clone();
        gap_min_row.connect_value_notify(move |row| {
            let val = row.value() as u64;
            if gap_max.value() < val as f64 {
                gap_max.set_value(val as f64);
            }
            let mut s = settings.borrow_mut();
            s.between_min_s = val;
            s.between_max_s = s.between_max_s.max(val);
            let _ = s.save();
        });
    }
    antifraud.add(&gap_min_row);
    {
        let settings = state.settings();
        let gap_min = gap_min_row.clone();
        gap_max_row.connect_value_notify(move |row| {
            let val = row.value() as u64;
            if gap_min.value() > val as f64 {
                gap_min.set_value(val as f64);
            }
            let mut s = settings.borrow_mut();
            s.between_max_s = val;
            s.between_min_s = s.between_min_s.min(val);
            let _ = s.save();
        });
    }
    antifraud.add(&gap_max_row);

    let warmup_row = spin_row(
        i18n::settings_warmup_max(lang),
        state.settings.borrow().warmup_max_s as f64,
        0.0,
        300.0,
        1.0,
    );
    {
        let settings = state.settings();
        warmup_row.connect_value_notify(move |row| {
            let mut s = settings.borrow_mut();
            s.warmup_max_s = row.value() as u64;
            let _ = s.save();
        });
    }
    antifraud.add(&warmup_row);

    let session_break_row = spin_row(
        i18n::settings_session_break_after(lang),
        state.settings.borrow().session_break_after as f64,
        0.0,
        20.0,
        1.0,
    );
    {
        let settings = state.settings();
        session_break_row.connect_value_notify(move |row| {
            let mut s = settings.borrow_mut();
            s.session_break_after = row.value() as u32;
            let _ = s.save();
        });
    }
    antifraud.add(&session_break_row);

    let daily_limit_row = spin_row(
        i18n::settings_daily_limit(lang),
        state.settings.borrow().max_quests_per_day as f64,
        0.0,
        50.0,
        1.0,
    );
    {
        let settings = state.settings();
        daily_limit_row.connect_value_notify(move |row| {
            let mut s = settings.borrow_mut();
            s.max_quests_per_day = row.value() as u32;
            let _ = s.save();
        });
    }
    antifraud.add(&daily_limit_row);

    let daily_jitter_row = spin_row(
        i18n::settings_daily_jitter(lang),
        state.settings.borrow().daily_limit_jitter as f64,
        0.0,
        10.0,
        1.0,
    );
    {
        let settings = state.settings();
        daily_jitter_row.connect_value_notify(move |row| {
            let mut s = settings.borrow_mut();
            s.daily_limit_jitter = row.value() as u32;
            let _ = s.save();
        });
    }
    antifraud.add(&daily_jitter_row);

    let active_hours_row = adw::SwitchRow::builder()
        .title(i18n::settings_active_hours_title(lang))
        .subtitle(i18n::settings_active_hours_sub(lang))
        .active(state.settings.borrow().active_hours_enabled)
        .build();
    {
        let settings = state.settings();
        active_hours_row.connect_active_notify(move |row| {
            let mut s = settings.borrow_mut();
            s.active_hours_enabled = row.is_active();
            let _ = s.save();
        });
    }
    antifraud.add(&active_hours_row);

    let active_start_row = spin_row(
        i18n::settings_active_start(lang),
        state.settings.borrow().active_start_hour as f64,
        0.0,
        23.0,
        1.0,
    );
    {
        let settings = state.settings();
        active_start_row.connect_value_notify(move |row| {
            let mut s = settings.borrow_mut();
            s.active_start_hour = row.value() as u8;
            let _ = s.save();
        });
    }
    antifraud.add(&active_start_row);

    let active_end_row = spin_row(
        i18n::settings_active_end(lang),
        state.settings.borrow().active_end_hour as f64,
        0.0,
        23.0,
        1.0,
    );
    {
        let settings = state.settings();
        active_end_row.connect_value_notify(move |row| {
            let mut s = settings.borrow_mut();
            s.active_end_hour = row.value() as u8;
            let _ = s.save();
        });
    }
    antifraud.add(&active_end_row);

    let active_jitter_row = spin_row(
        i18n::settings_active_jitter(lang),
        state.settings.borrow().active_window_jitter_min as f64,
        0.0,
        120.0,
        5.0,
    );
    {
        let settings = state.settings();
        active_jitter_row.connect_value_notify(move |row| {
            let mut s = settings.borrow_mut();
            s.active_window_jitter_min = row.value() as u32;
            let _ = s.save();
        });
    }
    antifraud.add(&active_jitter_row);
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
        .subtitle(escape(&format!(
            "QQuests {} · MIT",
            env!("CARGO_PKG_VERSION")
        )))
        .build();
    version_row.add_prefix(&gtk::Image::from_icon_name("help-about-symbolic"));
    version_row.set_activatable(false);
    let check_updates = gtk::Button::with_label(i18n::settings_check_updates(lang));
    check_updates.set_valign(gtk::Align::Center);
    {
        let event_tx = state.event_tx.clone();
        check_updates.connect_clicked(move |_| {
            let tx = event_tx.clone();
            std::thread::spawn(move || {
                let res = (|| -> Result<Option<String>, String> {
                    let client = reqwest::blocking::Client::builder()
                        .user_agent(concat!("discord-quest-gtk/", env!("CARGO_PKG_VERSION")))
                        .timeout(std::time::Duration::from_secs(8))
                        .build()
                        .map_err(|e| e.to_string())?;
                    let resp = client
                        .get("https://api.github.com/repos/Qyzom/Discord-Quest-GTK/releases/latest")
                        .send()
                        .map_err(|e| e.to_string())?;
                    if resp.status() == reqwest::StatusCode::NOT_FOUND {
                        return Ok(None);
                    }
                    let json: serde_json::Value = resp.json().map_err(|e| e.to_string())?;
                    let tag = json["tag_name"].as_str().unwrap_or("").trim();
                    let latest = tag.trim_start_matches('v');
                    let current = env!("CARGO_PKG_VERSION");
                    if !latest.is_empty() && latest != current {
                        Ok(Some(tag.to_string()))
                    } else {
                        Ok(None)
                    }
                })();
                let _ = tx.send(crate::ui::Event::UpdateChecked(res));
            });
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

fn spin_row(title: &str, value: f64, min: f64, max: f64, step: f64) -> adw::SpinRow {
    let adj = gtk::Adjustment::new(value.clamp(min, max), min, max, step, step * 5.0, 0.0);
    adw::SpinRow::builder()
        .title(escape(title))
        .adjustment(&adj)
        .digits(0)
        .build()
}
