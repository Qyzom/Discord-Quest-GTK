//! GTK4 / Libadwaita shell following GNOME Human Interface Guidelines.
//!
//! Threading contract: the window, the widgets and every discovered token live
//! on the GTK main thread. A single worker thread owns the IO (LevelDB scan,
//! `GET /users/@me` and `GET /quests/@me`) and answers with [`Event`]s, drained
//! by a short GLib timer. No network call or filesystem walk ever touches the UI thread.

pub(crate) mod accounts;
pub(crate) mod design;
pub(crate) mod log;
pub(crate) mod quests;
pub(crate) mod settings;
pub(crate) mod shell;
pub(crate) mod tray;

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::Duration;

use adw::prelude::*;

use crate::core::api::{ApiError, Identity};
use crate::core::config::Settings;
use crate::core::engine::{self, EngineEvent, Pacing, QuestState, QuestView, RunConfig};
use crate::core::i18n::{self, Lang};
use crate::core::log::LogEntry;
use crate::core::token::{self, Account, ClientScan, SecretToken, Verification};
use crate::core::vault::{self, StoredToken};

const APP_ID: &str = "io.github.qyzom.DiscordQuestGtk";
const APP_ICON_SVG: &[u8] = include_bytes!("../../assets/icons/discord-quest-gtk.svg");

