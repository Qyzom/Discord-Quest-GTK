//! Discord token discovery across every client and fork we know how to find.
//!
//! The scan is read-only and offline: it walks the XDG config tree, Flatpak
//! sandboxes (`~/.var/app`) and Snap confinement (`~/snap`) looking for Chromium
//! `Local Storage` LevelDB directories, then pulls Discord shaped tokens out of
//! the raw bytes.
//!
//! Tokens are wrapped in [`SecretToken`] (zeroized on drop, redacted `Debug`) and
//! never leave this module except through that wrapper.

use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use regex::Regex;
use zeroize::Zeroizing;

use crate::core::api::Identity;
use crate::core::config;
use crate::core::log::{Level, LogEntry};

/// Refuse to slurp absurd files; LevelDB tables for a client stay well below this.
const MAX_LEVELDB_FILE: u64 = 64 * 1024 * 1024;
/// Depth limit for the LevelDB hunt inside a single profile directory.
const MAX_WALK_DEPTH: usize = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClientKind {
    Discord,
    Ptb,
    Canary,
    Development,
    Vesktop,
    Equibop,
    Equicord,
    ArmCord,
    Legcord,
    WebCord,
    Dorion,
    GoofCord,
    ScreenAudio,
    Other,
}

impl ClientKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Discord => "Discord",
            Self::Ptb => "Discord PTB",
            Self::Canary => "Discord Canary",
            Self::Development => "Discord Development",
            Self::Vesktop => "Vesktop",
            Self::Equibop => "Equibop",
            Self::Equicord => "Equicord",
            Self::ArmCord => "ArmCord",
            Self::Legcord => "Legcord",
            Self::WebCord => "WebCord",
            Self::Dorion => "Dorion",
            Self::GoofCord => "GoofCord",
            Self::ScreenAudio => "Discord ScreenAudio",
            Self::Other => "Другой клиент",
        }
    }

    /// True for the builds that can talk to Discord's own quest heartbeat path.
    pub fn is_official(self) -> bool {
        matches!(
            self,
            Self::Discord | Self::Ptb | Self::Canary | Self::Development
        )
    }
}

impl ClientKind {
    /// Maps a profile directory name (e.g. `equibop`, `discordcanary`) to a client.
    ///
    /// Returns `None` for anything that does not look like a Discord client, so a
    /// stray Chromium profile never ends up in the account list.
    pub fn from_dir_name(name: &str) -> Option<Self> {
        let lower = name.to_ascii_lowercase();
        let known = match lower.as_str() {
            "discord" => Self::Discord,
            "discordptb" | "discord-ptb" => Self::Ptb,
            "discordcanary" | "discord-canary" => Self::Canary,
            "discorddevelopment" | "discord-development" => Self::Development,
            "vesktop" | "vencord" => Self::Vesktop,
            "equibop" => Self::Equibop,
            "equicord" => Self::Equicord,
            "armcord" => Self::ArmCord,
            "legcord" => Self::Legcord,
            "webcord" => Self::WebCord,
            "dorion" => Self::Dorion,
            "goofcord" => Self::GoofCord,
            "discord-screenaudio" | "discord_screenaudio" => Self::ScreenAudio,
            _ => return Self::from_fork_name(&lower),
        };
        Some(known)
    }

    /// Heuristic for forks we have never seen: every Discord fork out there is
    /// called something with `cord` in it. Our own config directory is excluded.
    fn from_fork_name(lower: &str) -> Option<Self> {
        if lower.contains("quest-gtk") || lower.contains("questgtk") {
            return None;
        }
        if lower.contains("cord") || lower.starts_with("discord") {
            return Some(Self::Other);
        }
        None
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallKind {
    Native,
    Flatpak,
    Snap,
}

impl InstallKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Native => "нативно",
            Self::Flatpak => "Flatpak",
            Self::Snap => "Snap",
        }
    }
}

/// A Discord token held in memory only.
///
/// The inner buffer is zeroized on drop and the `Debug` implementation never
/// prints it, so a token cannot leak through `{:?}` in a panic message or log.
#[derive(Clone)]
pub struct SecretToken(Zeroizing<String>);

