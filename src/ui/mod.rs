//! GTK4 / Libadwaita shell.
//!
//! Threading contract: the window, the widgets and every discovered token live
//! on the GTK main thread. A single worker thread owns the IO (LevelDB scan and
//! `GET /users/@me`) and answers with [`Event`]s, drained by a short GLib timer.
//! No network call and no filesystem walk ever touches the UI thread.

pub(crate) mod accounts;
pub(crate) mod log;
pub(crate) mod quests;
pub(crate) mod settings;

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
use crate::core::engine::{self, EngineEvent, Pacing, QuestState, RunConfig};
use crate::core::log::LogEntry;
use crate::core::token::{self, Account, ClientScan, SecretToken, Verification};

const APP_ID: &str = "io.github.qyzom.DiscordQuestGtk";

/// Adwaita parses row titles and subtitles as Pango markup; anything that can
/// contain a username, a path or a `<` has to be escaped before it gets there.
pub(crate) fn escape(text: &str) -> String {
    glib::markup_escape_text(text).to_string()
}

pub fn run() {
    glib::set_application_name("Discord Quest GTK");
    let app = adw::Application::builder().application_id(APP_ID).build();
    app.connect_startup(|_| {
        let _ = adw::init();
        gtk::Window::set_default_icon_name(APP_ID);
    });
    app.connect_activate(build);
    app.run();
}

pub(crate) struct VerifyJob {
    key: String,
    token: SecretToken,
}

pub(crate) enum Command {
    Scan,
    Verify(Vec<VerifyJob>),
    StartQuests(Box<RunConfig>),
}

pub enum Event {
    ScanStarted,
    ScanDone(Box<token::ScanReport>),
    Verified {
        key: String,
        result: Result<Identity, ApiError>,
    },
    VerifyDone,
    Engine(EngineEvent),
}

pub struct State {
    window: adw::ApplicationWindow,
    stack: adw::ViewStack,
    accounts_box: gtk::Box,
    clients_box: gtk::Box,
    empty: adw::StatusPage,
    quests_box: gtk::Box,
    quests_empty: adw::StatusPage,
    quests_run: gtk::Button,
    spinner: gtk::Spinner,
    status_label: gtk::Label,
    refresh: gtk::Button,
    verify: gtk::Button,
    log_panel: log::LogPanel,
    settings: Rc<RefCell<Settings>>,
    accounts: RefCell<Vec<Account>>,
    clients: RefCell<Vec<ClientScan>>,
    quests: RefCell<Vec<quests::AccountQuests>>,
    runs: RefCell<HashMap<String, Arc<AtomicBool>>>,
    profiles_checked: Cell<usize>,
    busy: Cell<bool>,
    verify_total: Cell<usize>,
    verify_done: Cell<usize>,
    /// Dev/QA hook: `DQGTK_SNAPSHOT=/path.png` renders the window and quits.
    snapshot_path: Option<PathBuf>,
    snapshot_done: Cell<bool>,
    tx: Sender<Command>,
}