fn install_app_icon() {
    let data_home = std::env::var_os("XDG_DATA_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| crate::core::config::home_dir().join(".local/share"));
    let icon_dir = data_home.join("icons/hicolor/scalable/apps");
    if std::fs::create_dir_all(&icon_dir).is_ok() {
        let icon_path = icon_dir.join(format!("{APP_ID}.svg"));
        let _ = std::fs::write(icon_path, APP_ICON_SVG);
    }
    if let Some(display) = gtk::gdk::Display::default() {
        let theme = gtk::IconTheme::for_display(&display);
        theme.add_search_path(data_home.join("icons"));
    }
}

/// Adwaita parses row titles and subtitles as Pango markup; anything that can
/// contain a username, a path or a `<` has to be escaped before it gets there.
pub(crate) fn escape(text: &str) -> String {
    glib::markup_escape_text(text).to_string()
}

pub fn run() {
    glib::set_application_name("QQuests");
    let app = adw::Application::builder().application_id(APP_ID).build();
    app.connect_startup(|_| {
        let _ = adw::init();
        install_app_icon();
        gtk::Window::set_default_icon_name(APP_ID);
    });
    app.connect_activate(build);
    app.run_with_args::<&str>(&[]);
}

pub(crate) struct VerifyJob {
    key: String,
    token: SecretToken,
    fallbacks: Vec<SecretToken>,
}

pub(crate) struct FetchJob {
    key: String,
    name: String,
    token: SecretToken,
}

pub(crate) enum Command {
    Scan,
    Verify(Vec<VerifyJob>),
    FetchQuests(Vec<FetchJob>),
    StartQuests(Box<RunConfig>),
    ClaimQuest {
        account_key: String,
        token: SecretToken,
        quest_id: String,
        display_name: String,
    },
}

pub enum Event {
    ScanDone(Box<token::ScanReport>),
    Verified {
        key: String,
        working_token: Option<SecretToken>,
        avatar: Option<Vec<u8>>,
        result: Result<Identity, ApiError>,
    },
    VerifyDone,
    QuestsFetched {
        account_key: String,
        name: String,
        result: Result<Vec<QuestView>, ApiError>,
    },
    FetchDone,
    Engine(EngineEvent),
    Tray(tray::TrayAction),
    UpdateChecked(Result<Option<String>, String>),
}

pub struct State {
    window: adw::ApplicationWindow,
    toast_overlay: adw::ToastOverlay,
    stack: adw::ViewStack,
    quests_page_tab: adw::ViewStackPage,
    accounts_page_tab: adw::ViewStackPage,
    log_page_tab: adw::ViewStackPage,
    settings_page_tab: adw::ViewStackPage,
    quests_controls_box: gtk::Box,
    quests_box: gtk::Box,
    quests_empty: adw::StatusPage,
    quests_load_button: gtk::Button,
    accounts_box: gtk::Box,
    clients_box: gtk::Box,
    empty: adw::StatusPage,
    empty_button: gtk::Button,
    check_updates_button: gtk::Button,
    settings_host: gtk::Box,
    tab_buttons: [gtk::ToggleButton; 4],
    spinner: gtk::Spinner,
    status_label: gtk::Label,
    refresh: gtk::Button,
    log_panel: log::LogPanel,
    settings: Rc<RefCell<Settings>>,
    accounts: RefCell<Vec<Account>>,
    avatars: RefCell<HashMap<String, Vec<u8>>>,
    clients: RefCell<Vec<ClientScan>>,
    quests: RefCell<Vec<quests::AccountQuests>>,
    quest_rows: quests::RowMap,
    quest_filter: Cell<quests::QuestFilter>,
    selected_account: RefCell<Option<String>>,
    runs: RefCell<HashMap<String, Arc<AtomicBool>>>,
    account_blocks: RefCell<HashMap<String, String>>,
    profiles_checked: Cell<usize>,
    busy: Cell<bool>,
    verify_total: Cell<usize>,
    verify_done: Cell<usize>,
    /// Dev/QA hook: `DQGTK_SNAPSHOT=/path.png` renders the window and quits.
    snapshot_path: Option<PathBuf>,
    snapshot_done: Cell<bool>,
    tx: Sender<Command>,
    event_tx: Sender<Event>,
    tray_handle: RefCell<Option<ksni::Handle<tray::QuestTray>>>,
}

fn build(app: &adw::Application) {
    let settings = Settings::load();
    design::apply_color_scheme(settings.color_scheme);
    let lang = settings.language;

    let (command_tx, command_rx) = channel();
    let (event_tx, event_rx) = channel();
    let event_tx_tray = event_tx.clone();
    spawn_worker(command_rx, event_tx.clone());

    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title(i18n::app_title(lang))
        .default_width(920)
        .default_height(680)
        .build();

    let stack = adw::ViewStack::new();

    // --- quests page -------------------------------------------------------
    let (quests_page, quests_content) = design::page_container();
    let quests_controls_box = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .build();

    let quests_empty = adw::StatusPage::builder()
        .icon_name("starred-symbolic")
        .title(i18n::quests_empty_title(lang))
        .description(i18n::quests_empty_desc(lang))
        .build();
    let quests_load_button = gtk::Button::builder()
        .label(i18n::btn_load_quests(lang))
        .halign(gtk::Align::Center)
        .build();
    quests_load_button.add_css_class("pill");
    quests_load_button.add_css_class("suggested-action");
    quests_empty.set_child(Some(&quests_load_button));

    let quests_box = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(design::SPACE_LG)
        .build();

    quests_content.append(&quests_controls_box);
    quests_content.append(&quests_empty);
    quests_content.append(&quests_box);
    let quests_page_tab = stack.add_titled(&quests_page, Some("quests"), i18n::tab_quests(lang));

    // --- accounts page -----------------------------------------------------
    let (accounts_page, accounts_content) = design::page_container();
    let empty = adw::StatusPage::builder()
        .icon_name("system-users-symbolic")
        .title(i18n::accounts_empty_title(lang))
        .description(i18n::accounts_empty_desc(lang))
        .build();
    let empty_button = gtk::Button::builder()
        .label(i18n::btn_rescan(lang))
        .halign(gtk::Align::Center)
        .build();
    empty_button.add_css_class("pill");
    empty.set_child(Some(&empty_button));

    let check_updates_button = gtk::Button::with_label(i18n::settings_check_updates(lang));
    check_updates_button.set_valign(gtk::Align::Center);

    let accounts_box = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(design::SPACE_MD)
        .build();
    let clients_box = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(design::SPACE_MD)
        .build();

    accounts_content.append(&empty);
    accounts_content.append(&accounts_box);
    accounts_content.append(&clients_box);
    let accounts_page_tab =
        stack.add_titled(&accounts_page, Some("accounts"), i18n::tab_accounts(lang));

    // --- log page ----------------------------------------------------------
    let settings_rc = Rc::new(RefCell::new(settings));
    let log_panel = {
        let settings_ref = settings_rc.clone();
        log::LogPanel::new(lang, settings_rc.borrow().log_limit, move |limit| {
            let mut s = settings_ref.borrow_mut();
            s.log_limit = limit;
            let _ = s.save();
        })
    };
    let log_page_tab = stack.add_titled(&log_panel.container, Some("log"), i18n::tab_log(lang));

    // --- settings page -----------------------------------------------------
    let settings_host = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .vexpand(true)
        .build();
    let settings_page_tab =
        stack.add_titled(&settings_host, Some("settings"), i18n::tab_settings(lang));

    let toast_overlay = adw::ToastOverlay::new();
    toast_overlay.set_child(Some(&stack));

    let tab_quests_btn = gtk::ToggleButton::with_label(i18n::tab_quests(lang));
    let tab_accounts_btn = gtk::ToggleButton::with_label(i18n::tab_accounts(lang));
    let tab_log_btn = gtk::ToggleButton::with_label(i18n::tab_log(lang));
    let tab_settings_btn = gtk::ToggleButton::with_label(i18n::tab_settings(lang));

    // --- state -------------------------------------------------------------
    let state = Rc::new(State {
        window: window.clone(),
        toast_overlay: toast_overlay.clone(),
        stack: stack.clone(),
        quests_page_tab,
        accounts_page_tab,
        log_page_tab,
        settings_page_tab,
        quests_controls_box,
        quests_box,
        quests_empty,
        quests_load_button: quests_load_button.clone(),
        accounts_box,
        clients_box,
        empty,
        empty_button: empty_button.clone(),
        check_updates_button,
        settings_host,
        tab_buttons: [
            tab_quests_btn.clone(),
            tab_accounts_btn.clone(),
            tab_log_btn.clone(),
            tab_settings_btn.clone(),
        ],
        spinner: gtk::Spinner::new(),
        status_label: gtk::Label::new(Some(i18n::status_ready(lang))),
        refresh: gtk::Button::from_icon_name("view-refresh-symbolic"),
        log_panel,
        settings: settings_rc,
        accounts: RefCell::new(Vec::new()),
        avatars: RefCell::new(HashMap::new()),
        clients: RefCell::new(Vec::new()),
        quests: RefCell::new(Vec::new()),
        quest_rows: RefCell::new(HashMap::new()),
        quest_filter: Cell::new(quests::QuestFilter::All),
        selected_account: RefCell::new(None),
        runs: RefCell::new(HashMap::new()),
        account_blocks: RefCell::new(HashMap::new()),
        profiles_checked: Cell::new(0),
        busy: Cell::new(false),
        verify_total: Cell::new(0),
        verify_done: Cell::new(0),
        snapshot_path: std::env::var_os("DQGTK_SNAPSHOT").map(PathBuf::from),
        snapshot_done: Cell::new(false),
        tx: command_tx,
        event_tx: event_tx.clone(),
        tray_handle: RefCell::new(None),
    });

    build_quests_controls(&state);
    rebuild_settings_page(&state);

    if let Some(page) = std::env::var_os("DQGTK_PAGE").and_then(|page| page.into_string().ok()) {
        state.stack.set_visible_child_name(&page);
    }

    // --- shell -------------------------------------------------------------
    // Text-only tab bar (AdwViewSwitcher always renders a missing-icon box
    // when icon-name is unset, so we use linked ToggleButtons bound to stack).
    let tab_bar = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(4)
        .build();

    tab_accounts_btn.set_group(Some(&tab_quests_btn));
    tab_log_btn.set_group(Some(&tab_quests_btn));
    tab_settings_btn.set_group(Some(&tab_quests_btn));
    tab_quests_btn.set_active(true);

    for (btn, name) in [
        (&tab_quests_btn, "quests"),
        (&tab_accounts_btn, "accounts"),
        (&tab_log_btn, "log"),
        (&tab_settings_btn, "settings"),
    ] {
        btn.add_css_class("flat");
        tab_bar.append(btn);
        let stack_ref = state.stack.clone();
        let page_name = name.to_string();
        btn.connect_toggled(move |b| {
            if b.is_active() {
                stack_ref.set_visible_child_name(&page_name);
            }
        });
    }

    if let Some(page) = std::env::var_os("DQGTK_PAGE").and_then(|page| page.into_string().ok()) {
        match page.as_str() {
            "accounts" => tab_accounts_btn.set_active(true),
            "log" => tab_log_btn.set_active(true),
            "settings" => tab_settings_btn.set_active(true),
            _ => tab_quests_btn.set_active(true),
        }
    }

    let toolbar = shell::build_toolbar(
        &tab_bar,
        &state.refresh,
        &state.status_label,
        &state.spinner,
        lang,
        &toast_overlay,
    );
    window.set_content(Some(&toolbar));

    connect_controls(&state, &empty_button, &quests_load_button);

    *state.tray_handle.borrow_mut() = tray::spawn(lang, event_tx_tray);
    {
        let state = state.clone();
        window.connect_close_request(move |win| {
            if state.settings.borrow().minimize_to_tray {
                win.set_visible(false);
                glib::Propagation::Stop
            } else {
                glib::Propagation::Proceed
            }
        });
    }

    let start_hidden = (state.settings.borrow().start_minimized
        || std::env::args().any(|arg| arg == "--minimized"))
        && state.snapshot_path.is_none();
    if !start_hidden {
        window.present();
    }

    pump(state.clone(), event_rx);
    start_autopoll(state.clone());
    glib::idle_add_local_once(move || state.scan());
}

fn start_autopoll(state: Rc<State>) {
    let elapsed_mins = Rc::new(Cell::new(0u32));
    let target_mins = Rc::new(Cell::new(0u32));
    glib::timeout_add_local(Duration::from_secs(60), move || {
        let interval = state.settings.borrow().auto_poll_minutes;
        if interval == 0 {
            elapsed_mins.set(0);
            target_mins.set(0);
            return glib::ControlFlow::Continue;
        }
        if target_mins.get() == 0 {
            let jittered = if state.settings.borrow().realistic_pacing && interval >= 4 {
                let mut seed = [0u8; 4];
                let _ = getrandom::getrandom(&mut seed);
                let span = (interval / 2).max(1);
                let offset = (u32::from_le_bytes(seed) % (span * 2 + 1)) as i32 - span as i32;
                (interval as i32 + offset).max(2) as u32
            } else {
                interval
            };
            target_mins.set(jittered);
        }
        let next = elapsed_mins.get().saturating_add(1);
        if next >= target_mins.get() {
            elapsed_mins.set(0);
            target_mins.set(0);
            if !state.busy.get() && state.runs.borrow().is_empty() {
                if state.settings.borrow().auto_complete {
                    state.start_quests(None, None, false);
                } else {
                    state.fetch_quests(None);
                }
            }
        } else {
            elapsed_mins.set(next);
        }
        glib::ControlFlow::Continue
    });
}

fn build_quests_controls(state: &Rc<State>) {
    design::clear_box(&state.quests_controls_box);
    let lang = state.lang();

    let controls = adw::PreferencesGroup::new();

    let quests_list = state.quests.borrow();
    if quests_list.len() > 1 {
        let mut labels = Vec::with_capacity(quests_list.len());
        let mut keys = Vec::with_capacity(quests_list.len());
        for acc in quests_list.iter() {
            labels.push(acc.name.clone());
            keys.push(acc.key.clone());
        }
        let current_key = state.selected_account.borrow().clone();
        let selected_idx = keys
            .iter()
            .position(|k| Some(k) == current_key.as_ref())
            .unwrap_or(0);
        if current_key.as_ref() != keys.get(selected_idx) {
            *state.selected_account.borrow_mut() = keys.get(selected_idx).cloned();
        }
        let str_refs: Vec<&str> = labels.iter().map(|s| s.as_str()).collect();
        let acc_model = gtk::StringList::new(&str_refs);
        let acc_row = adw::ComboRow::builder()
            .title(i18n::account_label(lang))
            .model(&acc_model)
            .selected(selected_idx as u32)
            .build();
        {
            let state = state.clone();
            acc_row.connect_selected_notify(move |row| {
                let idx = row.selected() as usize;
                if let Some(key) = keys.get(idx).cloned() {
                    *state.selected_account.borrow_mut() = Some(key);
                    quests::render(&state);
                }
            });
        }
        controls.add(&acc_row);
    } else {
        *state.selected_account.borrow_mut() = quests_list.first().map(|a| a.key.clone());
    }
    drop(quests_list);

    let filter_model = gtk::StringList::new(&[
        i18n::filter_all(lang),
        i18n::filter_available(lang),
        i18n::filter_completed(lang),
    ]);
    let filter_index = match state.quest_filter.get() {
        quests::QuestFilter::All => 0,
        quests::QuestFilter::Available => 1,
        quests::QuestFilter::Completed => 2,
    };
    let filter_row = adw::ComboRow::builder()
        .title(i18n::filter_title(lang))
        .model(&filter_model)
        .selected(filter_index)
        .build();
    {
        let state = state.clone();
        filter_row.connect_selected_notify(move |row| {
            state
                .quest_filter
                .set(quests::QuestFilter::from_index(row.selected()));
            quests::render(&state);
        });
    }
    controls.add(&filter_row);

    let reload_row = adw::ActionRow::builder()
        .title(i18n::refresh_quests_title(lang))
        .subtitle(i18n::refresh_quests_sub(lang))
        .build();
    reload_row.set_activatable(false);
    let reload_button = gtk::Button::with_label(i18n::btn_refresh(lang));
    reload_button.set_valign(gtk::Align::Center);
    state.bind_busy_button(&reload_button);
    {
        let state = state.clone();
        reload_button.connect_clicked(move |_| state.fetch_quests(None));
    }
    reload_row.add_suffix(&reload_button);
    controls.add(&reload_row);

    state.quests_controls_box.append(&controls);
}

fn rebuild_settings_page(state: &Rc<State>) {
    design::clear_box(&state.settings_host);
    state
        .check_updates_button
        .set_label(i18n::settings_check_updates(state.lang()));
    if let Some(parent) = state.check_updates_button.parent() {
        if let Some(row) = parent.downcast_ref::<adw::ActionRow>() {
            row.remove(&state.check_updates_button);
        }
    }
    let page = settings::build(state);
    page.set_vexpand(true);
    state.settings_host.append(&page);
}

fn rebuild_settings_page_update_button(state: &State, sensitive: bool) {
    state.check_updates_button.set_sensitive(sensitive);
}

fn connect_controls(
    state: &Rc<State>,
    empty_button: &gtk::Button,
    quests_load_button: &gtk::Button,
) {
    state.bind_busy_button(empty_button);
    state.bind_busy_button(quests_load_button);
    for button in [&state.refresh, empty_button] {
        let state = state.clone();
        button.connect_clicked(move |_| state.scan());
    }
    {
        let state = state.clone();
        quests_load_button.connect_clicked(move |_| state.fetch_quests(None));
    }
    {
        let event_tx = state.event_tx.clone();
        state.check_updates_button.connect_clicked(move |btn| {
            btn.set_sensitive(false);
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
                    if !resp.status().is_success() {
                        return Err(format!("HTTP {}", resp.status().as_u16()));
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
                let _ = tx.send(Event::UpdateChecked(res));
            });
        });
    }
}