impl SecretToken {
    pub fn new(raw: String) -> Self {
        Self(Zeroizing::new(raw))
    }

    pub fn expose(&self) -> &str {
        self.0.as_str()
    }

    pub fn length(&self) -> usize {
        self.0.len()
    }

    /// Account id encoded in the first token segment, when it can be decoded
    /// offline. Multi-factor (`mfa.…`) tokens carry no id and return `None`.
    pub fn user_id(&self) -> Option<u64> {
        parse_user_id(self.expose())
    }
}

impl std::fmt::Debug for SecretToken {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SecretToken(<redacted>)")
    }
}

#[derive(Debug, Clone)]
pub struct Source {
    pub client: ClientKind,
    pub install: InstallKind,
    pub profile: PathBuf,
    pub storage: PathBuf,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Verification {
    #[default]
    Unknown,
    Valid,
    Invalid,
    Error,
}

#[derive(Debug)]
pub struct Account {
    /// Stable key for UI updates: the user id, or `token-N` for undecodable ones.
    pub key: String,
    pub user_id: Option<u64>,
    pub token: SecretToken,
    /// Other unique tokens seen for the same user_id (newest-first), tried if
    /// the primary token returns 401.
    pub fallback_tokens: Vec<SecretToken>,
    pub sources: Vec<Source>,
    pub modified: Option<SystemTime>,
    pub identity: Option<Identity>,
    pub verification: Verification,
}

impl Account {
    fn merge_source(&mut self, source: Source) {
        let duplicate = self.sources.iter().any(|existing| {
            existing.client == source.client
                && existing.install == source.install
                && existing.profile == source.profile
        });
        if !duplicate {
            self.sources.push(source);
        }
    }

    pub fn display_name(&self) -> String {
        match &self.identity {
            Some(identity) => identity.display_name(),
            None => match self.user_id {
                Some(id) => format!("Аккаунт {id}"),
                None => "Аккаунт без определяемого ID".to_string(),
            },
        }
    }

    pub fn handle(&self) -> Option<String> {
        self.identity.as_ref().map(|identity| {
            if identity.discriminator.as_deref().is_some_and(|d| d != "0") {
                format!(
                    "{}#{}",
                    identity.username,
                    identity.discriminator.as_deref().unwrap_or("0")
                )
            } else {
                format!("@{}", identity.username)
            }
        })
    }

    pub fn initials(&self) -> String {
        if let Some(identity) = &self.identity {
            let source = identity
                .global_name
                .as_deref()
                .unwrap_or(identity.username.as_str());
            let mut chars = source.chars().filter(|c| !c.is_whitespace());
            let first = chars.next().unwrap_or('?');
            let second = chars.next().unwrap_or(first);
            return format!("{}{}", first.to_uppercase(), second.to_uppercase());
        }
        match self.user_id {
            Some(id) => id
                .to_string()
                .chars()
                .rev()
                .take(2)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect(),
            None => "??".to_string(),
        }
    }

