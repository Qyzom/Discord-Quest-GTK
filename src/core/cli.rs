//! Headless entry point: `discord-quest-gtk --scan [--verify]`.
//!
//! Exists so discovery can be tested, scripted and shown in a terminal without a
//! display server. It prints the same information the account page does, minus
//! anything secret.

use std::io::{self, Write};
use std::process::ExitCode;

use crate::core::api;
use crate::core::token;

pub fn run_scan() -> ExitCode {
    let verify = std::env::args().skip(1).any(|arg| arg == "--verify");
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
        if verify {
            match api::verify(&account.token) {
                Ok(identity) => {
                    let _ = writeln!(
                        out,
                        "      проверен: {} ({})",
                        identity.display_name(),
                        identity.username
                    );
                }
                Err(err) => {
                    let _ = writeln!(out, "      ошибка: {}", err.message());
                }
            }
        }
    }

    if !verify {
        let _ = writeln!(
            out,
            "\nТокены не показываются. Для проверки: --scan --verify"
        );
    }
    let _ = out.flush();
    ExitCode::SUCCESS
}