fn spawn_worker(commands: Receiver<Command>, events: Sender<Event>) {
    std::thread::Builder::new()
        .name("discovery-worker".into())
        .spawn(move || {
            while let Ok(command) = commands.recv() {
                match command {
                    Command::Scan => {
                        let report = token::scan_default();
                        if events.send(Event::ScanDone(Box::new(report))).is_err() {
                            break;
                        }
                    }
                    Command::Verify(jobs) => {
                        for job in jobs {
                            let mut working_token = None;
                            let mut result = crate::core::api::verify(&job.token);
                            if matches!(result, Err(ApiError::Unauthorized)) {
                                for candidate in job.fallbacks {
                                    let attempt = crate::core::api::verify(&candidate);
                                    if attempt.is_ok() {
                                        working_token = Some(candidate);
                                        result = attempt;
                                        break;
                                    }
                                    if !matches!(attempt, Err(ApiError::Unauthorized)) {
                                        result = attempt;
                                        break;
                                    }
                                }
                            }
                            let avatar = result
                                .as_ref()
                                .ok()
                                .and_then(|id| id.avatar_url())
                                .and_then(|url| crate::core::api::fetch_avatar(&url));
                            if events
                                .send(Event::Verified {
                                    key: job.key,
                                    working_token,
                                    avatar,
                                    result,
                                })
                                .is_err()
                            {
                                return;
                            }
                        }
                        if events.send(Event::VerifyDone).is_err() {
                            break;
                        }
                    }
                    Command::FetchQuests(jobs) => {
                        for job in jobs {
                            let result = engine::fetch_quests_snapshot(&job.token);
                            if events
                                .send(Event::QuestsFetched {
                                    account_key: job.key,
                                    name: job.name,
                                    result,
                                })
                                .is_err()
                            {
                                return;
                            }
                        }
                        if events.send(Event::FetchDone).is_err() {
                            break;
                        }
                    }
                    Command::StartQuests(config) => {
                        let events = events.clone();
                        let _ = std::thread::Builder::new()
                            .name("quest-engine".into())
                            .spawn(move || {
                                engine::run(*config, move |event| {
                                    let _ = events.send(Event::Engine(event));
                                });
                            });
                    }
                    Command::ClaimQuest {
                        account_key,
                        token,
                        quest_id,
                        display_name,
                    } => {
                        let events = events.clone();
                        let _ = std::thread::Builder::new()
                            .name("quest-claim".into())
                            .spawn(move || {
                                engine::claim_quest(
                                    &token,
                                    &account_key,
                                    &quest_id,
                                    &display_name,
                                    move |event| {
                                        let _ = events.send(Event::Engine(event));
                                    },
                                );
                            });
                    }
                }
            }
        })
        .expect("discovery worker thread");
}

