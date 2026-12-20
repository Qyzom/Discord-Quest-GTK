//! Native 7-language localization: English (default), Russian, Ukrainian,
//! German, Spanish, French, and Simplified Chinese.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    #[default]
    En,
    Ru,
    Uk,
    De,
    Es,
    Fr,
    Zh,
}

impl Lang {
    pub const ALL: [Self; 7] = [
        Self::En,
        Self::Ru,
        Self::Uk,
        Self::De,
        Self::Es,
        Self::Fr,
        Self::Zh,
    ];

    pub fn from_system() -> Self {
        let env = std::env::var("LC_ALL")
            .or_else(|_| std::env::var("LANG"))
            .unwrap_or_default()
            .to_ascii_lowercase();
        if env.starts_with("ru") {
            Self::Ru
        } else if env.starts_with("uk") {
            Self::Uk
        } else if env.starts_with("de") {
            Self::De
        } else if env.starts_with("es") {
            Self::Es
        } else if env.starts_with("fr") {
            Self::Fr
        } else if env.starts_with("zh") {
            Self::Zh
        } else {
            Self::En
        }
    }

    pub fn index(self) -> u32 {
        match self {
            Self::En => 0,
            Self::Ru => 1,
            Self::Uk => 2,
            Self::De => 3,
            Self::Es => 4,
            Self::Fr => 5,
            Self::Zh => 6,
        }
    }

    pub fn from_index(index: u32) -> Self {
        match index {
            1 => Self::Ru,
            2 => Self::Uk,
            3 => Self::De,
            4 => Self::Es,
            5 => Self::Fr,
            6 => Self::Zh,
            _ => Self::En,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::Ru => "Русский",
            Self::Uk => "Українська",
            Self::De => "Deutsch",
            Self::Es => "Español",
            Self::Fr => "Français",
            Self::Zh => "中文",
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn t<'a>(
    lang: Lang,
    en: &'a str,
    ru: &'a str,
    uk: &'a str,
    de: &'a str,
    es: &'a str,
    fr: &'a str,
    zh: &'a str,
) -> &'a str {
    match lang {
        Lang::En => en,
        Lang::Ru => ru,
        Lang::Uk => uk,
        Lang::De => de,
        Lang::Es => es,
        Lang::Fr => fr,
        Lang::Zh => zh,
    }
}

pub fn app_title(_lang: Lang) -> &'static str {
    "QQuests"
}

pub fn tab_quests(lang: Lang) -> &'static str {
    t(
        lang,
        "Quests",
        "Квесты",
        "Квести",
        "Quests",
        "Misiones",
        "Quêtes",
        "任务",
    )
}

pub fn tab_accounts(lang: Lang) -> &'static str {
    t(
        lang,
        "Accounts",
        "Аккаунты",
        "Акаунти",
        "Konten",
        "Cuentas",
        "Comptes",
        "账号",
    )
}

pub fn tab_log(lang: Lang) -> &'static str {
    t(
        lang,
        "Log",
        "Журнал",
        "Журнал",
        "Protokoll",
        "Registro",
        "Journal",
        "日志",
    )
}

pub fn tab_settings(lang: Lang) -> &'static str {
    t(
        lang,
        "Settings",
        "Настройки",
        "Налаштування",
        "Einstellungen",
        "Ajustes",
        "Paramètres",
        "设置",
    )
}

pub fn status_ready(lang: Lang) -> &'static str {
    t(
        lang,
        "Ready",
        "Готово",
        "Готово",
        "Bereit",
        "Listo",
        "Prêt",
        "就绪",
    )
}

pub fn status_scanning(lang: Lang) -> &'static str {
    t(
        lang,
        "Scanning client profiles…",
        "Сканирую профили клиентов…",
        "Сканування профілів клієнтів…",
        "Client-Profile werden durchsucht…",
        "Escaneando perfiles de clientes…",
        "Analyse des profils clients…",
        "正在扫描客户端配置…",
    )
}

pub fn status_scan_summary(lang: Lang, accounts: usize, clients: usize) -> String {
    match lang {
        Lang::En => format!("Accounts: {accounts} · active clients: {clients}"),
        Lang::Ru => format!("Аккаунтов: {accounts} · клиентов с сессией: {clients}"),
        Lang::Uk => format!("Акаунтів: {accounts} · активних клієнтів: {clients}"),
        Lang::De => format!("Konten: {accounts} · aktive Clients: {clients}"),
        Lang::Es => format!("Cuentas: {accounts} · clientes activos: {clients}"),
        Lang::Fr => format!("Comptes : {accounts} · clients actifs : {clients}"),
        Lang::Zh => format!("账号：{accounts} · 活跃客户端：{clients}"),
    }
}

pub fn status_verifying(lang: Lang, done: usize, total: usize) -> String {
    match lang {
        Lang::En => format!("Verifying tokens: {done} of {total}"),
        Lang::Ru => format!("Проверяю токены: {done} из {total}"),
        Lang::Uk => format!("Перевірка токенів: {done} з {total}"),
        Lang::De => format!("Token werden geprüft: {done} von {total}"),
        Lang::Es => format!("Verificando tokens: {done} de {total}"),
        Lang::Fr => format!("Vérification des jetons : {done} sur {total}"),
        Lang::Zh => format!("正在验证令牌：{done} / {total}"),
    }
}

pub fn status_verify_done(lang: Lang, valid: usize) -> String {
    match lang {
        Lang::En => format!("Verification complete · valid tokens: {valid}"),
        Lang::Ru => format!("Проверка завершена · действительных токенов: {valid}"),
        Lang::Uk => format!("Перевірку завершено · дійсних токенів: {valid}"),
        Lang::De => format!("Prüfung abgeschlossen · gültige Token: {valid}"),
        Lang::Es => format!("Verificación completa · tokens válidos: {valid}"),
        Lang::Fr => format!("Vérification terminée · jetons valides : {valid}"),
        Lang::Zh => format!("验证完成 · 有效令牌：{valid}"),
    }
}

pub fn status_fetching_quests(lang: Lang) -> &'static str {
    t(
        lang,
        "Fetching quests…",
        "Загружаю список квестов…",
        "Завантаження квестів…",
        "Quests werden geladen…",
        "Cargando misiones…",
        "Chargement des quêtes…",
        "正在获取任务…",
    )
}

pub fn status_quests_loaded(lang: Lang, total: usize) -> String {
    match lang {
        Lang::En => format!("Quests loaded: {total}"),
        Lang::Ru => format!("Квестов загружено: {total}"),
        Lang::Uk => format!("Квестів завантажено: {total}"),
        Lang::De => format!("Quests geladen: {total}"),
        Lang::Es => format!("Misiones cargadas: {total}"),
        Lang::Fr => format!("Quêtes chargées : {total}"),
        Lang::Zh => format!("已加载任务：{total}"),
    }
}

pub fn status_running_accounts(lang: Lang, count: usize) -> String {
    match lang {
        Lang::En => format!("Quests: running accounts — {count}"),
        Lang::Ru => format!("Квесты: запущено аккаунтов — {count}"),
        Lang::Uk => format!("Квести: запущено акаунтів — {count}"),
        Lang::De => format!("Quests: aktive Konten — {count}"),
        Lang::Es => format!("Misiones: cuentas activas — {count}"),
        Lang::Fr => format!("Quêtes : comptes en cours — {count}"),
        Lang::Zh => format!("任务：运行中账号 — {count}"),
    }
}

