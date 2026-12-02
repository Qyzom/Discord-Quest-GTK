//! GTK4 / Libadwaita shell.
//!
//! Threading contract: the window, the widgets and every discovered token live
//! on the GTK main thread. A single worker thread owns the IO (LevelDB scan and
//! `GET /users/@me`) and answers with [`Event`]s, drained by a short GLib timer.
//! No network call and no filesystem walk ever touches the UI thread.

pub(crate) mod accounts;
pub(crate) mod log;
pub(crate) mod settings;

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::Duration;

use adw::prelude::*;

use crate::core::api::{Identity, VerifyError};
use crate::core::config::Settings;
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
}

pub enum Event {
    ScanStarted,
    ScanDone(Box<token::ScanReport>),
    Verified {
        key: String,
        result: Result<Identity, VerifyError>,
    },
    VerifyDone,
}

pub struct State {
    window: adw::ApplicationWindow,
    stack: adw::ViewStack,
    accounts_box: gtk::Box,
    clients_box: gtk::Box,
    empty: adw::StatusPage,
    spinner: gtk::Spinner,
    status_label: gtk::Label,
    refresh: gtk::Button,
    verify: gtk::Button,
    log_panel: log::LogPanel,
    settings: Rc<RefCell<Settings>>,
    accounts: RefCell<Vec<Account>>,
    clients: RefCell<Vec<ClientScan>>,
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
        spinner: gtk::Spinner::new(),
        status_label: gtk::Label::new(Some("Готово")),
        refresh: gtk::Button::from_icon_name("view-refresh-symbolic"),
        verify: gtk::Button::from_icon_name("object-select-symbolic"),
        log_panel,
        settings: Rc::new(RefCell::new(Settings::load())),
        accounts: RefCell::new(Vec::new()),
        clients: RefCell::new(Vec::new()),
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
    for button in [&state.verify, &state.refresh] {
        button.add_css_class("flat");
    }
    header.pack_end(&state.verify);
    header.pack_end(&state.refresh);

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

fn save_snapshot(window: &adw::ApplicationWindow, path: &std::path::Path) {
    let width = f64::from(window.width());
    let height = f64::from(window.height());
    if width <= 0.0 || height <= 0.0 {
        eprintln!("snapshot: window has no size");
        return;
    }

    let paintable = gtk::WidgetPaintable::new(Some(window));
    let snapshot = gtk::Snapshot::new();
    paintable.snapshot(&snapshot, width, height);
    let Some(node) = snapshot.to_node() else {
        eprintln!("snapshot: empty render node");
        return;
    };
    let Some(native) = window.native() else {
        eprintln!("snapshot: window is not realized");
        return;
    };

    let Some(renderer) = native.renderer() else {
        eprintln!("snapshot: no renderer");
        return;
    };
    let texture = renderer.render_texture(&node, None);
    match texture.save_to_png(path) {
        Ok(()) => eprintln!("snapshot: {}", path.display()),
        Err(err) => eprintln!("snapshot failed: {err}"),
    }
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
                            account.verification = if matches!(error, VerifyError::Unauthorized) {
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
                self.maybe_snapshot();
            }
        }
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
        glib::timeout_add_local_once(Duration::from_millis(450), move || {
            save_snapshot(&window, &path);
            if let Some(app) = window.application() {
                app.quit();
            }
        });
    }

    fn set_busy(&self, busy: bool) {
        self.busy.set(busy);
        self.refresh.set_sensitive(!busy);
        self.verify
            .set_sensitive(!busy && !self.accounts.borrow().is_empty());
        if busy {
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
