//! Native Russian / English localization for the entire application.
//!
//! Zero external dependencies: every UI label, status, strategy name and
//! diagnostic message lives here as a typed helper on [`Lang`].

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    Ru,
    #[default]
    En,
}

impl Lang {
    pub fn from_system() -> Self {
        let env = std::env::var("LC_ALL")
            .or_else(|_| std::env::var("LANG"))
            .unwrap_or_default()
            .to_ascii_lowercase();
        if env.starts_with("ru") {
            Self::Ru
        } else {
            Self::En
        }
    }

    pub fn index(self) -> u32 {
        match self {
            Self::Ru => 0,
            Self::En => 1,
        }
    }

    pub fn from_index(index: u32) -> Self {
        match index {
            1 => Self::En,
            _ => Self::Ru,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Ru => "Русский",
            Self::En => "English",
        }
    }
}

pub fn pick<'a>(lang: Lang, ru: &'a str, en: &'a str) -> &'a str {
    match lang {
        Lang::Ru => ru,
        Lang::En => en,
    }
}

pub fn app_title(lang: Lang) -> &'static str {
    pick(lang, "Discord Quests", "Discord Quests")
}

pub fn tab_quests(lang: Lang) -> &'static str {
    pick(lang, "Квесты", "Quests")
}

pub fn tab_accounts(lang: Lang) -> &'static str {
    pick(lang, "Аккаунты", "Accounts")
}

pub fn tab_log(lang: Lang) -> &'static str {
    pick(lang, "Журнал", "Log")
}

pub fn tab_settings(lang: Lang) -> &'static str {
    pick(lang, "Настройки", "Settings")
}

pub fn status_ready(lang: Lang) -> &'static str {
    pick(lang, "Готово", "Ready")
}

pub fn status_scanning(lang: Lang) -> &'static str {
    pick(lang, "Сканирую профили клиентов…", "Scanning client profiles…")
}

pub fn status_scan_summary(lang: Lang, accounts: usize, clients: usize) -> String {
    match lang {
        Lang::Ru => format!("Аккаунтов: {accounts} · клиентов с сессией: {clients}"),
        Lang::En => format!("Accounts: {accounts} · active clients: {clients}"),
    }
}

pub fn status_verifying(lang: Lang, done: usize, total: usize) -> String {
    match lang {
        Lang::Ru => format!("Проверяю токены: {done} из {total}"),
        Lang::En => format!("Verifying tokens: {done} of {total}"),
    }
}

pub fn status_verify_done(lang: Lang, valid: usize) -> String {
    match lang {
        Lang::Ru => format!("Проверка завершена · действительных токенов: {valid}"),
        Lang::En => format!("Verification complete · valid tokens: {valid}"),
    }
}

pub fn status_fetching_quests(lang: Lang) -> &'static str {
    pick(lang, "Загружаю список квестов…", "Fetching quests…")
}

pub fn status_quests_loaded(lang: Lang, total: usize) -> String {
    match lang {
        Lang::Ru => format!("Квестов загружено: {total}"),
        Lang::En => format!("Quests loaded: {total}"),
    }
}

pub fn status_running_accounts(lang: Lang, count: usize) -> String {
    match lang {
        Lang::Ru => format!("Квесты: запущено аккаунтов — {count}"),
        Lang::En => format!("Quests: running accounts — {count}"),
    }
}

pub fn status_remaining_accounts(lang: Lang, count: usize) -> String {
    match lang {
        Lang::Ru => format!("Квесты: осталось аккаунтов — {count}"),
        Lang::En => format!("Quests: remaining accounts — {count}"),
    }
}

pub fn status_no_valid_accounts(lang: Lang) -> &'static str {
    pick(
        lang,
        "Нет проверенных аккаунтов для выполнения квестов",
        "No verified accounts available to run quests",
    )
}

pub fn status_stopping(lang: Lang) -> &'static str {
    pick(lang, "Останавливаю выполнение квестов…", "Stopping quest execution…")
}