pub fn status_remaining_accounts(lang: Lang, count: usize) -> String {
    match lang {
        Lang::En => format!("Quests: remaining accounts — {count}"),
        Lang::Ru => format!("Квесты: осталось аккаунтов — {count}"),
        Lang::Uk => format!("Квести: залишилось акаунтів — {count}"),
        Lang::De => format!("Quests: verbleibende Konten — {count}"),
        Lang::Es => format!("Misiones: cuentas restantes — {count}"),
        Lang::Fr => format!("Quêtes : comptes restants — {count}"),
        Lang::Zh => format!("任务：剩余账号 — {count}"),
    }
}

pub fn status_no_valid_accounts(lang: Lang) -> &'static str {
    t(
        lang,
        "No verified accounts available to run quests",
        "Нет проверенных аккаунтов для выполнения квестов",
        "Немає підтверджених акаунтів для виконання квестів",
        "Keine bestätigten Konten für Quests verfügbar",
        "No hay cuentas verificadas para ejecutar misiones",
        "Aucun compte vérifié disponible pour les quêtes",
        "没有可用于执行任务的已验证账号",
    )
}

pub fn status_stopping(lang: Lang) -> &'static str {
    t(
        lang,
        "Stopping quest execution…",
        "Останавливаю выполнение квестов…",
        "Зупинка виконання квестів…",
        "Quest-Ausführung wird gestoppt…",
        "Deteniendo ejecución de misiones…",
        "Arrêt des quêtes…",
        "正在停止任务执行…",
    )
}

pub fn status_claiming(lang: Lang) -> &'static str {
    t(
        lang,
        "Claiming reward…",
        "Получаю награду…",
        "Отримання нагороди…",
        "Belohnung wird abgeholt…",
        "Reclamando recompensa…",
        "Récupération de la récompense…",
        "正在领取奖励…",
    )
}

pub fn status_pass_finished(lang: Lang) -> &'static str {
    t(
        lang,
        "Quests: pass finished",
        "Квесты: проход завершён",
        "Квести: прохід завершено",
        "Quests: Durchlauf beendet",
        "Misiones: ciclo finalizado",
        "Quêtes : passe terminée",
        "任务：本轮已完成",
    )
}

pub fn tooltip_verify(lang: Lang) -> &'static str {
    t(
        lang,
        "Verify tokens via Discord (GET /users/@me)",
        "Проверить токены через Discord (GET /users/@me)",
        "Перевірити токени через Discord (GET /users/@me)",
        "Token über Discord prüfen (GET /users/@me)",
        "Verificar tokens con Discord (GET /users/@me)",
        "Vérifier les jetons via Discord (GET /users/@me)",
        "通过 Discord 验证令牌 (GET /users/@me)",
    )
}

pub fn tooltip_rescan(lang: Lang) -> &'static str {
    t(
        lang,
        "Rescan local client profiles",
        "Просканировать профили клиентов заново",
        "Пересканувати локальні профілі клієнтів",
        "Lokale Client-Profile erneut scannen",
        "Volver a escanear perfiles locales",
        "Réanalyser les profils clients locaux",
        "重新扫描本地客户端配置",
    )
}

pub fn tooltip_run_all(lang: Lang) -> &'static str {
    t(
        lang,
        "Run all available quests on verified accounts",
        "Выполнить все доступные квесты на проверенных аккаунтах",
        "Виконати всі доступні квести на підтверджених акаунтах",
        "Alle verfügbaren Quests auf bestätigten Konten starten",
        "Ejecutar todas las misiones disponibles",
        "Lancer toutes les quêtes disponibles",
        "在已验证账号上运行所有可用任务",
    )
}

pub fn tooltip_stop_all(lang: Lang) -> &'static str {
    t(
        lang,
        "Stop running quests",
        "Остановить выполнение квестов",
        "Зупинити виконання квестів",
        "Laufende Quests stoppen",
        "Detener misiones en curso",
        "Arrêter les quêtes en cours",
        "停止正在运行的任务",
    )
}

pub fn quests_controls_title(lang: Lang) -> &'static str {
    t(
        lang,
        "Automation",
        "Автоматизация",
        "Автоматизація",
        "Automatisierung",
        "Automatización",
        "Automatisation",
        "自动化",
    )
}

pub fn quests_controls_desc(lang: Lang) -> &'static str {
    t(
        lang,
        "Quests run sequentially per account.",
        "Квесты выполняются последовательно на каждом аккаунте.",
        "Квести виконуються послідовно для кожного акаунта.",
        "Quests laufen nacheinander pro Konto.",
        "Las misiones se ejecutan en secuencia por cuenta.",
        "Les quêtes s'exécutent séquentiellement par compte.",
        "每个账号按顺序执行任务。",
    )
}

pub fn switch_auto_title(lang: Lang) -> &'static str {
    t(
        lang,
        "Auto-complete quests",
        "Выполнять автоматически",
        "Виконувати автоматично",
        "Quests automatisch abschließen",
        "Completar misiones automáticamente",
        "Compléter automatiquement",
        "自动完成任务",
    )
}

pub fn switch_auto_sub(lang: Lang) -> &'static str {
    t(
        lang,
        "Start available quests right after token verification",
        "Запускать доступные квесты сразу после проверки токенов",
        "Запускати доступні квести одразу після перевірки токенів",
        "Verfügbare Quests direkt nach der Token-Prüfung starten",
        "Iniciar misiones disponibles tras verificar los tokens",
        "Lancer les quêtes après la vérification des jetons",
        "验证令牌后立即开始可用任务",
    )
}

pub fn switch_claim_title(lang: Lang) -> &'static str {
    t(
        lang,
        "Auto-claim rewards",
        "Забирать награды",
        "Забирати нагороди",
        "Belohnungen automatisch abholen",
        "Reclamar recompensas automáticamente",
        "Réclamer les récompenses automatiquement",
        "自动领取奖励",
    )
}

pub fn switch_claim_sub(lang: Lang) -> &'static str {
    t(
        lang,
        "Automatically claim the reward once Discord marks it complete",
        "Автоматически забирать награду после завершения квеста",
        "Автоматично забирати нагороду після завершення квесту",
        "Belohnung automatisch abholen, sobald die Quest fertig ist",
        "Reclamar la recompensa cuando Discord marque la misión completa",
        "Réclamer la récompense dès que la quête est terminée",
        "任务完成后自动领取奖励",
    )
}

pub fn switch_pacing_title(lang: Lang) -> &'static str {
    t(
        lang,
        "Realistic pacing",
        "Реалистичный темп",
        "Реалістичний темп",
        "Realistisches Tempo",
        "Ritmo realista",
        "Rythme réaliste",
        "拟真节奏",
    )
}

pub fn switch_pacing_sub(lang: Lang) -> &'static str {
    t(
        lang,
        "Random delays between quests and jittered heartbeat intervals",
        "Случайные паузы между квестами и плавающий интервал ударов",
        "Випадкові паузи між квестами та плаваючий інтервал heartbeat",
        "Zufällige Pausen und variable Heartbeat-Intervalle",
        "Pausas aleatorias y latidos con variación",
        "Délais aléatoires et intervalles variables",
        "任务间随机延迟与心跳抖动",
    )
}

pub fn filter_title(lang: Lang) -> &'static str {
    t(
        lang,
        "Quest filter",
        "Фильтр квестов",
        "Фільтр квестів",
        "Quest-Filter",
        "Filtro de misiones",
        "Filtre des quêtes",
        "任务筛选",
    )
}

pub fn filter_all(lang: Lang) -> &'static str {
    t(lang, "All", "Все", "Усі", "Alle", "Todas", "Toutes", "全部")
}

pub fn filter_available(lang: Lang) -> &'static str {
    t(
        lang,
        "Available",
        "Доступные",
        "Доступні",
        "Verfügbar",
        "Disponibles",
        "Disponibles",
        "可用",
    )
}