fn pump(state: Rc<State>, events: Receiver<Event>) {
    glib::timeout_add_local(Duration::from_millis(80), move || {
        while let Ok(event) = events.try_recv() {
            state.handle(event);
        }
        glib::ControlFlow::Continue
    });
}

fn save_snapshot(window: &adw::ApplicationWindow, path: &std::path::Path) -> bool {
    let width = f64::from(window.width());
    let height = f64::from(window.height());
    if width <= 0.0 || height <= 0.0 {
        eprintln!("snapshot: window has no size");
        return false;
    }

    let paintable = gtk::WidgetPaintable::new(Some(window));
    let snapshot = gtk::Snapshot::new();
    paintable.snapshot(&snapshot, width, height);
    let Some(node) = snapshot.to_node() else {
        return false;
    };
    let Some(native) = window.native() else {
        return false;
    };

    let Some(renderer) = native.renderer() else {
        return false;
    };
    let texture = renderer.render_texture(&node, None);
    match texture.save_to_png(path) {
        Ok(()) => {
            eprintln!("snapshot: {}", path.display());
            true
        }
        Err(err) => {
            eprintln!("snapshot failed: {err}");
            false
        }
    }
}

fn schedule_snapshot(window: adw::ApplicationWindow, path: PathBuf, attempt: u32) {
    glib::timeout_add_local_once(Duration::from_millis(300), move || {
        if save_snapshot(&window, &path) || attempt >= 25 {
            if let Some(app) = window.application() {
                app.quit();
            }
            return;
        }
        schedule_snapshot(window, path, attempt + 1);
    });
}