pub fn status_claiming(lang: Lang) -> &'static str {
    pick(lang, "Получаю награду…", "Claiming reward…")
}

pub fn status_pass_finished(lang: Lang) -> &'static str {
    pick(lang, "Квесты: проход завершён", "Quests: pass finished")
}

pub fn tooltip_verify(lang: Lang) -> &'static str {
    pick(
        lang,
        "Проверить токены через Discord (GET /users/@me)",
        "Verify tokens via Discord (GET /users/@me)",
    )
}

pub fn tooltip_rescan(lang: Lang) -> &'static str {
    pick(
        lang,
        "Просканировать профили клиентов заново",
        "Rescan local client profiles",
    )
}

pub fn tooltip_run_all(lang: Lang) -> &'static str {
    pick(
        lang,
        "Выполнить все доступные квесты на проверенных аккаунтах",
        "Run all available quests on verified accounts",
    )
}

pub fn tooltip_stop_all(lang: Lang) -> &'static str {
    pick(lang, "Остановить выполнение квестов", "Stop running quests")
}

pub fn quests_controls_title(lang: Lang) -> &'static str {
    pick(lang, "Автоматизация", "Automation")
}

pub fn quests_controls_desc(lang: Lang) -> &'static str {
    pick(
        lang,
        "Квесты выполняются последовательно на каждом аккаунте.",
        "Quests run sequentially per account.",
    )
}

pub fn switch_auto_title(lang: Lang) -> &'static str {
    pick(lang, "Выполнять автоматически", "Auto-complete quests")
}

pub fn switch_auto_sub(lang: Lang) -> &'static str {
    pick(
        lang,
        "Запускать доступные квесты сразу после проверки токенов",
        "Start available quests right after token verification",
    )
}

pub fn switch_claim_title(lang: Lang) -> &'static str {
    pick(lang, "Забирать награды", "Auto-claim rewards")
}

pub fn switch_claim_sub(lang: Lang) -> &'static str {
    pick(
        lang,
        "Автоматически забирать награду после завершения квеста",
        "Automatically claim the reward once Discord marks it complete",
    )
}

pub fn switch_pacing_title(lang: Lang) -> &'static str {
    pick(lang, "Реалистичный темп", "Realistic pacing")
}

pub fn switch_pacing_sub(lang: Lang) -> &'static str {
    pick(
        lang,
        "Случайные паузы между квестами и плавающий интервал ударов",
        "Random delays between quests and jittered heartbeat intervals",
    )
}

pub fn filter_title(lang: Lang) -> &'static str {
    pick(lang, "Фильтр квестов", "Quest filter")
}

pub fn filter_all(lang: Lang) -> &'static str {
    pick(lang, "Все", "All")
}

pub fn filter_available(lang: Lang) -> &'static str {
    pick(lang, "Доступные", "Available")
}

pub fn filter_completed(lang: Lang) -> &'static str {
    pick(lang, "Завершённые", "Completed")
}

pub fn refresh_quests_title(lang: Lang) -> &'static str {
    pick(lang, "Лента квестов", "Quest feed")
}

pub fn refresh_quests_sub(lang: Lang) -> &'static str {
    pick(
        lang,
        "Обновить список квестов с discord.com",
        "Reload current quests from discord.com",
    )
}

pub fn btn_refresh(lang: Lang) -> &'static str {
    pick(lang, "Обновить", "Refresh")
}

pub fn btn_run(lang: Lang) -> &'static str {
    pick(lang, "Выполнить", "Run")
}

pub fn btn_stop(lang: Lang) -> &'static str {
    pick(lang, "Остановить", "Stop")
}

pub fn btn_load_quests(lang: Lang) -> &'static str {
    pick(lang, "Загрузить квесты", "Load quests")
}

pub fn btn_rescan(lang: Lang) -> &'static str {
    pick(lang, "Сканировать ещё раз", "Scan again")
}

pub fn btn_scan_now(lang: Lang) -> &'static str {
    pick(lang, "Сканировать", "Scan")
}