pub fn filter_completed(lang: Lang) -> &'static str {
    t(
        lang,
        "Completed",
        "Завершённые",
        "Завершені",
        "Abgeschlossen",
        "Completadas",
        "Terminées",
        "已完成",
    )
}

pub fn refresh_quests_title(lang: Lang) -> &'static str {
    t(
        lang,
        "Quest feed",
        "Лента квестов",
        "Стрічка квестів",
        "Quest-Feed",
        "Lista de misiones",
        "Liste des quêtes",
        "任务列表",
    )
}

pub fn refresh_quests_sub(lang: Lang) -> &'static str {
    t(
        lang,
        "Reload current quests from discord.com",
        "Обновить список квестов с discord.com",
        "Оновити список квестів із discord.com",
        "Aktuelle Quests von discord.com neu laden",
        "Recargar misiones actuales desde discord.com",
        "Recharger les quêtes depuis discord.com",
        "从 discord.com 重新加载任务",
    )
}

pub fn btn_refresh(lang: Lang) -> &'static str {
    t(
        lang,
        "Refresh",
        "Обновить",
        "Оновити",
        "Aktualisieren",
        "Actualizar",
        "Actualiser",
        "刷新",
    )
}

pub fn btn_run(lang: Lang) -> &'static str {
    t(
        lang,
        "Run",
        "Выполнить",
        "Виконати",
        "Starten",
        "Ejecutar",
        "Lancer",
        "运行",
    )
}

pub fn btn_stop(lang: Lang) -> &'static str {
    t(
        lang,
        "Stop",
        "Остановить",
        "Зупинити",
        "Stoppen",
        "Detener",
        "Arrêter",
        "停止",
    )
}

pub fn btn_load_quests(lang: Lang) -> &'static str {
    t(
        lang,
        "Load quests",
        "Загрузить квесты",
        "Завантажити квести",
        "Quests laden",
        "Cargar misiones",
        "Charger les quêtes",
        "加载任务",
    )
}

pub fn btn_rescan(lang: Lang) -> &'static str {
    t(
        lang,
        "Scan again",
        "Сканировать ещё раз",
        "Сканувати ще раз",
        "Erneut scannen",
        "Escanear de nuevo",
        "Analyser à nouveau",
        "重新扫描",
    )
}

pub fn btn_scan_now(lang: Lang) -> &'static str {
    t(
        lang,
        "Scan",
        "Сканировать",
        "Сканувати",
        "Scannen",
        "Escanear",
        "Analyser",
        "扫描",
    )
}

pub fn btn_clear_log(lang: Lang) -> &'static str {
    t(
        lang,
        "Clear log",
        "Очистить журнал",
        "Очистити журнал",
        "Protokoll leeren",
        "Limpiar registro",
        "Effacer le journal",
        "清空日志",
    )
}

pub fn quests_empty_title(lang: Lang) -> &'static str {
    t(
        lang,
        "No quests yet",
        "Квестов пока нет",
        "Квестів поки немає",
        "Noch keine Quests",
        "Sin misiones aún",
        "Aucune quête",
        "暂无任务",
    )
}

pub fn quests_empty_desc(lang: Lang) -> &'static str {
    t(
        lang,
        "Verify tokens in the Accounts tab or load the quest feed.",
        "Проверьте токены во вкладке «Аккаунты» или загрузите ленту квестов.",
        "Перевірте токени у вкладці «Акаунти» або завантажте квести.",
        "Prüfe Token im Tab Konten oder lade den Quest-Feed.",
        "Verifica los tokens en Cuentas o carga las misiones.",
        "Vérifiez les jetons dans Comptes ou chargez les quêtes.",
        "请在“账号”标签页验证令牌或加载任务列表。",
    )
}

pub fn accounts_empty_title(lang: Lang) -> &'static str {
    t(
        lang,
        "No accounts found",
        "Аккаунты не найдены",
        "Акаунти не знайдено",
        "Keine Konten gefunden",
        "No se encontraron cuentas",
        "Aucun compte trouvé",
        "未找到账号",
    )
}

pub fn accounts_empty_desc(lang: Lang) -> &'static str {
    t(
        lang,
        "Scans Discord, Vesktop, Equibop, ArmCord, Legcord and forks across XDG, Flatpak and Snap.",
        "Приложение ищет сессии Discord, Vesktop, Equibop, ArmCord, Legcord и других форков в XDG, Flatpak и Snap.",
        "Додаток шукає сесії Discord, Vesktop, Equibop, ArmCord, Legcord та інших форків у XDG, Flatpak і Snap.",
        "Durchsucht Discord, Vesktop, Equibop, ArmCord, Legcord und Forks in XDG, Flatpak und Snap.",
        "Busca sesiones de Discord, Vesktop, Equibop, ArmCord y Legcord en XDG, Flatpak y Snap.",
        "Analyse Discord, Vesktop, Equibop, ArmCord, Legcord dans XDG, Flatpak et Snap.",
        "扫描 XDG、Flatpak 和 Snap 中的 Discord、Vesktop、Equibop 等客户端会话。",
    )
}

pub fn account_quests_desc(lang: Lang, total: usize, available: usize) -> String {
    match lang {
        Lang::En => format!("{total} quests · available: {available}"),
        Lang::Ru => format!("{total} квестов · доступно: {available}"),
        Lang::Uk => format!("{total} квестів · доступно: {available}"),
        Lang::De => format!("{total} Quests · verfügbar: {available}"),
        Lang::Es => format!("{total} misiones · disponibles: {available}"),
        Lang::Fr => format!("{total} quêtes · disponibles : {available}"),
        Lang::Zh => format!("{total} 个任务 · 可用：{available}"),
    }
}

pub fn tooltip_run_single(lang: Lang) -> &'static str {
    t(
        lang,
        "Run only this quest",
        "Выполнить только этот квест",
        "Виконати лише цей квест",
        "Nur diese Quest starten",
        "Ejecutar solo esta misión",
        "Lancer uniquement cette quête",
        "仅运行此任务",
    )
}

pub fn tooltip_claim_reward(lang: Lang) -> &'static str {
    t(
        lang,
        "Claim reward",
        "Забрать награду",
        "Забрати нагороду",
        "Belohnung abholen",
        "Reclamar recompensa",
        "Réclamer la récompense",
        "领取奖励",
    )
}

pub fn strategy_label(lang: Lang, strategy: crate::core::quest::Strategy) -> &'static str {
    use crate::core::quest::Strategy;
    match strategy {
        Strategy::Video => t(
            lang,
            "video",
            "видео",
            "відео",
            "Video",
            "vídeo",
            "vidéo",
            "视频",
        ),
        Strategy::Desktop => t(
            lang,
            "desktop game",
            "игра на ПК",
            "гра на ПК",
            "Desktop-Spiel",
            "juego de PC",
            "jeu PC",
            "桌面游戏",
        ),
        Strategy::Stream => t(
            lang,
            "desktop stream",
            "стрим на ПК",
            "стрім на ПК",
            "Desktop-Stream",
            "stream de PC",
            "stream PC",
            "桌面直播",
        ),
        Strategy::Activity => t(
            lang,
            "activity",
            "активность",
            "активність",
            "Aktivität",
            "actividad",
            "activité",
            "活动",
        ),
        Strategy::Unsupported(_) => t(
            lang,
            "unsupported",
            "недоступно",
            "недоступно",
            "nicht unterstützt",
            "no compatible",
            "non supporté",
            "不支持",
        ),
    }
}