impl State {
    pub(crate) fn lang(&self) -> Lang {
        self.settings.borrow().language
    }

    pub(crate) fn show_toast(&self, text: &str) {
        let toast = adw::Toast::new(text);
        toast.set_timeout(3);
        self.toast_overlay.add_toast(toast);
    }

    pub(crate) fn apply_language(self: &Rc<Self>) {
        let lang = self.lang();
        self.window.set_title(Some(i18n::app_title(lang)));
        self.tab_buttons[0].set_label(i18n::tab_quests(lang));
        self.tab_buttons[1].set_label(i18n::tab_accounts(lang));
        self.tab_buttons[2].set_label(i18n::tab_log(lang));
        self.tab_buttons[3].set_label(i18n::tab_settings(lang));
        self.quests_page_tab.set_title(Some(i18n::tab_quests(lang)));
        self.accounts_page_tab
            .set_title(Some(i18n::tab_accounts(lang)));
        self.log_page_tab.set_title(Some(i18n::tab_log(lang)));
        self.settings_page_tab
            .set_title(Some(i18n::tab_settings(lang)));

        self.quests_empty.set_title(i18n::quests_empty_title(lang));
        self.quests_empty
            .set_description(Some(i18n::quests_empty_desc(lang)));
        self.quests_load_button
            .set_label(i18n::btn_load_quests(lang));

        self.empty.set_title(i18n::accounts_empty_title(lang));
        self.empty
            .set_description(Some(i18n::accounts_empty_desc(lang)));
        self.empty_button.set_label(i18n::btn_rescan(lang));

        self.refresh
            .set_tooltip_text(Some(i18n::tooltip_rescan(lang)));
        self.log_panel.apply_lang(lang);
        if let Some(handle) = self.tray_handle.borrow().as_ref() {
            handle.update(move |tray| tray.set_lang(lang));
        }
        self.set_status(i18n::status_ready(lang));

        build_quests_controls(self);
        quests::render(self);
        accounts::render(self);
        rebuild_settings_page(self);
    }

    fn send(&self, command: Command) -> bool {
        if self.tx.send(command).is_ok() {
            return true;
        }
        self.append_log(&LogEntry::error("Worker thread unavailable"));
        false
    }

    fn send_refresh(&self, command: Command, status: impl AsRef<str>) -> bool {
        if self.busy.get() || !self.send(command) {
            return false;
        }
        self.set_busy(true);
        self.set_status(status);
        true
    }

    fn scan(&self) {
        self.send_refresh(Command::Scan, i18n::status_scanning(self.lang()));
    }

    fn send_verify(&self, only: Option<&str>) {
        if self.busy.get() {
            return;
        }
        let jobs: Vec<VerifyJob> = self
            .accounts
            .borrow()
            .iter()
            .filter(|account| only.is_none_or(|key| account.key == key))
            .map(|account| VerifyJob {
                key: account.key.clone(),
                token: account.token.clone(),
                fallbacks: account.fallback_tokens.clone(),
            })
            .collect();
        let total = jobs.len();
        if total > 0
            && self.send_refresh(
                Command::Verify(jobs),
                i18n::status_verifying(self.lang(), 0, total),
            )
        {
            self.verify_total.set(total);
            self.verify_done.set(0);
        }
    }