pub fn btn_clear_log(lang: Lang) -> &'static str {
    pick(lang, "Очистить журнал", "Clear log")
}

pub fn quests_empty_title(lang: Lang) -> &'static str {
    pick(lang, "Квестов пока нет", "No quests yet")
}

pub fn quests_empty_desc(lang: Lang) -> &'static str {
    pick(
        lang,
        "Проверьте токены во вкладке «Аккаунты» или загрузите ленту квестов.",
        "Verify tokens in the Accounts tab or load the quest feed.",
    )
}

pub fn accounts_empty_title(lang: Lang) -> &'static str {
    pick(lang, "Аккаунты не найдены", "No accounts found")
}

pub fn accounts_empty_desc(lang: Lang) -> &'static str {
    pick(
        lang,
        "Приложение ищет сессии Discord, Vesktop, Equibop, ArmCord, Legcord и других форков в XDG, Flatpak и Snap.",
        "Scans Discord, Vesktop, Equibop, ArmCord, Legcord and forks across XDG, Flatpak and Snap.",
    )
}

pub fn account_quests_desc(lang: Lang, total: usize, available: usize) -> String {
    match lang {
        Lang::Ru => format!("{total} квестов · доступно: {available}"),
        Lang::En => format!("{total} quests · available: {available}"),
    }
}

pub fn tooltip_run_single(lang: Lang) -> &'static str {
    pick(lang, "Выполнить только этот квест", "Run only this quest")
}

pub fn tooltip_claim_reward(lang: Lang) -> &'static str {
    pick(lang, "Забрать награду", "Claim reward")
}

pub fn strategy_label(lang: Lang, strategy: crate::core::quest::Strategy) -> &'static str {
    use crate::core::quest::Strategy;
    match strategy {
        Strategy::Video => pick(lang, "видео", "video"),
        Strategy::Desktop => pick(lang, "игра на ПК", "desktop game"),
        Strategy::Stream => pick(lang, "стрим на ПК", "desktop stream"),
        Strategy::Activity => pick(lang, "активность", "activity"),
        Strategy::Unsupported(_) => pick(lang, "недоступно", "unsupported"),
    }
}

pub fn state_label(lang: Lang, state: crate::core::engine::QuestState) -> &'static str {
    use crate::core::engine::QuestState;
    match state {
        QuestState::Available => pick(lang, "доступен", "available"),
        QuestState::Running => pick(lang, "выполняется", "running"),
        QuestState::Completed => pick(lang, "выполнен", "completed"),
        QuestState::Claimed => pick(lang, "получено", "claimed"),
        QuestState::Expired => pick(lang, "истёк", "expired"),
        QuestState::Skipped => pick(lang, "пропущен", "skipped"),
        QuestState::Failed => pick(lang, "ошибка", "failed"),
    }
}

pub fn reward_prefix(lang: Lang, reward: &str) -> String {
    match lang {
        Lang::Ru => format!("награда: {reward}"),
        Lang::En => format!("reward: {reward}"),
    }
}

pub fn expires_label(lang: Lang, secs: i64) -> String {
    if secs >= 86_400 {
        let d = secs / 86_400;
        match lang {
            Lang::Ru => format!("осталось {d} дн."),
            Lang::En => format!("{d}d left"),
        }
    } else if secs > 0 {
        let h = (secs / 3_600).max(1);
        match lang {
            Lang::Ru => format!("осталось {h} ч."),
            Lang::En => format!("{h}h left"),
        }
    } else {
        pick(lang, "истёк", "expired").to_string()
    }
}

pub fn accounts_group_title(lang: Lang) -> &'static str {
    pick(lang, "Аккаунты", "Accounts")
}

pub fn accounts_group_desc(lang: Lang) -> &'static str {
    pick(
        lang,
        "Одна карточка на аккаунт. Токен читается с диска в память и не сохраняется.",
        "One card per account. Tokens stay in memory only and are never written to disk.",
    )
}