    /// The client a completion attempt would go through: prefer the official
    /// desktop client, because forks get their quest heartbeats rejected.
    pub fn preferred_source(&self) -> Option<&Source> {
        self.sources.iter().max_by_key(|source| {
            (
                source.client.is_official(),
                source.client == ClientKind::Vesktop,
            )
        })
    }
}

#[derive(Debug, Clone)]
pub struct ClientScan {
    pub client: ClientKind,
    pub install: InstallKind,
    pub profile: PathBuf,
    pub storage: Option<PathBuf>,
    pub tokens: usize,
    pub encrypted_hint: bool,
}

#[derive(Debug)]
pub struct ScanReport {
    pub accounts: Vec<Account>,
    pub clients: Vec<ClientScan>,
    pub log: Vec<LogEntry>,
    pub profiles_checked: usize,
}

#[derive(Debug, Clone)]
struct Root {
    profile: PathBuf,
    client: ClientKind,
    install: InstallKind,
}

struct Found {
    token: SecretToken,
    source: Source,
    modified: Option<SystemTime>,
}

/// Scan using the real XDG environment.
pub fn scan_default() -> ScanReport {
    scan(&config::home_dir(), &config::config_home())
}

/// Scan an explicit home directory. Split out so tests can point at a sandbox.
pub fn scan(home: &Path, config_home: &Path) -> ScanReport {
    let mut log = Vec::new();
    let roots = collect_roots(home, config_home);
    log.push(LogEntry::info(format!(
        "Client directories to check: {}",
        roots.len()
    )));

    let mut clients = Vec::with_capacity(roots.len());
    let mut found: Vec<Found> = Vec::new();

    for root in &roots {
        let storages = find_storages(&root.profile);
        if storages.is_empty() {
            if root.client != ClientKind::Other {
                log.push(LogEntry::new(
                    Level::Warn,
                    format!(
                        "{} ({}): хранилище Local Storage не найдено — {}",
                        root.client.label(),
                        root.install.label(),
                        root.profile.display()
                    ),
                ));
            }
            clients.push(ClientScan {
                client: root.client,
                install: root.install,
                profile: root.profile.clone(),
                storage: None,
                tokens: 0,
                encrypted_hint: false,
            });
            continue;
        }

        let mut unique_tokens: HashSet<[u8; 32]> = HashSet::new();
        let mut root_encrypted = false;
        for storage in &storages {
            let outcome = scan_storage(storage, &mut log);
            root_encrypted |= outcome.encrypted_hint;
            for (raw, modified) in outcome.tokens {
                use sha2::{Digest, Sha256};
                unique_tokens.insert(Sha256::digest(raw.as_bytes()).into());
                found.push(Found {
                    token: SecretToken::new(raw),
                    source: Source {
                        client: root.client,
                        install: root.install,
                        profile: root.profile.clone(),
                        storage: storage.clone(),
                    },
                    modified,
                });
            }
        }
        let root_tokens = unique_tokens.len();

        log.push(LogEntry::new(
            if root_tokens > 0 {
                Level::Info
            } else {
                Level::Warn
            },
            format!(
                "{} ({}): {} unique tokens found{}",
                root.client.label(),
                root.install.label(),
                root_tokens,
                if root_encrypted && root_tokens == 0 {
                    ", encrypted token detected (Secret Service)"
                } else {
                    ""
                }
            ),
        ));

        clients.push(ClientScan {
            client: root.client,
            install: root.install,
            profile: root.profile.clone(),
            storage: storages.first().cloned(),
            tokens: root_tokens,
            encrypted_hint: root_encrypted,
        });
    }

    clients.sort_by(|a, b| {
        b.tokens
            .cmp(&a.tokens)
            .then_with(|| a.client.label().cmp(b.client.label()))
            .then_with(|| a.install.label().cmp(b.install.label()))
    });

    let accounts = group_accounts(found);

    for account in &accounts {
        let clients: Vec<&str> = account
            .sources
            .iter()
            .map(|source| source.client.label())
            .collect();
        log.push(LogEntry::success(format!(
            "Account {} — {}",
            account
                .user_id
                .map(|id| id.to_string())
                .unwrap_or_else(|| "mfa".into()),
            clients.join(", ")
        )));
    }
    log.push(LogEntry::success(format!(
        "Total accounts: {} · active clients: {}",
        accounts.len(),
        clients.iter().filter(|client| client.tokens > 0).count()
    )));

    ScanReport {
        accounts,
        clients,
        log,
        profiles_checked: roots.len(),
    }
}

fn group_accounts(found: Vec<Found>) -> Vec<Account> {
    let mut by_uid: BTreeMap<u64, Account> = BTreeMap::new();
    let mut anonymous: Vec<Account> = Vec::new();

    for item in found {
        match item.token.user_id() {
            Some(uid) => match by_uid.get_mut(&uid) {
                Some(account) => {
                    account.merge_source(item.source);
                    let same_primary = account.token.expose() == item.token.expose();
                    let same_fallback = account
                        .fallback_tokens
                        .iter()
                        .any(|t| t.expose() == item.token.expose());
                    if item.modified > account.modified {
                        if !same_primary {
                            let old = std::mem::replace(&mut account.token, item.token);
                            if !account
                                .fallback_tokens
                                .iter()
                                .any(|t| t.expose() == old.expose())
                            {
                                account.fallback_tokens.insert(0, old);
                            }
                        }
                        account.modified = item.modified;
                    } else if !same_primary && !same_fallback {
                        account.fallback_tokens.push(item.token);
                    }
                }
                None => {
                    by_uid.insert(
                        uid,
                        Account {
                            key: uid.to_string(),
                            user_id: Some(uid),
                            token: item.token,
                            fallback_tokens: Vec::new(),
                            sources: vec![item.source],
                            modified: item.modified,
                            identity: None,
                            verification: Verification::Unknown,
                        },
                    );
                }
            },
            None => {
                let index = anonymous.len() + 1;
                anonymous.push(Account {
                    key: format!("token-{index}"),
                    user_id: None,
                    token: item.token,
                    fallback_tokens: Vec::new(),
                    sources: vec![item.source],
                    modified: item.modified,
                    identity: None,
                    verification: Verification::Unknown,
                });
            }
        }
    }

    let mut accounts: Vec<Account> = by_uid.into_values().collect();
    accounts.sort_by_key(|account| std::cmp::Reverse(account.user_id));
    accounts.extend(anonymous);
    accounts
}

/// Reads one `Local Storage/leveldb` directory and returns every token found in
/// it, paired with the mtime of the file that contained it.
fn scan_storage(storage: &Path, log: &mut Vec<LogEntry>) -> StorageOutcome {
    let mut outcome = StorageOutcome::default();
    let read_dir = match fs::read_dir(storage) {
        Ok(read_dir) => read_dir,
        Err(err) => {
            log.push(LogEntry::warn(format!(
                "Не удалось прочитать {}: {err}",
                storage.display()
            )));
            return outcome;
        }
    };

    let mut files: Vec<PathBuf> = read_dir
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| is_leveldb_table(path))
        .collect();
    files.sort();