    fn fetch_quests(&self, only: Option<&str>) {
        if self.busy.get() {
            return;
        }
        let jobs: Vec<FetchJob> = self
            .accounts
            .borrow()
            .iter()
            .filter(|account| account.verification == Verification::Valid)
            .filter(|account| only.is_none_or(|key| account.key == key))
            .map(|account| FetchJob {
                key: account.key.clone(),
                name: account.display_name(),
                token: account.token.clone(),
            })
            .collect();
        if !jobs.is_empty() {
            self.send_refresh(
                Command::FetchQuests(jobs),
                i18n::status_fetching_quests(self.lang()),
            );
        }
    }

    fn bind_busy_button(&self, button: &gtk::Button) {
        self.refresh
            .bind_property("sensitive", button, "sensitive")
            .sync_create()
            .build();
    }

    fn remove_unverified(self: &Rc<Self>, key: &str) {
        if self.busy.get() || self.runs.borrow().contains_key(key) {
            return;
        }

        let mut accounts = self.accounts.borrow_mut();
        let Some(index) = accounts
            .iter()
            .position(|account| account.key == key && account.verification != Verification::Valid)
        else {
            return;
        };

        if self.settings.borrow().remember_accounts {
            if let Err(err) = save_accounts(accounts.iter().filter(|account| account.key != key)) {
                self.append_log(&LogEntry::error(format!(
                    "Could not update account vault: {err}"
                )));
                self.show_toast(i18n::toast_remove_account_failed(self.lang()));
                return;
            }
        }

        accounts.remove(index);
        drop(accounts);
        self.avatars.borrow_mut().remove(key);
        self.account_blocks.borrow_mut().remove(key);
        self.quests.borrow_mut().retain(|group| group.key != key);
        accounts::render(self);
        build_quests_controls(self);
        quests::render(self);
        self.show_toast(i18n::toast_account_removed(self.lang()));
    }

    fn claim_quest(self: &Rc<Self>, account_key: &str, quest_id: &str) {
        let found = {
            let accounts = self.accounts.borrow();
            accounts
                .iter()
                .find(|account| account.key == account_key)
                .map(|account| (account.token.clone(), account.display_name()))
        };
        let Some((token, display_name)) = found else {
            return;
        };
        self.set_status(i18n::status_claiming(self.lang()));
        self.send(Command::ClaimQuest {
            account_key: account_key.to_string(),
            token,
            quest_id: quest_id.to_string(),
            display_name,
        });
    }

    fn start_quests(
        self: &Rc<Self>,
        account_key: Option<String>,
        only_quest: Option<String>,
        focus: bool,
    ) -> usize {
        let keys: Vec<String> = match account_key {
            Some(key) => vec![key],
            None => self
                .accounts
                .borrow()
                .iter()
                .filter(|account| account.verification == Verification::Valid)
                .map(|account| account.key.clone())
                .collect(),
        };

        let mut started = 0usize;
        for key in keys {
            if self.runs.borrow().contains_key(&key) {
                continue;
            }
            let Some((token, user_id, name)) = ({
                let accounts = self.accounts.borrow();
                accounts
                    .iter()
                    .find(|account| account.key == key)
                    .filter(|account| account.verification == Verification::Valid)
                    .map(|account| {
                        (
                            account.token.clone(),
                            account
                                .identity
                                .as_ref()
                                .map(|id| id.id.clone())
                                .or_else(|| account.user_id.map(|id| id.to_string())),
                            account.display_name(),
                        )
                    })
            }) else {
                continue;
            };
            let Some(user_id) = user_id else {
                continue;
            };

            let stop = Arc::new(AtomicBool::new(false));
            self.runs.borrow_mut().insert(key.clone(), stop.clone());
            let s = self.settings.borrow();
            let pacing = if s.realistic_pacing {
                Pacing {
                    realistic: true,
                    heartbeat_min_s: s.heartbeat_min_s,
                    heartbeat_max_s: s.heartbeat_max_s.max(s.heartbeat_min_s),
                    between_min_s: s.between_min_s,
                    between_max_s: s.between_max_s.max(s.between_min_s),
                    warmup_max_s: s.warmup_max_s,
                    session_break_after: s.session_break_after,
                    session_break_min_s: s.session_break_min_s,
                    session_break_max_s: s.session_break_max_s.max(s.session_break_min_s),
                }
            } else {
                Pacing::FAST
            };
            self.send(Command::StartQuests(Box::new(RunConfig {
                account_key: key,
                token,
                user_id: user_id.to_string(),
                display_name: name,
                claim_rewards: s.claim_rewards,
                respect_suspension: s.respect_suspension,
                run_desktop: s.run_desktop,
                run_video: s.run_video,
                run_activity: s.run_activity,
                only_orbs: s.only_orbs,
                only_quest: only_quest.clone(),
                pacing,
                max_quests_per_day: s.max_quests_per_day,
                daily_limit_jitter: s.daily_limit_jitter,
                active_hours_enabled: s.active_hours_enabled,
                active_start_hour: s.active_start_hour,
                active_end_hour: s.active_end_hour,
                active_window_jitter_min: s.active_window_jitter_min,
                stop,
            })));
            started += 1;
        }

        let lang = self.lang();
        if started > 0 {
            if focus {
                self.stack.set_visible_child_name("quests");
            }
            self.set_status(i18n::status_running_accounts(lang, started));
            quests::render(self);
        } else if focus {
            let msg = i18n::status_no_valid_accounts(lang);
            self.set_status(msg);
            self.show_toast(msg);
        }
        started
    }