pub fn state_label(lang: Lang, state: crate::core::engine::QuestState) -> &'static str {
    use crate::core::engine::QuestState;
    match state {
        QuestState::Available => t(
            lang,
            "available",
            "доступен",
            "доступний",
            "verfügbar",
            "disponible",
            "disponible",
            "可用",
        ),
        QuestState::Running => t(
            lang,
            "running",
            "выполняется",
            "виконується",
            "läuft",
            "en curso",
            "en cours",
            "运行中",
        ),
        QuestState::Completed => t(
            lang,
            "completed",
            "выполнен",
            "виконано",
            "fertig",
            "completada",
            "terminée",
            "已完成",
        ),
        QuestState::Claimed => t(
            lang,
            "claimed",
            "получено",
            "отримано",
            "abgeholt",
            "reclamada",
            "réclamée",
            "已领取",
        ),
        QuestState::Expired => t(
            lang,
            "expired",
            "истёк",
            "минуло",
            "abgelaufen",
            "expirada",
            "expirée",
            "已过期",
        ),
        QuestState::Skipped => t(
            lang,
            "skipped",
            "пропущен",
            "пропущено",
            "übersprungen",
            "omitida",
            "ignorée",
            "已跳过",
        ),
        QuestState::Failed => t(
            lang,
            "failed",
            "ошибка",
            "помилка",
            "fehlgeschlagen",
            "error",
            "échec",
            "失败",
        ),
    }
}

pub fn reward_prefix(lang: Lang, reward: &str) -> String {
    match lang {
        Lang::En => format!("reward: {reward}"),
        Lang::Ru => format!("награда: {reward}"),
        Lang::Uk => format!("нагорода: {reward}"),
        Lang::De => format!("Belohnung: {reward}"),
        Lang::Es => format!("recompensa: {reward}"),
        Lang::Fr => format!("récompense : {reward}"),
        Lang::Zh => format!("奖励：{reward}"),
    }
}

pub fn expires_label(lang: Lang, secs: i64) -> String {
    if secs >= 86_400 {
        let d = secs / 86_400;
        match lang {
            Lang::En => format!("{d}d left"),
            Lang::Ru => format!("осталось {d} дн."),
            Lang::Uk => format!("залишилось {d} дн."),
            Lang::De => format!("noch {d} T."),
            Lang::Es => format!("quedan {d} d"),
            Lang::Fr => format!("{d} j restants"),
            Lang::Zh => format!("剩余 {d} 天"),
        }
    } else if secs > 0 {
        let h = (secs / 3_600).max(1);
        match lang {
            Lang::En => format!("{h}h left"),
            Lang::Ru => format!("осталось {h} ч."),
            Lang::Uk => format!("залишилось {h} год."),
            Lang::De => format!("noch {h} Std."),
            Lang::Es => format!("quedan {h} h"),
            Lang::Fr => format!("{h} h restantes"),
            Lang::Zh => format!("剩余 {h} 小时"),
        }
    } else {
        t(
            lang,
            "expired",
            "истёк",
            "минуло",
            "abgelaufen",
            "expirada",
            "expirée",
            "已过期",
        )
        .to_string()
    }
}

pub fn accounts_group_title(lang: Lang) -> &'static str {
    tab_accounts(lang)
}

pub fn accounts_group_desc(lang: Lang) -> &'static str {
    t(
        lang,
        "One card per account (tokens stay in memory). If a switched account shows invalid, open it once in your client and click Refresh.",
        "Одна карточка на аккаунт (токены только в памяти). Если переключённый аккаунт недействителен — зайдите на него в клиенте и нажмите «Обновить».",
        "Одна картка на акаунт (токени лише в пам'яті). Якщо перемкнутий акаунт недійсний — відкрийте його в клієнті та оновіть.",
        "Eine Karte pro Konto (Token nur im Speicher). Bei ungültigem Wechselkonto kurz im Client öffnen und aktualisieren.",
        "Una tarjeta por cuenta (solo en memoria). Si una cuenta cambiada sale inválida, ábrela en el cliente y actualiza.",
        "Une carte par compte (en mémoire uniquement). Si un compte basculé est invalide, ouvrez-le dans le client et actualisez.",
        "每个账号一张卡片（令牌仅存内存）。若切换的账号显示无效，请在客户端中切过去一次再点刷新。",
    )
}

pub fn clients_group_title(lang: Lang) -> &'static str {
    t(
        lang,
        "Discord Clients",
        "Клиенты Discord",
        "Клієнти Discord",
        "Discord-Clients",
        "Clientes de Discord",
        "Clients Discord",
        "Discord 客户端",
    )
}

pub fn clients_group_desc(lang: Lang, checked: usize) -> String {
    match lang {
        Lang::En => format!("Directories checked: {checked} · XDG, Flatpak, Snap"),
        Lang::Ru => format!("Проверено каталогов: {checked} · XDG, Flatpak, Snap"),
        Lang::Uk => format!("Перевірено каталогів: {checked} · XDG, Flatpak, Snap"),
        Lang::De => format!("Geprüfte Verzeichnisse: {checked} · XDG, Flatpak, Snap"),
        Lang::Es => format!("Directorios revisados: {checked} · XDG, Flatpak, Snap"),
        Lang::Fr => format!("Dossiers analysés : {checked} · XDG, Flatpak, Snap"),
        Lang::Zh => format!("已检查目录：{checked} · XDG, Flatpak, Snap"),
    }
}

pub fn verify_badge(lang: Lang, v: crate::core::token::Verification) -> &'static str {
    use crate::core::token::Verification;
    match v {
        Verification::Unknown => t(
            lang,
            "unverified",
            "не проверен",
            "не перевірено",
            "ungeprüft",
            "sin verificar",
            "non vérifié",
            "未验证",
        ),
        Verification::Valid => t(
            lang,
            "verified",
            "подтверждён",
            "підтверджено",
            "bestätigt",
            "verificada",
            "vérifié",
            "已验证",
        ),
        Verification::Invalid => t(
            lang,
            "invalid",
            "недействителен",
            "недійсний",
            "ungültig",
            "inválido",
            "invalide",
            "无效",
        ),
        Verification::Error => t(
            lang,
            "check failed",
            "ошибка проверки",
            "помилка перевірки",
            "Prüfung fehlgeschlagen",
            "error al verificar",
            "échec de vérification",
            "验证失败",
        ),
    }
}

pub fn tooltip_verify_account(lang: Lang) -> &'static str {
    t(
        lang,
        "Verify this token with Discord",
        "Проверить этот токен через Discord",
        "Перевірити цей токен через Discord",
        "Dieses Token bei Discord prüfen",
        "Verificar este token en Discord",
        "Vérifier ce jeton sur Discord",
        "向 Discord 验证此令牌",
    )
}

pub fn token_row_title(lang: Lang) -> &'static str {
    t(
        lang,
        "Token",
        "Токен",
        "Токен",
        "Token",
        "Token",
        "Jeton",
        "令牌",
    )
}

pub fn token_row_sub(lang: Lang, len: usize) -> String {
    match lang {
        Lang::En => format!("in memory · {len} chars · never written to disk"),
        Lang::Ru => format!("в памяти · {len} символов · на диск не пишется"),
        Lang::Uk => format!("у пам'яті · {len} символів · не записується на диск"),
        Lang::De => format!("im Speicher · {len} Zeichen · nie auf Datenträger"),
        Lang::Es => format!("en memoria · {len} caracteres · nunca en disco"),
        Lang::Fr => format!("en mémoire · {len} caractères · jamais sur disque"),
        Lang::Zh => format!("内存中 · {len} 字符 · 从不写入磁盘"),
    }
}