pub fn clients_group_title(lang: Lang) -> &'static str {
    pick(lang, "Клиенты Discord", "Discord Clients")
}

pub fn clients_group_desc(lang: Lang, checked: usize) -> String {
    match lang {
        Lang::Ru => format!("Проверено каталогов: {checked} · XDG, Flatpak, Snap"),
        Lang::En => format!("Directories checked: {checked} · XDG, Flatpak, Snap"),
    }
}

pub fn verify_badge(lang: Lang, v: crate::core::token::Verification) -> &'static str {
    use crate::core::token::Verification;
    match v {
        Verification::Unknown => pick(lang, "не проверен", "unverified"),
        Verification::Valid => pick(lang, "подтверждён", "verified"),
        Verification::Invalid => pick(lang, "недействителен", "invalid"),
        Verification::Error => pick(lang, "ошибка проверки", "check failed"),
    }
}

pub fn tooltip_verify_account(lang: Lang) -> &'static str {
    pick(
        lang,
        "Проверить этот токен через Discord",
        "Verify this token with Discord",
    )
}

pub fn token_row_title(lang: Lang) -> &'static str {
    pick(lang, "Токен", "Token")
}

pub fn token_row_sub(lang: Lang, len: usize) -> String {
    match lang {
        Lang::Ru => format!("в памяти · {len} символов · на диск не пишется"),
        Lang::En => format!("in memory · {len} chars · never written to disk"),
    }
}

pub fn profile_updated_title(lang: Lang) -> &'static str {
    pick(lang, "Профиль обновлён", "Profile updated")
}

pub fn client_tokens_count(lang: Lang, count: usize) -> String {
    match lang {
        Lang::Ru => format!("токенов: {count}"),
        Lang::En => format!("tokens: {count}"),
    }
}

pub fn client_encrypted_hint(lang: Lang) -> &'static str {
    pick(
        lang,
        "значение зашифровано (нужен Secret Service)",
        "value encrypted (requires Secret Service)",
    )
}

pub fn settings_appearance_title(lang: Lang) -> &'static str {
    pick(lang, "Внешний вид и язык", "Appearance & Language")
}

pub fn settings_language_title(lang: Lang) -> &'static str {
    pick(lang, "Язык интерфейса", "Interface language")
}

pub fn settings_language_sub(lang: Lang) -> &'static str {
    pick(
        lang,
        "Переключается мгновенно без перезапуска",
        "Switches immediately without restarting",
    )
}

pub fn settings_theme_title(lang: Lang) -> &'static str {
    pick(lang, "Тема оформления", "Color scheme")
}

pub fn settings_theme_system(lang: Lang) -> &'static str {
    pick(lang, "Системная", "System")
}

pub fn settings_theme_light(lang: Lang) -> &'static str {
    pick(lang, "Светлая", "Light")
}

pub fn settings_theme_dark(lang: Lang) -> &'static str {
    pick(lang, "Тёмная", "Dark")
}

pub fn settings_discovery_title(lang: Lang) -> &'static str {
    pick(lang, "Обнаружение", "Discovery")
}

pub fn settings_discovery_desc(lang: Lang) -> &'static str {
    pick(
        lang,
        "Скан читает только локальные файлы клиентов. Сеть нужна лишь для проверки токена.",
        "Scanning only reads local client files. Network is only used for token verification.",
    )
}

pub fn settings_verify_start_title(lang: Lang) -> &'static str {
    pick(lang, "Проверять токены при запуске", "Verify tokens on startup")
}

pub fn settings_verify_start_sub(lang: Lang) -> &'static str {
    pick(
        lang,
        "Один GET /users/@me на аккаунт: имя, аватар, статус сессии",
        "One GET /users/@me per account: name, avatar, session status",
    )
}

pub fn settings_show_paths_title(lang: Lang) -> &'static str {
    pick(lang, "Показывать пути профилей", "Show profile paths")
}