    fn stop_quests(self: &Rc<Self>, key: &str) {
        if let Some(flag) = self.runs.borrow().get(key) {
            flag.store(true, Ordering::Relaxed);
        }
        self.set_status(i18n::status_stopping(self.lang()));
        quests::render(self);
    }

    fn handle(self: &Rc<Self>, event: Event) {
        let lang = self.lang();
        match event {
            Event::ScanDone(report) => {
                let mut report = *report;
                if self.settings.borrow().remember_accounts {
                    for (idx, stored) in vault::load_tokens().into_iter().enumerate() {
                        let exists = match stored.user_id {
                            Some(uid) => report.accounts.iter().any(|a| a.user_id == Some(uid)),
                            None => report
                                .accounts
                                .iter()
                                .any(|a| a.token.expose() == stored.token),
                        };
                        if !exists {
                            let key = stored
                                .user_id
                                .map(|id| id.to_string())
                                .unwrap_or_else(|| format!("vault-{idx}"));
                            report.accounts.push(token::Account {
                                key,
                                user_id: stored.user_id,
                                token: token::SecretToken::new(stored.token.clone()),
                                fallback_tokens: Vec::new(),
                                sources: vec![token::Source {
                                    client: token::ClientKind::Other,
                                    install: token::InstallKind::Native,
                                    profile: PathBuf::new(),
                                    storage: PathBuf::new(),
                                }],
                                modified: None,
                                identity: None,
                                verification: token::Verification::Unknown,
                            });
                        }
                    }
                    if let Err(err) = save_accounts(report.accounts.iter()) {
                        self.append_log(&LogEntry::error(format!(
                            "Could not update account vault: {err}"
                        )));
                    }
                }
                self.profiles_checked.set(report.profiles_checked);
                self.accounts.replace(report.accounts);
                self.clients.replace(report.clients);
                self.account_blocks.borrow_mut().clear();
                self.quests.borrow_mut().clear();
                build_quests_controls(self);
                quests::render(self);
                for entry in &report.log {
                    self.append_log(entry);
                }
                self.set_busy(false);
                accounts::render(self);
                let count = self.accounts.borrow().len();
                let clients = self
                    .clients
                    .borrow()
                    .iter()
                    .filter(|client| client.tokens > 0)
                    .count();
                self.set_status(i18n::status_scan_summary(lang, count, clients));
                if self.settings.borrow().verify_on_start && count > 0 {
                    self.send_verify(None);
                } else {
                    self.maybe_snapshot();
                }
            }
            Event::Verified {
                key,
                working_token,
                avatar,
                result,
            } => {
                if let Some(bytes) = avatar {
                    self.avatars.borrow_mut().insert(key.clone(), bytes);
                }
                let who = {
                    let mut accounts = self.accounts.borrow_mut();
                    let Some(account) = accounts.iter_mut().find(|account| account.key == key)
                    else {
                        return;
                    };
                    if let Some(tok) = working_token {
                        account.token = tok;
                    }
                    match result {
                        Ok(identity) => {
                            account.verification = Verification::Valid;
                            account.identity = Some(identity.clone());
                            LogEntry::success(format!(
                                "{} — {}",
                                identity.display_name(),
                                i18n::verify_badge(lang, Verification::Valid)
                            ))
                        }
                        Err(error) => {
                            account.verification = if matches!(error, ApiError::Unauthorized) {
                                Verification::Invalid
                            } else {
                                Verification::Error
                            };
                            error.log_entry(account.display_name().as_str())
                        }
                    }
                };
                self.append_log(&who);
                self.verify_done.set(self.verify_done.get() + 1);
                let total = self.verify_total.get();
                if total > 0 {
                    self.set_status(i18n::status_verifying(lang, self.verify_done.get(), total));
                }
            }
            Event::VerifyDone => {
                self.set_busy(false);
                accounts::render(self);
                let valid = self
                    .accounts
                    .borrow()
                    .iter()
                    .filter(|account| account.verification == Verification::Valid)
                    .count();
                self.set_status(i18n::status_verify_done(lang, valid));
                let auto = self.settings.borrow().auto_complete;
                let started = if auto {
                    self.start_quests(None, None, false)
                } else {
                    if valid > 0 {
                        self.fetch_quests(None);
                    }
                    0
                };
                if started == 0 && valid == 0 {
                    self.maybe_snapshot();
                }
            }
            Event::QuestsFetched {
                account_key,
                name,
                result,
            } => {
                match result {
                    Ok(list) => {
                        let mut groups = self.quests.borrow_mut();
                        if let Some(group) = groups.iter_mut().find(|g| g.key == account_key) {
                            group.quests = list;
                            group.name = name;
                        } else {
                            groups.push(quests::AccountQuests {
                                key: account_key,
                                name,
                                quests: list,
                            });
                        }
                    }
                    Err(error) => {
                        self.append_log(&error.log_entry(&name));
                    }
                }
                quests::render(self);
            }
            Event::FetchDone => {
                self.set_busy(false);
                let total: usize = self
                    .quests
                    .borrow()
                    .iter()
                    .map(|group| group.quests.len())
                    .sum();
                self.set_status(i18n::status_quests_loaded(lang, total));
                build_quests_controls(self);
                quests::render(self);
                if self.quests_settled() {
                    self.maybe_snapshot();
                }
            }
            Event::Engine(EngineEvent::Snapshot {
                account_key,
                quests: list,
            }) => {
                let name = self
                    .accounts
                    .borrow()
                    .iter()
                    .find(|account| account.key == account_key)
                    .map(|account| account.display_name());
                let Some(name) = name else {
                    return;
                };
                let added_new = {
                    let mut groups = self.quests.borrow_mut();
                    if let Some(group) = groups.iter_mut().find(|group| group.key == account_key) {
                        group.quests = list;
                        group.name = name;
                        false
                    } else {
                        groups.push(quests::AccountQuests {
                            key: account_key,
                            name,
                            quests: list,
                        });
                        true
                    }
                };
                if added_new {
                    build_quests_controls(self);
                }
                quests::render(self);
                if self.quests_settled() {
                    self.maybe_snapshot();
                }
            }
            Event::Engine(EngineEvent::Progress { account_key, quest }) => {
                let updated = quests::update_progress(self, &account_key, &quest);
                {
                    let mut groups = self.quests.borrow_mut();
                    if let Some(group) = groups.iter_mut().find(|group| group.key == account_key) {
                        if let Some(existing) = group
                            .quests
                            .iter_mut()
                            .find(|existing| existing.id == quest.id)
                        {
                            *existing = *quest;
                        } else {
                            group.quests.push(*quest);
                        }
                    }
                }
                if !updated {
                    quests::render(self);
                }
            }
            Event::Engine(EngineEvent::Log(entry)) => {
                if entry.text.contains("quest enrollment blocked")
                    || entry.text.contains("quest access suspended")
                {
                    self.set_status(&entry.text);
                    self.show_toast(&entry.text);
                    if let Some((who, reason)) = entry.text.split_once(": ") {
                        let key = self
                            .accounts
                            .borrow()
                            .iter()
                            .find(|a| {
                                a.identity.as_ref().is_some_and(|id| {
                                    id.display_name() == who || id.username == who
                                })
                            })
                            .map(|a| a.key.clone());
                        if let Some(key) = key {
                            self.account_blocks
                                .borrow_mut()
                                .insert(key, reason.to_string());
                            accounts::render(self);
                            quests::render(self);
                        }
                    }
                }
                self.append_log(&entry);
            }
            Event::Engine(EngineEvent::Finished { account_key }) => {
                self.runs.borrow_mut().remove(&account_key);
                accounts::render(self);
                quests::render(self);
                let remaining = self.runs.borrow().len();
                if remaining == 0 {
                    let msg = i18n::status_pass_finished(lang);
                    self.set_status(msg);
                    self.show_toast(msg);
                } else {
                    self.set_status(i18n::status_remaining_accounts(lang, remaining));
                }
                self.maybe_snapshot();
            }
            Event::Tray(action) => match action {
                tray::TrayAction::ToggleWindow => {
                    if self.window.is_visible() {
                        self.window.set_visible(false);
                    } else {
                        self.window.present();
                    }
                }
                tray::TrayAction::RunQuests => {
                    self.start_quests(None, None, false);
                }
                tray::TrayAction::Quit => {
                    if let Some(app) = self.window.application() {
                        app.quit();
                    }
                }
            },
            Event::UpdateChecked(result) => {
                rebuild_settings_page_update_button(self, true);
                match result {
                    Ok(Some(tag)) => {
                        self.show_toast(&format!("New release available: {tag}"));
                    }
                    Ok(None) => {
                        self.show_toast(i18n::toast_up_to_date(lang));
                    }
                    Err(err) => {
                        self.append_log(&LogEntry::warn(format!("Update check failed: {err}")));
                        self.show_toast(&format!("Update check failed: {err}"));
                    }
                }
            }
        }
    }