pub fn profile_updated_title(lang: Lang) -> &'static str {
    t(
        lang,
        "Profile updated",
        "Профиль обновлён",
        "Профіль оновлено",
        "Profil aktualisiert",
        "Perfil actualizado",
        "Profil mis à jour",
        "配置更新时间",
    )
}

pub fn client_tokens_count(lang: Lang, count: usize) -> String {
    match lang {
        Lang::En => format!("tokens: {count}"),
        Lang::Ru => format!("токенов: {count}"),
        Lang::Uk => format!("токенів: {count}"),
        Lang::De => format!("Token: {count}"),
        Lang::Es => format!("tokens: {count}"),
        Lang::Fr => format!("jetons : {count}"),
        Lang::Zh => format!("令牌：{count}"),
    }
}

pub fn client_encrypted_hint(lang: Lang) -> &'static str {
    t(
        lang,
        "value encrypted (requires Secret Service)",
        "значение зашифровано (нужен Secret Service)",
        "значення зашифровано (потрібен Secret Service)",
        "Wert verschlüsselt (Secret Service erforderlich)",
        "valor cifrado (requiere Secret Service)",
        "valeur chiffrée (Secret Service requis)",
        "值已加密（需要 Secret Service）",
    )
}

pub fn settings_appearance_title(lang: Lang) -> &'static str {
    t(
        lang,
        "Appearance & Language",
        "Внешний вид и язык",
        "Вигляд і мова",
        "Darstellung & Sprache",
        "Apariencia e idioma",
        "Apparence et langue",
        "外观与语言",
    )
}

pub fn settings_language_title(lang: Lang) -> &'static str {
    t(
        lang,
        "Interface language",
        "Язык интерфейса",
        "Мова інтерфейсу",
        "Oberflächensprache",
        "Idioma de la interfaz",
        "Langue de l'interface",
        "界面语言",
    )
}

pub fn settings_language_sub(lang: Lang) -> &'static str {
    t(
        lang,
        "Switches immediately without restarting",
        "Переключается мгновенно без перезапуска",
        "Перемикається миттєво без перезапуску",
        "Wechselt sofort ohne Neustart",
        "Cambia al instante sin reiniciar",
        "Change immédiatement sans redémarrer",
        "无需重启即可即时切换",
    )
}

pub fn settings_theme_title(lang: Lang) -> &'static str {
    t(
        lang,
        "Color scheme",
        "Тема оформления",
        "Тема оформлення",
        "Farbschema",
        "Tema de color",
        "Thème",
        "配色方案",
    )
}

pub fn settings_theme_system(lang: Lang) -> &'static str {
    t(
        lang,
        "System",
        "Системная",
        "Системна",
        "System",
        "Sistema",
        "Système",
        "跟随系统",
    )
}

pub fn settings_theme_light(lang: Lang) -> &'static str {
    t(
        lang,
        "Light",
        "Светлая",
        "Світла",
        "Hell",
        "Claro",
        "Clair",
        "浅色",
    )
}

pub fn settings_theme_dark(lang: Lang) -> &'static str {
    t(
        lang,
        "Dark",
        "Тёмная",
        "Темна",
        "Dunkel",
        "Oscuro",
        "Sombre",
        "深色",
    )
}

pub fn settings_discovery_title(lang: Lang) -> &'static str {
    t(
        lang,
        "Discovery",
        "Обнаружение",
        "Пошук",
        "Erkennung",
        "Detección",
        "Détection",
        "会话发现",
    )
}

pub fn settings_discovery_desc(lang: Lang) -> &'static str {
    t(
        lang,
        "Scanning only reads local client files. Network is only used for token verification.",
        "Скан читает только локальные файлы клиентов. Сеть нужна лишь для проверки токена.",
        "Сканування читає лише локальні файли клієнтів.",
        "Der Scan liest nur lokale Client-Dateien.",
        "El escaneo solo lee archivos locales de clientes.",
        "L'analyse lit uniquement les fichiers locaux des clients.",
        "扫描仅读取本地客户端文件，仅在验证令牌时联网。",
    )
}

pub fn settings_verify_start_title(lang: Lang) -> &'static str {
    t(
        lang,
        "Verify tokens on startup",
        "Проверять токены при запуске",
        "Перевіряти токени при запуску",
        "Token beim Start prüfen",
        "Verificar tokens al iniciar",
        "Vérifier les jetons au démarrage",
        "启动时验证令牌",
    )
}

pub fn settings_verify_start_sub(lang: Lang) -> &'static str {
    t(
        lang,
        "One GET /users/@me per account: name, avatar, session status",
        "Один GET /users/@me на аккаунт: имя, аватар, статус сессии",
        "Один GET /users/@me на акаунт: ім'я, аватар, статус сесії",
        "Ein GET /users/@me pro Konto: Name, Avatar, Status",
        "Un GET /users/@me por cuenta: nombre, avatar, estado",
        "Un GET /users/@me par compte : nom, avatar, statut",
        "每个账号发送一次 GET /users/@me 以获取名称与状态",
    )
}

pub fn settings_show_paths_title(lang: Lang) -> &'static str {
    t(
        lang,
        "Show profile paths",
        "Показывать пути профилей",
        "Показувати шляхи профілів",
        "Profilpfade anzeigen",
        "Mostrar rutas de perfil",
        "Afficher les chemins de profil",
        "显示配置路径",
    )
}

pub fn settings_show_paths_sub(lang: Lang) -> &'static str {
    t(
        lang,
        "Local Storage path in account cards and client rows",
        "Путь к Local Storage в карточке аккаунта и списке клиентов",
        "Шлях до Local Storage у картці акаунта та списку клієнтів",
        "Local-Storage-Pfad in Konto- und Client-Karten",
        "Ruta de Local Storage en cuentas y clientes",
        "Chemin Local Storage dans les cartes de compte",
        "在账号和客户端卡片中显示 Local Storage 路径",
    )
}

pub fn settings_rescan_title(lang: Lang) -> &'static str {
    t(
        lang,
        "Rescan now",
        "Пересканировать сейчас",
        "Пересканувати зараз",
        "Jetzt erneut scannen",
        "Escanear ahora",
        "Analyser maintenant",
        "立即重新扫描",
    )
}

pub fn settings_rescan_sub(lang: Lang) -> &'static str {
    t(
        lang,
        "Walk XDG config, Flatpak and Snap directories again",
        "Заново обойти XDG-конфиг, Flatpak и Snap",
        "Знову обійти XDG, Flatpak і Snap",
        "XDG-Config, Flatpak und Snap erneut durchsuchen",
        "Volver a recorrer directorios XDG, Flatpak y Snap",
        "Parcourir à nouveau XDG, Flatpak et Snap",
        "重新遍历 XDG 配置、Flatpak 和 Snap 目录",
    )
}

pub fn settings_privacy_title(lang: Lang) -> &'static str {
    t(
        lang,
        "Privacy & Safety",
        "Приватность и безопасность",
        "Приватність і безпека",
        "Datenschutz & Sicherheit",
        "Privacidad y seguridad",
        "Confidentialité et sécurité",
        "隐私与安全",
    )
}

pub fn settings_privacy_mem_title(lang: Lang) -> &'static str {
    t(
        lang,
        "Tokens stay in memory",
        "Токены не покидают память",
        "Токени залишаються в пам'яті",
        "Token bleiben im Speicher",
        "Los tokens permanecen en memoria",
        "Les jetons restent en mémoire",
        "令牌仅保留在内存中",
    )
}