fn build(app: &adw::Application) {
    let (command_tx, command_rx) = channel();
    let (event_tx, event_rx) = channel();
    spawn_worker(command_rx, event_tx);

    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("Discord Quests")
        .default_width(940)
        .default_height(700)
        .build();

    let stack = adw::ViewStack::new();

    // --- quests page -------------------------------------------------------
    let quests_page = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vexpand(true)
        .build();
    let quests_content = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(18)
        .margin_top(18)
        .margin_bottom(18)
        .margin_start(12)
        .margin_end(12)
        .build();
    let quests_clamp = adw::Clamp::new();
    quests_clamp.set_maximum_size(760);
    quests_clamp.set_child(Some(&quests_content));
    quests_page.set_child(Some(&quests_clamp));
    let quests_controls_parent = quests_content.clone();

    let quests_empty = adw::StatusPage::builder()
        .icon_name("starred-symbolic")
        .title("Квестов пока нет")
        .description(
            "Проверьте токены на странице «Аккаунты». Квесты загружаются с \
             discord.com и обновляются по мере выполнения.",
        )
        .build();
    let quests_box = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(18)
        .build();
    quests_content.append(&quests_empty);
    quests_content.append(&quests_box);
    stack.add_titled_with_icon(&quests_page, Some("quests"), "Квесты", "starred-symbolic");

    // --- accounts page -----------------------------------------------------
    let accounts_page = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vexpand(true)
        .build();
    let accounts_content = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(18)
        .margin_top(18)
        .margin_bottom(18)
        .margin_start(12)
        .margin_end(12)
        .build();
    let accounts_clamp = adw::Clamp::new();
    accounts_clamp.set_maximum_size(720);
    accounts_clamp.set_child(Some(&accounts_content));
    accounts_page.set_child(Some(&accounts_clamp));

    let empty = adw::StatusPage::builder()
        .icon_name("system-users-symbolic")
        .title("Аккаунты не найдены")
        .description(
            "Приложение ищет сессии Discord, Vesktop, Equibop, ArmCord, Legcord и \
             других форков в XDG-конфиге, Flatpak и Snap. Войдите в клиент и \
             обновите сканирование.",
        )
        .build();
    let empty_button = gtk::Button::builder()
        .label("Сканировать ещё раз")
        .halign(gtk::Align::Center)
        .build();
    empty_button.add_css_class("pill");
    empty.set_child(Some(&empty_button));

    let accounts_box = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(18)
        .build();
    let clients_box = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(18)
        .build();

    accounts_content.append(&empty);
    accounts_content.append(&accounts_box);
    accounts_content.append(&clients_box);
    stack.add_titled_with_icon(
        &accounts_page,
        Some("accounts"),
        "Аккаунты",
        "system-users-symbolic",
    );

    // --- log page ----------------------------------------------------------
    let log_panel = log::LogPanel::new();
    stack.add_titled_with_icon(
        &log_panel.scroll,
        Some("log"),
        "Журнал",
        "text-x-generic-symbolic",
    );

    // --- state -------------------------------------------------------------
    let state = Rc::new(State {
        window: window.clone(),
        stack: stack.clone(),
        accounts_box,
        clients_box,
        empty: empty.clone(),
        quests_box,
        quests_empty,
        quests_run: gtk::Button::from_icon_name("media-playback-start-symbolic"),
        spinner: gtk::Spinner::new(),
        status_label: gtk::Label::new(Some("Готово")),
        refresh: gtk::Button::from_icon_name("view-refresh-symbolic"),
        verify: gtk::Button::from_icon_name("object-select-symbolic"),
        log_panel,
        settings: Rc::new(RefCell::new(Settings::load())),
        accounts: RefCell::new(Vec::new()),
        clients: RefCell::new(Vec::new()),
        quests: RefCell::new(Vec::new()),
        runs: RefCell::new(HashMap::new()),
        profiles_checked: Cell::new(0),
        busy: Cell::new(false),
        verify_total: Cell::new(0),
        verify_done: Cell::new(0),
        snapshot_path: std::env::var_os("DQGTK_SNAPSHOT").map(PathBuf::from),
        snapshot_done: Cell::new(false),
        tx: command_tx,
    });

    let settings_page = settings::build(&state);
    state.stack.add_titled_with_icon(
        &settings_page,
        Some("settings"),
        "Настройки",
        "emblem-system-symbolic",
    );

    // --- quest controls ----------------------------------------------------
    let controls = adw::PreferencesGroup::builder()
        .title("Автовыполнение")
        .description("Квесты выполняются в фоне, по одному на аккаунт.")
        .build();

    let auto_row = adw::SwitchRow::builder()
        .title("Выполнять автоматически")
        .subtitle("После проверки токена запускать все доступные квесты")
        .active(state.settings.borrow().auto_complete)
        .build();
    {
        let settings = state.settings();
        auto_row.connect_notify_local(Some("active"), move |row, _| {
            let mut settings = settings.borrow_mut();
            settings.auto_complete = row.is_active();
            let _ = settings.save();
        });
    }
    controls.add(&auto_row);

    let claim_row = adw::SwitchRow::builder()
        .title("Забирать награды")
        .subtitle("Нажимать «Получить» сразу после выполнения")
        .active(state.settings.borrow().claim_rewards)
        .build();
    {
        let settings = state.settings();
        claim_row.connect_notify_local(Some("active"), move |row, _| {
            let mut settings = settings.borrow_mut();
            settings.claim_rewards = row.is_active();
            let _ = settings.save();
        });
    }
    controls.add(&claim_row);

    let pacing_row = adw::SwitchRow::builder()
        .title("Реалистичный темп")
        .subtitle(
            "Случайные паузы между квестами и плавающий интервал ударов, \
             а не ровные 30 с",
        )
        .active(state.settings.borrow().realistic_pacing)
        .build();
    {
        let settings = state.settings();
        pacing_row.connect_notify_local(Some("active"), move |row, _| {
            let mut settings = settings.borrow_mut();
            settings.realistic_pacing = row.is_active();
            let _ = settings.save();
        });
    }
    controls.add(&pacing_row);

    let support_row = adw::ActionRow::builder()
        .title("Что выполняется")
        .subtitle(
            "Видео, игра на ПК и активности. Консольные задачи и Go Live \
             требуют Xbox, PlayStation или зрителя и пропускаются.",
        )
        .build();
    support_row.set_activatable(false);
    support_row.set_subtitle_lines(0);
    controls.add(&support_row);
    quests_controls_parent.prepend(&controls);

    if let Some(page) = std::env::var_os("DQGTK_PAGE").and_then(|page| page.into_string().ok()) {
        state.stack.set_visible_child_name(&page);
    }

    // --- shell -------------------------------------------------------------
    let switcher = adw::ViewSwitcher::builder()
        .policy(adw::ViewSwitcherPolicy::Wide)
        .stack(&state.stack)
        .build();

    let header = adw::HeaderBar::new();
    header.set_title_widget(Some(&switcher));

    state
        .verify
        .set_tooltip_text(Some("Проверить токены через Discord (GET /users/@me)"));
    state
        .refresh
        .set_tooltip_text(Some("Просканировать профили клиентов заново"));
    state.quests_run.set_tooltip_text(Some(
        "Выполнить все доступные квесты на проверенных аккаунтах",
    ));
    for button in [&state.verify, &state.refresh, &state.quests_run] {
        button.add_css_class("flat");
    }
    header.pack_end(&state.verify);
    header.pack_end(&state.refresh);
    header.pack_end(&state.quests_run);

    state.status_label.add_css_class("dim-label");
    state.status_label.set_xalign(0.0);
    state.status_label.set_hexpand(true);
    state.spinner.set_visible(false);

    let status_bar = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(8)
        .margin_start(12)
        .margin_end(12)
        .margin_top(6)
        .margin_bottom(6)
        .build();
    status_bar.append(&state.spinner);
    status_bar.append(&state.status_label);

    let toolbar = adw::ToolbarView::new();
    toolbar.add_top_bar(&header);
    toolbar.add_bottom_bar(&status_bar);
    toolbar.set_content(Some(&state.stack));
    window.set_content(Some(&toolbar));

    connect_controls(&state, &empty_button);
    window.present();

    pump(state.clone(), event_rx);
    glib::idle_add_local_once(move || state.send(Command::Scan));
}