    for file in files {
        let metadata = match fs::metadata(&file) {
            Ok(metadata) => metadata,
            Err(_) => continue,
        };
        if metadata.len() > MAX_LEVELDB_FILE {
            log.push(LogEntry::warn(format!(
                "Пропущен слишком большой файл {} ({} МБ)",
                file.display(),
                metadata.len() / (1024 * 1024)
            )));
            continue;
        }
        let bytes = match fs::read(&file) {
            Ok(bytes) => bytes,
            Err(err) => {
                log.push(LogEntry::warn(format!(
                    "Не удалось прочитать {}: {err}",
                    file.display()
                )));
                continue;
            }
        };

        let modified = metadata.modified().ok();
        let tokens = extract_tokens(&bytes);
        if contains_marker(&bytes, b"token")
            && (contains_marker(&bytes, b"v10") || contains_marker(&bytes, b"v11"))
        {
            outcome.encrypted_hint = true;
        }
        for token in tokens {
            outcome.tokens.push((token, modified));
        }
    }

    outcome
}

#[derive(Default)]
struct StorageOutcome {
    tokens: Vec<(String, Option<SystemTime>)>,
    encrypted_hint: bool,
}

fn is_leveldb_table(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            extension.eq_ignore_ascii_case("ldb")
                || extension.eq_ignore_ascii_case("log")
                || extension.eq_ignore_ascii_case("sst")
        })
}

fn contains_marker(haystack: &[u8], needle: &[u8]) -> bool {
    haystack
        .windows(needle.len())
        .any(|window| window == needle)
}