pub fn settings_privacy_mem_sub(lang: Lang) -> &'static str {
    t(
        lang,
        "Tokens live in Zeroizing<String> and are wiped on exit. Never saved to config or logs.",
        "Токен живёт в Zeroizing<String> и обнуляется при выходе. В конфиг и журнал он не попадает.",
        "Токен зберігається в Zeroizing<String> і очищується при виході.",
        "Token liegen in Zeroizing<String> und werden beim Beenden gelöscht.",
        "Los tokens viven en Zeroizing<String> y se borran al salir.",
        "Les jetons vivent dans Zeroizing<String> et sont effacés à la sortie.",
        "令牌保存在 Zeroizing<String> 中并在退出时清零，绝不写入配置或日志。",
    )
}

pub fn settings_privacy_risk_title(lang: Lang) -> &'static str {
    t(
        lang,
        "Your account, your risk",
        "Свой аккаунт — свои риски",
        "Ваш акаунт — ваші ризики",
        "Eigenes Konto, eigenes Risiko",
        "Tu cuenta, tu riesgo",
        "Votre compte, vos risques",
        "风险自担",
    )
}

pub fn settings_privacy_risk_sub(lang: Lang) -> &'static str {
    t(
        lang,
        "Quest automation violates Discord ToS. Use realistic pacing and avoid excessive bursts.",
        "Автоматизация квестов нарушает ToS Discord. Используйте реалистичный темп и не злоупотребляйте.",
        "Автоматизація квестів порушує ToS Discord. Використовуйте реалістичний темп.",
        "Quest-Automatisierung verstößt gegen die Discord-ToS.",
        "La automatización de misiones infringe los ToS de Discord.",
        "L'automatisation des quêtes enfreint les conditions de Discord.",
        "任务自动化违反 Discord 服务条款，请使用拟真节奏并谨慎使用。",
    )
}

pub fn settings_about_title(lang: Lang) -> &'static str {
    t(
        lang,
        "About",
        "О приложении",
        "Про програму",
        "Über",
        "Acerca de",
        "À propos",
        "关于",
    )
}

pub fn settings_version_title(lang: Lang) -> &'static str {
    t(
        lang,
        "Version & License",
        "Версия и лицензия",
        "Версія та ліцензія",
        "Version & Lizenz",
        "Versión y licencia",
        "Version et licence",
        "版本与许可",
    )
}

pub fn settings_tray_title(lang: Lang) -> &'static str {
    t(
        lang,
        "System Tray & Autostart",
        "Системный трей и автозапуск",
        "Системний трей і автозапуск",
        "Systemtray & Autostart",
        "Bandeja e inicio automático",
        "Zone de notification et démarrage",
        "系统托盘与自启动",
    )
}

pub fn settings_minimize_tray_title(lang: Lang) -> &'static str {
    t(
        lang,
        "Minimize to tray on close",
        "Сворачивать в трей при закрытии",
        "Згортати в трей при закритті",
        "Beim Schließen ins Tray minimieren",
        "Minimizar a la bandeja al cerrar",
        "Réduire dans la barre au lieu de quitter",
        "关闭时最小化到托盘",
    )
}

pub fn settings_minimize_tray_sub(lang: Lang) -> &'static str {
    t(
        lang,
        "Closing the window keeps the app running in the system tray",
        "Закрытие окна скрывает приложение в системный трей",
        "Закриття вікна приховує програму в системний трей",
        "Das Schließen versteckt das Fenster im Systemtray",
        "Cerrar la ventana mantiene la app en la bandeja",
        "Fermer la fenêtre garde l'application dans la barre",
        "关闭窗口时在系统托盘保持后台运行",
    )
}

pub fn settings_start_minimized_title(lang: Lang) -> &'static str {
    t(
        lang,
        "Start minimized to tray",
        "Запускать свёрнутым в трей",
        "Запускати згорнутим у трей",
        "Minimiert im Tray starten",
        "Iniciar minimizado en la bandeja",
        "Démarrer réduit dans la barre",
        "启动时最小化到托盘",
    )
}

pub fn settings_start_minimized_sub(lang: Lang) -> &'static str {
    t(
        lang,
        "Hide the main window on startup",
        "Не показывать главное окно при старте",
        "Не показувати головне вікно при старті",
        "Hauptfenster beim Start ausblenden",
        "Ocultar la ventana principal al iniciar",
        "Masquer la fenêtre principale au démarrage",
        "启动时隐藏主窗口",
    )
}

pub fn settings_autostart_title(lang: Lang) -> &'static str {
    t(
        lang,
        "Launch on login",
        "Автозапуск при входе",
        "Автозапуск при вході",
        "Beim Anmelden starten",
        "Iniciar al iniciar sesión",
        "Lancer à la connexion",
        "开机自启动",
    )
}

pub fn settings_autostart_sub(lang: Lang) -> &'static str {
    t(
        lang,
        "Creates an autostart entry in ~/.config/autostart",
        "Создаёт desktop-файл в ~/.config/autostart",
        "Створює desktop-файл у ~/.config/autostart",
        "Erstellt einen Autostart-Eintrag in ~/.config/autostart",
        "Crea una entrada en ~/.config/autostart",
        "Crée une entrée dans ~/.config/autostart",
        "在 ~/.config/autostart 创建自启动项",
    )
}

pub fn tray_show_hide(lang: Lang) -> &'static str {
    t(
        lang,
        "Show / Hide",
        "Показать / Скрыть",
        "Показати / Сховати",
        "Anzeigen / Ausblenden",
        "Mostrar / Ocultar",
        "Afficher / Masquer",
        "显示 / 隐藏",
    )
}

pub fn tray_run_quests(lang: Lang) -> &'static str {
    t(
        lang,
        "Run Quests",
        "Выполнить квесты",
        "Виконати квести",
        "Quests starten",
        "Ejecutar misiones",
        "Lancer les quêtes",
        "运行任务",
    )
}

pub fn tray_quit(lang: Lang) -> &'static str {
    t(
        lang,
        "Quit",
        "Выход",
        "Вихід",
        "Beenden",
        "Salir",
        "Quitter",
        "退出",
    )
}

pub fn log_empty_title(lang: Lang) -> &'static str {
    t(
        lang,
        "Log is empty",
        "Журнал пуст",
        "Журнал порожній",
        "Protokoll ist leer",
        "Registro vacío",
        "Journal vide",
        "日志为空",
    )
}

pub fn log_empty_desc(lang: Lang) -> &'static str {
    t(
        lang,
        "Scan results, token checks, and quest progress events will appear here.",
        "События сканирования, проверки токенов и выполнения квестов появятся здесь.",
        "Події сканування, перевірки токенів та виконання квестів з'являться тут.",
        "Scan-Ergebnisse, Token-Prüfungen und Quest-Ereignisse erscheinen hier.",
        "Los eventos de escaneo, tokens y misiones aparecerán aquí.",
        "Les événements d'analyse, de jetons et de quêtes apparaîtront ici.",
        "扫描结果、令牌验证和任务进度事件将显示在此处。",
    )
}

pub fn filter_all_accounts(lang: Lang) -> &'static str {
    t(
        lang,
        "All accounts",
        "Все аккаунты",
        "Усі акаунти",
        "Alle Konten",
        "Todas las cuentas",
        "Tous les comptes",
        "所有账号",
    )
}

pub fn account_label(lang: Lang) -> &'static str {
    t(
        lang,
        "Account",
        "Аккаунт",
        "Акаунт",
        "Konto",
        "Cuenta",
        "Compte",
        "账号",
    )
}

pub fn log_limit_label(lang: Lang) -> &'static str {
    t(
        lang,
        "Max lines",
        "Лимит строк",
        "Ліміт рядків",
        "Max. Zeilen",
        "Límite de líneas",
        "Max lignes",
        "最大行数",
    )
}