fn connect_controls(state: &Rc<State>, empty_button: &gtk::Button) {
    let refresh = state.refresh.clone();
    {
        let state = state.clone();
        refresh.connect_clicked(move |_| state.send(Command::Scan));
    }
    let verify = state.verify.clone();
    {
        let state = state.clone();
        verify.connect_clicked(move |_| state.send_verify(None));
    }
    let empty_button = empty_button.clone();
    {
        let state = state.clone();
        empty_button.connect_clicked(move |_| state.send(Command::Scan));
    }
    let run = state.quests_run.clone();
    {
        let state = state.clone();
        run.connect_clicked(move |_| {
            state.start_quests(None, None, true);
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
                        if events.send(Event::ScanStarted).is_err() {
                            break;
                        }
                        let report = token::scan_default();
                        if events.send(Event::ScanDone(Box::new(report))).is_err() {
                            break;
                        }
                    }
                    Command::Verify(jobs) => {
                        for job in jobs {
                            let result = crate::core::api::verify(&job.token);
                            if events
                                .send(Event::Verified {
                                    key: job.key,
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
    fn send(&self, command: Command) {
        if self.tx.send(command).is_err() {
            self.append_log(&LogEntry::error("Фоновый обработчик недоступен"));
        }
    }

    fn send_verify(self: &Rc<Self>, only: Option<&str>) {
        let jobs: Vec<VerifyJob> = self
            .accounts
            .borrow()
            .iter()
            .filter(|account| only.is_none_or(|key| account.key == key))
            .map(|account| VerifyJob {
                key: account.key.clone(),
                token: account.token.clone(),
            })
            .collect();
        if jobs.is_empty() {
            return;
        }

        self.verify_total.set(jobs.len());
        self.verify_done.set(0);
        self.set_busy(true);
        self.set_status(format!("Проверяю токены: 0 из {}", jobs.len()));
        self.send(Command::Verify(jobs));
    }

    /// Starts the quest engine for one account, or for every verified account.
    /// Returns how many runs were actually started.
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
                            account.user_id,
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
            self.send(Command::StartQuests(Box::new(RunConfig {
                account_key: key,
                token,
                user_id: user_id.to_string(),
                display_name: name,
                claim_rewards: self.settings.borrow().claim_rewards,
                only_quest: only_quest.clone(),
                pacing: if self.settings.borrow().realistic_pacing {
                    Pacing::REALISTIC
                } else {
                    Pacing::FAST
                },
                stop,
            })));
            started += 1;
        }

        if started > 0 {
            if focus {
                self.stack.set_visible_child_name("quests");
            }
            self.set_status(format!("Квесты: запущено аккаунтов — {started}"));
            self.update_spinner();
            quests::render(self);
        } else if focus {
            self.set_status("Нет проверенных аккаунтов для выполнения квестов");
        }
        started
    }

    fn stop_quests(self: &Rc<Self>, key: &str) {
        if let Some(flag) = self.runs.borrow().get(key) {
            flag.store(true, Ordering::Relaxed);
        }
        self.set_status("Останавливаю выполнение квестов…");
        quests::render(self);
    }

    fn handle(self: &Rc<Self>, event: Event) {
        match event {
            Event::ScanStarted => {
                self.set_busy(true);
                self.set_status("Сканирую профили клиентов…");
            }
            Event::ScanDone(report) => {
                let report = *report;
                self.profiles_checked.set(report.profiles_checked);
                self.accounts.replace(report.accounts);
                self.clients.replace(report.clients);
                for entry in &report.log {
                    self.append_log(entry);
                }
                accounts::render(self);
                self.set_busy(false);
                let count = self.accounts.borrow().len();
                let clients = self
                    .clients
                    .borrow()
                    .iter()
                    .filter(|client| client.tokens > 0)
                    .count();
                self.set_status(format!(
                    "Аккаунтов: {count} · клиентов с сессией: {clients}"
                ));
                if self.settings.borrow().verify_on_start && count > 0 {
                    self.send_verify(None);
                } else {
                    self.maybe_snapshot();
                }
            }
            Event::Verified { key, result } => {
                let who = {
                    let mut accounts = self.accounts.borrow_mut();
                    let Some(account) = accounts.iter_mut().find(|account| account.key == key)
                    else {
                        return;
                    };
                    match result {
                        Ok(identity) => {
                            account.verification = Verification::Valid;
                            account.identity = Some(identity.clone());
                            LogEntry::success(format!(
                                "{} — токен действителен",
                                identity.display_name()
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
                    self.set_status(format!(
                        "Проверяю токены: {} из {total}",
                        self.verify_done.get()
                    ));
                }
                accounts::render(self);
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
                self.set_status(format!(
                    "Проверка завершена · действительных токенов: {valid}"
                ));
                let auto = self.settings.borrow().auto_complete;
                let started = if auto {
                    self.start_quests(None, None, false)
                } else {
                    0
                };
                if started == 0 {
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
                    .map(|account| account.display_name())
                    .unwrap_or_else(|| account_key.clone());
                {
                    let mut groups = self.quests.borrow_mut();
                    if let Some(group) = groups.iter_mut().find(|group| group.key == account_key) {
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
                quests::render(self);
                if self.quests_settled() {
                    self.maybe_snapshot();
                }
            }
            Event::Engine(EngineEvent::Progress { account_key, quest }) => {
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
                quests::render(self);
            }
            Event::Engine(EngineEvent::Log(entry)) => {
                self.append_log(&entry);
            }
            Event::Engine(EngineEvent::Finished { account_key }) => {
                self.runs.borrow_mut().remove(&account_key);
                self.update_spinner();
                quests::render(self);
                self.set_status("Квесты: проход завершён");
                self.maybe_snapshot();
            }
        }
    }

    /// True when nothing on the quests page is still waiting to be driven.
    ///
    /// The dev screenshot hook uses this to capture final states: a claim-only
    /// pass has every row Completed before it starts, while an active run has a
    /// Running row and keeps the hook waiting until the pass finishes.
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
        self.verify
            .set_sensitive(!busy && !self.accounts.borrow().is_empty());
        self.quests_run.set_sensitive(
            !busy
                && self
                    .accounts
                    .borrow()
                    .iter()
                    .any(|account| account.verification == Verification::Valid),
        );
        self.update_spinner();
    }

    /// The spinner runs for the scan, for verification and while at least one
    /// quest engine is still working.
    fn update_spinner(&self) {
        let active = self.busy.get() || !self.runs.borrow().is_empty();
        if active {
            self.spinner.set_visible(true);
            self.spinner.start();
        } else {
            self.spinner.stop();
            self.spinner.set_visible(false);
        }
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
