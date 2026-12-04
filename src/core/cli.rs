//! Headless entry points: `--scan [--verify]`, `--quests`, `--run-quests`.
//!
//! These exist so discovery and the quest engine can be tested, scripted and
//! shown in a terminal without a display server. Nothing here prints a token.

use std::collections::HashMap;
use std::io::{self, Write};
use std::process::ExitCode;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use crate::core::api::DiscordApi;
use crate::core::engine::{self, EngineEvent, Pacing, QuestState, QuestView, RunConfig};
use crate::core::quest::Strategy;
use crate::core::token::{self, Account};

pub fn print_help() {
    println!(
        "Discord-Quest-GTK {}\n\n\
         Использование:\n  \
           discord-quest-gtk [ОПЦИИ]\n\n\
         Опции:\n  \
           --scan              Найти профили клиентов и токены локально\n  \
           --verify            Проверить найденные токены через GET /users/@me\n  \
           --quests            Показать доступные квесты для найденных аккаунтов\n  \
           --run-quests        Выполнить доступные квесты в терминале\n  \
           --only <QUEST_ID>   Выполнить только указанный квест\n  \
           --fast              Фиксированный темп без случайных пауз\n  \
           -h, --help          Показать эту справку\n  \
           -V, --version       Показать версию",
        env!("CARGO_PKG_VERSION")
    );
}

pub fn run_scan() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let verify = args.iter().any(|arg| arg == "--verify");
    let list_quests = args.iter().any(|arg| arg == "--quests");
    let run_quests = args.iter().any(|arg| arg == "--run-quests");
    let only = args
        .iter()
        .position(|arg| arg == "--only")
        .and_then(|index| args.get(index + 1))
        .cloned();
    // Realistic pacing by default: random gaps between quests and drifting
    // heartbeats. `--fast` restores the fixed cadence for testing.
    let pacing = if args.iter().any(|arg| arg == "--fast") {
        Pacing::FAST
    } else {
        Pacing::REALISTIC
    };
    let report = token::scan_default();
    let mut out = io::stdout().lock();

    let _ = writeln!(
        out,
        "Discord-Quest-GTK {} — локальный скан",
        env!("CARGO_PKG_VERSION")
    );
    let _ = writeln!(out, "Проверено каталогов: {}", report.profiles_checked);

    let _ = writeln!(out, "\nКлиенты:");
    if report.clients.is_empty() {
        let _ = writeln!(out, "  ничего не найдено");
    }
    for client in &report.clients {
        let storage = client
            .storage
            .as_ref()
            .map(|path| path.display().to_string())
            .unwrap_or_else(|| "нет Local Storage".to_string());
        let _ = writeln!(
            out,
            "  {:<20} {:<8} токенов: {:<3} {}",
            client.client.label(),
            client.install.label(),
            client.tokens,
            storage
        );
    }

    let _ = writeln!(out, "\nАккаунты:");
    if report.accounts.is_empty() {
        let _ = writeln!(out, "  не найдено");
    }
    for account in &report.accounts {
        let who = account
            .user_id
            .map(|id| id.to_string())
            .unwrap_or_else(|| "неизвестный id".to_string());
        let clients: Vec<&str> = account
            .sources
            .iter()
            .map(|source| source.client.label())
            .collect();
        let _ = writeln!(
            out,
            "  • {who}  ({})  токен длиной {} символов",
            clients.join(", "),
            account.token.length()
        );
        let mut display_name = None;
        if verify || list_quests || run_quests {
            match crate::core::api::verify(&account.token) {
                Ok(identity) => {
                    let _ = writeln!(
                        out,
                        "      проверен: {} ({})",
                        identity.display_name(),
                        identity.username
                    );
                    display_name = Some(identity.display_name());
                }
                Err(err) => {
                    let _ = writeln!(out, "      ошибка: {}", err.message());
                    continue;
                }
            }
        }
        if list_quests {
            list_account_quests(&mut out, account);
        }
        if run_quests {
            drop(out);
            run_account_quests(account, only.clone(), display_name, pacing);
            out = io::stdout().lock();
        }
    }

    if !verify && !list_quests && !run_quests {
        let _ = writeln!(
            out,
            "\nТокены не показываются. Для проверки: --scan --verify"
        );
    }
    let _ = out.flush();
    ExitCode::SUCCESS
}