pub fn settings_antifraud_title(lang: Lang) -> &'static str {
    t(
        lang,
        "Anti-Fraud & Spoofing",
        "Антифрод и спуфинг",
        "Антифрод і спуфінг",
        "Anti-Fraud & Spoofing",
        "Antifraude y spoofing",
        "Anti-fraude & Spoofing",
        "反风控与伪装",
    )
}

pub fn settings_respect_suspension_title(lang: Lang) -> &'static str {
    t(
        lang,
        "Respect suspension flags",
        "Останавливаться при блокировке",
        "Зупинятися при блокуванні",
        "Sperr-Flags beachten",
        "Respetar bloqueos",
        "Respecter les suspensions",
        "遵守封禁状态",
    )
}

pub fn settings_respect_suspension_sub(lang: Lang) -> &'static str {
    t(
        lang,
        "Abort immediately if Discord reports questAccessSuspendedUntil",
        "Не отправлять запросы, если Discord временно заблокировал квесты",
        "Не надсилати запити, якщо Discord заблокував квести",
        "Sofort abbrechen, wenn Discord Quests sperrt",
        "Detener al instante si Discord bloquea las misiones",
        "Arrêter immédiatement si Discord suspend les quêtes",
        "若 Discord 报告任务受限则立即停止",
    )
}

pub fn settings_spoof_headers_title(lang: Lang) -> &'static str {
    t(
        lang,
        "Client fingerprint",
        "Отпечаток клиента",
        "Відбиток клієнта",
        "Client-Signatur",
        "Huella del cliente",
        "Empreinte client",
        "客户端指纹",
    )
}

pub fn settings_spoof_headers_sub(lang: Lang) -> &'static str {
    t(
        lang,
        "Official Linux desktop User-Agent & X-Super-Properties (REST only)",
        "Официальные User-Agent и X-Super-Properties Linux-клиента",
        "Офіційні User-Agent і X-Super-Properties Linux-клієнта",
        "Offizieller Linux-Desktop User-Agent & X-Super-Properties",
        "User-Agent y X-Super-Properties oficiales de Linux",
        "User-Agent et X-Super-Properties officiels Linux",
        "使用官方 Linux 桌面端 User-Agent 与 X-Super-Properties",
    )
}

pub fn settings_check_updates(lang: Lang) -> &'static str {
    t(
        lang,
        "Check for updates",
        "Проверить обновления",
        "Перевірити оновлення",
        "Nach Updates suchen",
        "Buscar actualizaciones",
        "Vérifier les mises à jour",
        "检查更新",
    )
}

pub fn settings_website(lang: Lang) -> &'static str {
    t(
        lang,
        "Repository",
        "Репозиторий",
        "Репозиторій",
        "Repository",
        "Repositorio",
        "Dépôt",
        "项目仓库",
    )
}

pub fn settings_report_issue(lang: Lang) -> &'static str {
    t(
        lang,
        "Report an issue",
        "Сообщить об ошибке",
        "Повідомити про помилку",
        "Problem melden",
        "Reportar un problema",
        "Signaler un bug",
        "反馈问题",
    )
}

pub fn tooltip_remove_account(lang: Lang) -> &'static str {
    t(
        lang,
        "Remove unverified account",
        "Удалить неподтверждённый аккаунт",
        "Видалити непідтверджений акаунт",
        "Unbestätigtes Konto entfernen",
        "Eliminar cuenta sin verificar",
        "Supprimer le compte non vérifié",
        "移除未验证的账号",
    )
}

pub fn toast_account_removed(lang: Lang) -> &'static str {
    t(
        lang,
        "Account removed",
        "Аккаунт удалён",
        "Акаунт видалено",
        "Konto entfernt",
        "Cuenta eliminada",
        "Compte supprimé",
        "账号已移除",
    )
}

pub fn toast_remove_account_failed(lang: Lang) -> &'static str {
    t(
        lang,
        "Could not update saved accounts",
        "Не удалось обновить сохранённые аккаунты",
        "Не вдалося оновити збережені акаунти",
        "Gespeicherte Konten konnten nicht aktualisiert werden",
        "No se pudieron actualizar las cuentas guardadas",
        "Impossible de mettre à jour les comptes enregistrés",
        "无法更新已保存的账号",
    )
}

pub fn toast_up_to_date(lang: Lang) -> &'static str {
    t(
        lang,
        "You are on the latest version",
        "Установлена актуальная версия",
        "Встановлено актуальну версію",
        "Du nutzt die neueste Version",
        "Tienes la última versión",
        "Vous utilisez la dernière version",
        "已是最新版本",
    )
}

pub fn settings_quest_types_title(lang: Lang) -> &'static str {
    t(
        lang,
        "Quest Types",
        "Типы квестов",
        "Типи квестів",
        "Quest-Typen",
        "Tipos de misiones",
        "Types de quêtes",
        "任务类型",
    )
}

pub fn settings_type_desktop(lang: Lang) -> &'static str {
    t(
        lang,
        "Desktop games (PLAY_ON_DESKTOP)",
        "Игры на ПК (PLAY_ON_DESKTOP)",
        "Ігри на ПК (PLAY_ON_DESKTOP)",
        "Desktop-Spiele (PLAY_ON_DESKTOP)",
        "Juegos de PC (PLAY_ON_DESKTOP)",
        "Jeux PC (PLAY_ON_DESKTOP)",
        "桌面游戏 (PLAY_ON_DESKTOP)",
    )
}

pub fn settings_type_video(lang: Lang) -> &'static str {
    t(
        lang,
        "Videos (WATCH_VIDEO)",
        "Видео (WATCH_VIDEO)",
        "Відео (WATCH_VIDEO)",
        "Videos (WATCH_VIDEO)",
        "Vídeos (WATCH_VIDEO)",
        "Vidéos (WATCH_VIDEO)",
        "视频 (WATCH_VIDEO)",
    )
}

pub fn settings_type_activity(lang: Lang) -> &'static str {
    t(
        lang,
        "Activities (PLAY_ACTIVITY)",
        "Активности (PLAY_ACTIVITY)",
        "Активності (PLAY_ACTIVITY)",
        "Aktivitäten (PLAY_ACTIVITY)",
        "Actividades (PLAY_ACTIVITY)",
        "Activités (PLAY_ACTIVITY)",
        "活动 (PLAY_ACTIVITY)",
    )
}

pub fn settings_only_orbs(lang: Lang) -> &'static str {
    t(
        lang,
        "Only quests with Orbs reward",
        "Только квесты с наградой Orbs",
        "Тільки квести з нагородою Orbs",
        "Nur Quests mit Orbs-Belohnung",
        "Solo misiones con recompensa Orbs",
        "Uniquement les quêtes avec Orbs",
        "仅执行奖励 Orbs 的任务",
    )
}

pub fn settings_save_tokens_title(lang: Lang) -> &'static str {
    t(
        lang,
        "Save tokens encrypted on disk",
        "Сохранять токены на диск (AES-256)",
        "Зберігати токени на диск (AES-256)",
        "Token verschlüsselt speichern",
        "Guardar tokens cifrados en disco",
        "Enregistrer les jetons chiffrés",
        "加密保存令牌到磁盘",
    )
}

pub fn settings_save_tokens_sub(lang: Lang) -> &'static str {
    t(
        lang,
        "Recommended if you use 2 or more accounts",
        "Рекомендуется, если у вас 2 аккаунта и больше",
        "Рекомендується, якщо у вас 2 акаунти і більше",
        "Empfohlen bei 2 oder mehr Konten",
        "Recomendado si tienes 2 o más cuentas",
        "Recommandé si vous avez 2 comptes ou plus",
        "如果您有 2 个或更多账号，建议开启",
    )
}