/// Every profile directory we should look at, deduplicated by real path.
fn collect_roots(home: &Path, config_home: &Path) -> Vec<Root> {
    let mut roots = Vec::new();
    push_profile_children(&mut roots, config_home, InstallKind::Native);

    // Flatpak: ~/.var/app/<app-id>/config/<profile>
    let flatpak_apps = home.join(".var/app");
    for app in read_dirs(&flatpak_apps) {
        push_profile_children(&mut roots, &app.join("config"), InstallKind::Flatpak);
    }

    // Snap: ~/snap/<snap>/current/.config/<profile>
    for snap in read_dirs(&home.join("snap")) {
        push_profile_children(&mut roots, &snap.join("current/.config"), InstallKind::Snap);
    }

    let mut seen: HashSet<PathBuf> = HashSet::new();
    roots.retain(|root| {
        seen.insert(fs::canonicalize(&root.profile).unwrap_or_else(|_| root.profile.clone()))
    });
    roots
}

fn push_profile_children(roots: &mut Vec<Root>, dir: &Path, install: InstallKind) {
    for child in read_dirs(dir) {
        let Some(name) = child.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        let Some(client) = ClientKind::from_dir_name(name) else {
            continue;
        };
        roots.push(Root {
            profile: child,
            client,
            install,
        });
    }
}

fn read_dirs(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .map(|entry| entry.path())
        .collect()
}

/// Finds `Local Storage/leveldb` directories below a profile directory.
///
/// The official client keeps it at the root; forks put an Electron userData tree
/// in `sessionData`, and some nest it one level deeper, so we walk a little.
fn find_storages(profile: &Path) -> Vec<PathBuf> {
    let mut storages = Vec::new();
    let mut queue: Vec<(PathBuf, usize)> = vec![(profile.to_path_buf(), 0)];

    while let Some((dir, depth)) = queue.pop() {
        if depth > MAX_WALK_DEPTH {
            continue;
        }
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            if !entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                continue;
            }
            let path = entry.path();
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name.eq_ignore_ascii_case("leveldb")
                && dir.file_name().is_some_and(|parent| {
                    parent
                        .to_string_lossy()
                        .eq_ignore_ascii_case("Local Storage")
                })
            {
                storages.push(path);
                continue;
            }
            if is_skippable_dir(&name) {
                continue;
            }
            queue.push((path, depth + 1));
        }
    }

    storages.sort();
    storages
}

/// Chromium caches can be hundreds of megabytes and never hold a token.
fn is_skippable_dir(name: &str) -> bool {
    matches!(
        name.to_ascii_lowercase().as_str(),
        "cache"
            | "gpucache"
            | "code cache"
            | "dawncache"
            | "dawnwebgpucache"
            | "dawngraphitecache"
            | "blob_storage"
            | "service worker"
            | "indexeddb"
            | "session storage"
            | "shared_proto_db"
            | "shared dictionary"
            | "webrtcvideostats"
            | "videodecodestats"
            | "dictionaries"
            | "crashpad"
            | "messageloggerdata"
            | "node_modules"
    )
}

fn token_regex() -> &'static Regex {
    static RE: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?x)
            mfa\.[A-Za-z0-9_-]{80,90}
            |
            [A-Za-z0-9_-]{23,32}\.[A-Za-z0-9_-]{6,7}\.[A-Za-z0-9_-]{25,45}
            ",
        )
        .expect("token regex is valid")
    })
}

/// Pulls every plausible Discord token out of raw LevelDB bytes.
///
/// Chromium stores localStorage values both as UTF-8 and as UTF-16LE, so both
/// views are searched. Candidates are then filtered: a three part token only
/// counts when its first segment base64url-decodes to a real snowflake.
pub fn extract_tokens(bytes: &[u8]) -> Vec<String> {
    let mut tokens: Vec<String> = Vec::new();

    let ascii = String::from_utf8_lossy(bytes);
    collect_from(&ascii, &mut tokens, true);

    // LevelDB records are not guaranteed to be 2-byte aligned, so scan both
    // even and odd offsets for UTF-16LE localStorage entries.
    let utf16_even = utf16le_ascii_view(bytes);
    collect_from(&utf16_even, &mut tokens, false);

    if bytes.len() > 1 {
        let utf16_odd = utf16le_ascii_view(&bytes[1..]);
        collect_from(&utf16_odd, &mut tokens, false);
    }

    tokens
}