pub fn settings_show_paths_sub(lang: Lang) -> &'static str {
    pick(
        lang,
        "Путь к Local Storage в карточке аккаунта и списке клиентов",
        "Local Storage path in account cards and client rows",
    )
}

pub fn settings_rescan_title(lang: Lang) -> &'static str {
    pick(lang, "Пересканировать сейчас", "Rescan now")
}

pub fn settings_rescan_sub(lang: Lang) -> &'static str {
    pick(
        lang,
        "Заново обойти XDG-конфиг, Flatpak и Snap",
        "Walk XDG config, Flatpak and Snap directories again",
    )
}

pub fn settings_privacy_title(lang: Lang) -> &'static str {
    pick(lang, "Приватность и безопасность", "Privacy & Safety")
}

pub fn settings_privacy_mem_title(lang: Lang) -> &'static str {
    pick(lang, "Токены не покидают память", "Tokens stay in memory")
}

pub fn settings_privacy_mem_sub(lang: Lang) -> &'static str {
    pick(
        lang,
        "Токен живёт в Zeroizing<String> и обнуляется при выходе. В конфиг и журнал он не попадает.",
        "Tokens live in Zeroizing<String> and are wiped on exit. Never saved to config or logs.",
    )
}

pub fn settings_privacy_risk_title(lang: Lang) -> &'static str {
    pick(lang, "Свой аккаунт — свои риски", "Your account, your risk")
}

pub fn settings_privacy_risk_sub(lang: Lang) -> &'static str {
    pick(
        lang,
        "Автоматизация квестов нарушает ToS Discord. Используйте реалистичный темп и не злоупотребляйте.",
        "Quest automation violates Discord ToS. Use realistic pacing and avoid excessive bursts.",
    )
}

pub fn settings_about_title(lang: Lang) -> &'static str {
    pick(lang, "О приложении", "About")
}

pub fn settings_version_title(lang: Lang) -> &'static str {
    pick(lang, "Версия и лицензия", "Version & License")
}

pub fn settings_tray_title(lang: Lang) -> &'static str {
    pick(lang, "Системный трей и автозапуск", "System Tray & Autostart")
}

pub fn settings_minimize_tray_title(lang: Lang) -> &'static str {
    pick(lang, "Сворачивать в трей при закрытии", "Minimize to tray on close")
}

pub fn settings_minimize_tray_sub(lang: Lang) -> &'static str {
    pick(
        lang,
        "Закрытие окна скрывает приложение в системный трей",
        "Closing the window keeps the app running in the system tray",
    )
}

pub fn settings_start_minimized_title(lang: Lang) -> &'static str {
    pick(lang, "Запускать свёрнутым в трей", "Start minimized to tray")
}

pub fn settings_start_minimized_sub(lang: Lang) -> &'static str {
    pick(
        lang,
        "Не показывать главное окно при старте",
        "Hide the main window on startup",
    )
}

pub fn settings_autostart_title(lang: Lang) -> &'static str {
    pick(lang, "Автозапуск при входе", "Launch on login")
}

pub fn settings_autostart_sub(lang: Lang) -> &'static str {
    pick(
        lang,
        "Создаёт desktop-файл в ~/.config/autostart",
        "Creates an autostart entry in ~/.config/autostart",
    )
}

pub fn tray_show_hide(lang: Lang) -> &'static str {
    pick(lang, "Показать / Скрыть", "Show / Hide")
}

pub fn tray_run_quests(lang: Lang) -> &'static str {
    pick(lang, "Выполнить квесты", "Run Quests")
}

pub fn tray_quit(lang: Lang) -> &'static str {
    pick(lang, "Выход", "Quit")
}

pub fn log_empty_title(lang: Lang) -> &'static str {
    pick(lang, "Журнал пуст", "Log is empty")
}

pub fn log_empty_desc(lang: Lang) -> &'static str {
    pick(
        lang,
        "События сканирования, проверки токенов и выполнения квестов появятся здесь.",
        "Scan results, token checks, and quest progress events will appear here.",
    )
}