pub fn accounts_switcher_banner(lang: Lang) -> &'static str {
    t(lang, "Account Switcher: inactive accounts are not stored in plaintext by Discord clients. Switch to an account once in your client and click Refresh (or enable encrypted token saving in Settings).", "Account Switcher: неактивные аккаунты не хранятся в открытом виде. Переключитесь на аккаунт в клиенте и нажмите Обновить (или включите шифрованное сохранение токенов в Настройках).", "Account Switcher: неактивні акаунти не зберігаються у відкритому вигляді. Перемкніться на акаунт у клієнті та натисніть Оновити (або увімкніть шифроване збереження токенів у Налаштуваннях).", "Kontowechsler: Inaktive Konten werden nicht im Klartext gespeichert. Einmal im Client wechseln und aktualisieren (oder verschlüsselte Speicherung in den Einstellungen aktivieren).", "Selector de cuentas: las cuentas inactivas no se guardan en texto plano. Cambia a la cuenta en tu cliente y pulsa Actualizar (o activa el guardado cifrado en Ajustes).", "Sélecteur de compte : les comptes inactifs ne sont pas stockés en clair. Basculez vers le compte dans votre client et cliquez sur Actualiser (ou activez l'enregistrement chiffré).", "账号切换器：非活动账号不会以明文存储。请在客户端切换一次账号后点击刷新（或在设置中开启加密保存令牌）。")
}

pub fn settings_autopoll_title(lang: Lang) -> &'static str {
    t(
        lang,
        "Auto-poll new quests",
        "Автопроверка новых квестов",
        "Автоперевірка нових квестів",
        "Neue Quests automatisch prüfen",
        "Buscar nuevas misiones",
        "Vérifier les nouvelles quêtes",
        "自动检查新任务",
    )
}

pub fn settings_autopoll_off(lang: Lang) -> &'static str {
    t(
        lang,
        "Off",
        "Выкл",
        "Вимк",
        "Aus",
        "Desactivado",
        "Désactivé",
        "关闭",
    )
}

pub fn settings_hb_min(lang: Lang) -> &'static str {
    t(
        lang,
        "Heartbeat min (sec)",
        "Heartbeat мин (сек)",
        "Heartbeat мін (сек)",
        "Heartbeat Min (Sek)",
        "Heartbeat mín (seg)",
        "Heartbeat min (s)",
        "心跳最小间隔（秒）",
    )
}

pub fn settings_hb_max(lang: Lang) -> &'static str {
    t(
        lang,
        "Heartbeat max (sec)",
        "Heartbeat макс (сек)",
        "Heartbeat макс (сек)",
        "Heartbeat Max (Sek)",
        "Heartbeat máx (seg)",
        "Heartbeat max (s)",
        "心跳最大间隔（秒）",
    )
}

pub fn settings_gap_min(lang: Lang) -> &'static str {
    t(
        lang,
        "Delay between quests min (sec)",
        "Пауза между квестами мин (сек)",
        "Пауза між квестами мін (сек)",
        "Pause zwischen Quests Min (Sek)",
        "Pausa entre misiones mín (seg)",
        "Pause entre quêtes min (s)",
        "任务间最小延迟（秒）",
    )
}

pub fn settings_gap_max(lang: Lang) -> &'static str {
    t(
        lang,
        "Delay between quests max (sec)",
        "Пауза между квестами макс (сек)",
        "Пауза між квестами макс (сек)",
        "Pause zwischen Quests Max (Sek)",
        "Pausa entre misiones máx (seg)",
        "Pause entre quêtes max (s)",
        "任务间最大延迟（秒）",
    )
}

pub fn settings_warmup_max(lang: Lang) -> &'static str {
    t(
        lang,
        "Warm-up delay max (sec)",
        "Задержка перед стартом макс (сек)",
        "Затримка перед стартом макс (сек)",
        "Aufwärmzeit Max (Sek)",
        "Retraso inicial máx (seg)",
        "Délai initial max (s)",
        "启动前最大预热延迟（秒）",
    )
}

pub fn settings_daily_limit(lang: Lang) -> &'static str {
    t(
        lang,
        "Max quests per day (0 = unlimited)",
        "Макс. квестов в день (0 = без лимита)",
        "Макс. квестів на день (0 = без ліміту)",
        "Max. Quests pro Tag (0 = unbegrenzt)",
        "Máx. misiones por día (0 = sin límite)",
        "Quêtes max par jour (0 = illimité)",
        "每日最大任务数（0 = 无限制）",
    )
}

pub fn settings_daily_jitter(lang: Lang) -> &'static str {
    t(
        lang,
        "Daily limit jitter (± quests)",
        "Разброс лимита в день (± квестов)",
        "Розкид ліміту на день (± квестів)",
        "Tageslimit-Streuung (± Quests)",
        "Variación del límite diario (± misiones)",
        "Variation limite quotidienne (± quêtes)",
        "每日上限随机浮动（± 任务数）",
    )
}

pub fn settings_active_hours_title(lang: Lang) -> &'static str {
    t(
        lang,
        "Active hours window",
        "Окно активных часов",
        "Вікно активних годин",
        "Aktive Stunden",
        "Horario activo",
        "Plage horaire active",
        "活跃时间窗口",
    )
}

pub fn settings_active_hours_sub(lang: Lang) -> &'static str {
    t(
        lang,
        "Only run autonomous quests during selected local hours",
        "Запускать авто-прохождение только в указанные часы",
        "Запускати авто-проходження лише у вказані години",
        "Autonome Quests nur während der gewählten Ortszeit starten",
        "Ejecutar misiones automáticas solo en el horario local elegido",
        "Exécuter les quêtes auto uniquement pendant les heures locales",
        "仅在选定的本地时间段内自动执行任务",
    )
}

pub fn settings_active_start(lang: Lang) -> &'static str {
    t(
        lang,
        "Active window start hour (0–23)",
        "Начало активного окна (0–23 ч)",
        "Початок активного вікна (0–23 год)",
        "Beginn aktives Fenster (0–23 Uhr)",
        "Hora de inicio (0–23)",
        "Heure de début (0–23)",
        "活跃窗口开始时间（0–23时）",
    )
}

pub fn settings_active_end(lang: Lang) -> &'static str {
    t(
        lang,
        "Active window end hour (0–23)",
        "Конец активного окна (0–23 ч)",
        "Кінець активного вікна (0–23 год)",
        "Ende aktives Fenster (0–23 Uhr)",
        "Hora de fin (0–23)",
        "Heure de fin (0–23)",
        "活跃窗口结束时间（0–23时）",
    )
}

pub fn settings_active_jitter(lang: Lang) -> &'static str {
    t(
        lang,
        "Window boundary jitter (± min)",
        "Сдвиг границ окна (± мин)",
        "Зсув меж вікна (± хв)",
        "Fenster-Streuung (± Min)",
        "Variación del horario (± min)",
        "Variation de plage (± min)",
        "时间窗口边界浮动（± 分钟）",
    )
}

pub fn settings_session_break_after(lang: Lang) -> &'static str {
    t(
        lang,
        "Long break after N quests (0 = off)",
        "Длинный перерыв после N квестов (0 = выкл)",
        "Довга перерва після N квестів (0 = вимк)",
        "Lange Pause nach N Quests (0 = aus)",
        "Pausa larga tras N misiones (0 = no)",
        "Pause longue après N quêtes (0 = non)",
        "连续 N 个任务后长休息（0 = 关闭）",
    )
}