    fn quests_settled(&self) -> bool {
        if self.runs.borrow().is_empty() {
            return true;
        }
        self.quests
            .borrow()
            .iter()
            .flat_map(|group| group.quests.iter())
            .all(|quest| !matches!(quest.state, QuestState::Running | QuestState::Available))
    }

    fn maybe_snapshot(self: &Rc<Self>) {
        if self.snapshot_done.get() || self.snapshot_path.is_none() || self.busy.get() {
            return;
        }
        self.snapshot_done.set(true);
        let window = self.window.clone();
        let Some(path) = self.snapshot_path.clone() else {
            return;
        };
        schedule_snapshot(window, path, 0);
    }

    fn set_busy(&self, busy: bool) {
        self.busy.set(busy);
        self.refresh.set_sensitive(!busy);
        self.spinner.set_visible(busy);
        self.spinner.set_spinning(busy);
    }

    fn set_status(&self, text: impl AsRef<str>) {
        self.status_label.set_label(text.as_ref());
    }

    fn append_log(&self, entry: &LogEntry) {
        self.log_panel.append(entry);
    }

    pub(crate) fn settings(&self) -> Rc<RefCell<Settings>> {
        self.settings.clone()
    }
}

fn save_accounts<'a>(accounts: impl Iterator<Item = &'a Account>) -> std::io::Result<()> {
    let entries: Vec<_> = accounts
        .map(|account| StoredToken {
            user_id: account.user_id,
            token: account.token.expose().to_string(),
            client_name: account
                .sources
                .first()
                .map(|source| source.client.label().to_string())
                .unwrap_or_else(|| "Vault".to_string()),
        })
        .collect();
    vault::save_tokens(&entries)
}