fn list_account_quests(out: &mut impl Write, account: &Account) {
    let api = match DiscordApi::new(account.token.clone()) {
        Ok(api) => api,
        Err(error) => {
            let _ = writeln!(out, "      квесты: {}", error.message());
            return;
        }
    };
    let feed = match api.fetch_quests() {
        Ok(feed) => feed,
        Err(error) => {
            let _ = writeln!(out, "      квесты: {}", error.message());
            return;
        }
    };

    let _ = writeln!(
        out,
        "      квестов: {} (недоступных аккаунту: {})",
        feed.quests.len(),
        feed.excluded_quests.len()
    );
    for quest in &feed.quests {
        if quest.preview {
            continue;
        }
        let Some(choice) = quest.best_task() else {
            continue;
        };
        let status = quest.status();
        let value = quest.progress_value(&choice.name);
        let state = if status.is_some_and(|status| status.is_claimed()) {
            "получено"
        } else if status.is_some_and(|status| status.is_completed()) {
            "выполнен"
        } else if quest.is_expired() {
            "истёк"
        } else if choice.strategy.is_supported() {
            "доступен"
        } else {
            "пропуск"
        };
        let detail = match choice.strategy {
            Strategy::Unsupported(reason) => format!(" — {reason}"),
            _ => String::new(),
        };
        let _ = writeln!(
            out,
            "        {:<24} {:<12} {:>6.0}/{:<6.0} {:<10}{}{}",
            truncate(&quest.display_name(), 24),
            choice.strategy.label(),
            value,
            choice.target,
            state,
            quest.reward_name().unwrap_or_else(|| "—".into()),
            detail
        );
    }
}

fn run_account_quests(
    account: &Account,
    only: Option<String>,
    display_name: Option<String>,
    pacing: Pacing,
) {
    let Some(user_id) = account.user_id else {
        println!("      выполнение: нет user id");
        return;
    };
    let stop = Arc::new(AtomicBool::new(false));
    // The engine is chatty on purpose; the terminal only wants a line when the
    // state changes or a minute of progress has passed.
    let seen = std::cell::RefCell::new(HashMap::<String, (QuestState, i64)>::new());

    engine::run(
        RunConfig {
            account_key: account.key.clone(),
            token: account.token.clone(),
            user_id: user_id.to_string(),
            display_name: display_name.unwrap_or_else(|| account.display_name()),
            claim_rewards: true,
            respect_suspension: true,
            run_desktop: true,
            run_video: true,
            run_activity: true,
            only_orbs: false,
            only_quest: only,
            pacing,
            stop,
        },
        move |event| match event {
            EngineEvent::Log(entry) => {
                println!("      {}", entry.text);
                let _ = io::stdout().flush();
            }
            EngineEvent::Snapshot { quests, .. } => report(&seen, quests),
            EngineEvent::Progress { quest, .. } => report(&seen, vec![*quest]),
            EngineEvent::Finished { .. } => {
                println!("      проход по аккаунту завершён");
                let _ = io::stdout().flush();
            }
        },
    );
}

fn report(seen: &std::cell::RefCell<HashMap<String, (QuestState, i64)>>, quests: Vec<QuestView>) {
    for quest in quests {
        // One line per state change or per minute of progress.
        let bucket = quest.value.floor() as i64 / 60;
        {
            let mut seen = seen.borrow_mut();
            if let Some(last) = seen.get(&quest.id) {
                if *last == (quest.state, bucket) {
                    continue;
                }
            }
            seen.insert(quest.id.clone(), (quest.state, bucket));
        }
        println!(
            "      · {} — {} ({})",
            truncate(&quest.name, 28),
            quest.state.label(),
            quest.progress_text()
        );
        let _ = io::stdout().flush();
    }
}

fn truncate(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        return text.to_string();
    }
    let mut short: String = text.chars().take(limit.saturating_sub(1)).collect();
    short.push('…');
    short
}