fn collect_from(haystack: &str, tokens: &mut Vec<String>, require_left_boundary: bool) {
    for found in token_regex().find_iter(haystack) {
        if token_char_at(haystack[found.end()..].chars().next()) {
            continue;
        }
        if require_left_boundary {
            if token_char_at(haystack[..found.start()].chars().next_back()) {
                continue;
            }
            push_candidate(found.as_str(), tokens);
            continue;
        }
        // UTF-16 view: the localStorage key (`token`) sits directly in front of
        // the value, so the match can start one key too early. Try every suffix
        // that begins at a char boundary and take the first that is a token.
        for (offset, _) in found.as_str().char_indices() {
            if push_candidate(&found.as_str()[offset..], tokens) {
                break;
            }
        }
    }
}

fn push_candidate(candidate: &str, tokens: &mut Vec<String>) -> bool {
    if !looks_like_token(candidate) {
        return false;
    }
    if !tokens.iter().any(|token| token == candidate) {
        tokens.push(candidate.to_string());
    }
    true
}

fn token_char_at(value: Option<char>) -> bool {
    value.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '.')
}

/// Turns UTF-16LE bytes into an ASCII view, one char per code unit.
///
/// Non-ASCII units become U+FFFD, which the token character class rejects, so a
/// UTF-16 token is found without inventing characters.
fn utf16le_ascii_view(bytes: &[u8]) -> String {
    let mut view = String::with_capacity(bytes.len() / 2);
    for pair in bytes.chunks_exact(2) {
        let unit = u16::from_le_bytes([pair[0], pair[1]]);
        if unit < 0x80 {
            view.push(unit as u8 as char);
        } else {
            view.push('\u{FFFD}');
        }
    }
    view
}

/// Strict check: either an `mfa.` token, or a three part token whose first
/// segment is a valid snowflake.
pub fn looks_like_token(candidate: &str) -> bool {
    if let Some(rest) = candidate.strip_prefix("mfa.") {
        return (80..=90).contains(&rest.len())
            && rest
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    }
    parse_user_id(candidate).is_some()
}

/// Decodes the account id Discord puts in front of every token.
pub fn parse_user_id(token: &str) -> Option<u64> {
    let mut parts = token.split('.');
    let head = parts.next()?;
    let middle = parts.next()?;
    let tail = parts.next()?;
    if parts.next().is_some() {
        return None;
    }
    if !(6..=7).contains(&middle.len()) || !(25..=45).contains(&tail.len()) {
        return None;
    }

    let decoded = base64url_decode(head)?;
    let text = std::str::from_utf8(&decoded).ok()?;
    if !(17..=20).contains(&text.len()) || !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let id: u64 = text.parse().ok()?;
    // Discord snowflakes are < 2^63 and no account predates 2015, so anything
    // below 1e16 is either a stray number or a different token format.
    (id >= 10_000_000_000_000_000).then_some(id)
}

fn base64url_decode(input: &str) -> Option<Vec<u8>> {
    if input.len() % 4 == 1 {
        return None;
    }
    let mut out = Vec::with_capacity(input.len() * 3 / 4);
    let mut accumulator: u32 = 0;
    let mut bits: u8 = 0;
    for byte in input.bytes() {
        let value = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'-' => 62,
            b'_' => 63,
            _ => return None,
        };
        accumulator = (accumulator << 6) | u32::from(value);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((accumulator >> bits) as u8);
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_non_client_dirs() {
        assert_eq!(ClientKind::from_dir_name("google-chrome"), None);
        assert_eq!(ClientKind::from_dir_name("discord-quest-gtk"), None);
        assert_eq!(
            ClientKind::from_dir_name("discord"),
            Some(ClientKind::Discord)
        );
        assert_eq!(
            ClientKind::from_dir_name("Equibop"),
            Some(ClientKind::Equibop)
        );
    }
}
