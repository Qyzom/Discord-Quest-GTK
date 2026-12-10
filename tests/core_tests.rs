//! Unit tests for the parts of the engine that must never regress: token
//! parsing, byte level extraction, and the client/profile walk.

use std::fs;
use std::path::{Path, PathBuf};

use discord_quest_gtk::core::log;
use discord_quest_gtk::core::token::{self, ClientKind, InstallKind};

const UID_A: &str = "1253555929274646629";
const UID_B: &str = "1210878970472570931";

fn sandbox(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("dqgtk-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("sandbox");
    dir
}

fn write(path: &Path, bytes: &[u8]) {
    fs::create_dir_all(path.parent().expect("parent")).expect("dirs");
    fs::write(path, bytes).expect("write");
}

fn b64url(input: &str) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let bytes = input.as_bytes();
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        out.push(ALPHABET[((n >> 18) & 63) as usize] as char);
        out.push(ALPHABET[((n >> 12) & 63) as usize] as char);
        if chunk.len() > 1 {
            out.push(ALPHABET[((n >> 6) & 63) as usize] as char);
        }
        if chunk.len() > 2 {
            out.push(ALPHABET[(n & 63) as usize] as char);
        }
    }
    out
}

fn token_for(user_id: &str) -> String {
    format!("{}.GaBcDe.{}", b64url(user_id), "a".repeat(38))
}

fn utf16le(text: &str) -> Vec<u8> {
    text.encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect::<Vec<u8>>()
}

#[test]
fn reads_snowflake_out_of_a_token() {
    let token = token_for(UID_A);
    assert_eq!(token::parse_user_id(&token), Some(UID_A.parse().unwrap()));
}

#[test]
fn rejects_head_that_is_not_a_snowflake() {
    let token = format!("{}.GaBcDe.{}", b64url("not-a-number"), "a".repeat(38));
    assert_eq!(token::parse_user_id(&token), None);
    assert!(!token::looks_like_token(&token));
}

#[test]
fn rejects_too_short_or_too_long_tails() {
    let head = b64url(UID_A);
    assert_eq!(token::parse_user_id(&format!("{head}.GaBcDe.short")), None);
    assert_eq!(
        token::parse_user_id(&format!("{head}.GaBcDe.{}", "a".repeat(60))),
        None
    );
}

#[test]
fn accepts_mfa_tokens() {
    let token = format!("mfa.{}", "A".repeat(84));
    assert!(token::looks_like_token(&token));
}

#[test]
fn extract_finds_plaintext_and_ignores_prose() {
    let token = token_for(UID_A);
    let bytes = format!("key token value {token} trailing").into_bytes();
    assert_eq!(token::extract_tokens(&bytes), vec![token]);

    assert!(token::extract_tokens(b"no credentials in this file").is_empty());
}

#[test]
fn extract_finds_utf16le_token() {
    let token = token_for(UID_B);
    let mut bytes = utf16le("token");
    bytes.extend(utf16le(&token));
    assert_eq!(token::extract_tokens(&bytes), vec![token]);
}

#[test]
fn extract_rejects_token_glued_into_a_longer_blob() {
    let token = token_for(UID_A);
    let bytes = format!("AAAA{token}").into_bytes();
    assert!(token::extract_tokens(&bytes).is_empty());
}

#[test]
fn classifies_known_and_unknown_clients() {
    assert_eq!(
        ClientKind::from_dir_name("discord"),
        Some(ClientKind::Discord)
    );
    assert_eq!(
        ClientKind::from_dir_name("discordcanary"),
        Some(ClientKind::Canary)
    );
    assert_eq!(
        ClientKind::from_dir_name("vesktop"),
        Some(ClientKind::Vesktop)
    );
    assert_eq!(
        ClientKind::from_dir_name("equibop"),
        Some(ClientKind::Equibop)
    );
    assert_eq!(
        ClientKind::from_dir_name("legcord"),
        Some(ClientKind::Legcord)
    );
    assert_eq!(ClientKind::from_dir_name("google-chrome"), None);
    assert_eq!(ClientKind::from_dir_name("discord-quest-gtk"), None);
}

#[test]
fn scans_native_and_flatpak_profiles() {
    let home = sandbox("native-and-flatpak");
    let config_home = home.join(".config");

    let native_storage = config_home.join("discord/Local Storage/leveldb");
    write(
        &native_storage.join("000003.log"),
        token_for(UID_A).as_bytes(),
    );

    let flatpak_storage =
        home.join(".var/app/org.equicord.equibop/config/equibop/sessionData/Local Storage/leveldb");
    write(
        &flatpak_storage.join("002536.ldb"),
        token_for(UID_B).as_bytes(),
    );

    let report = token::scan(&home, &config_home);
    assert_eq!(report.accounts.len(), 2, "two distinct accounts");

    let account_a = report
        .accounts
        .iter()
        .find(|account| account.user_id == Some(UID_A.parse().unwrap()))
        .expect("account A");
    assert_eq!(account_a.sources.len(), 1);
    assert_eq!(account_a.sources[0].client, ClientKind::Discord);
    assert_eq!(account_a.sources[0].install, InstallKind::Native);
    assert!(account_a.sources[0]
        .storage
        .ends_with("Local Storage/leveldb"));

    let account_b = report
        .accounts
        .iter()
        .find(|account| account.user_id == Some(UID_B.parse().unwrap()))
        .expect("account B");
    assert_eq!(account_b.sources[0].client, ClientKind::Equibop);
    assert_eq!(account_b.sources[0].install, InstallKind::Flatpak);

    let with_tokens = report
        .clients
        .iter()
        .filter(|client| client.tokens > 0)
        .count();
    assert_eq!(with_tokens, 2);
}

#[test]
fn merges_the_same_account_seen_in_two_clients() {
    let home = sandbox("dedupe");
    let config_home = home.join(".config");
    let token = token_for(UID_A);

    write(
        &config_home.join("discord/Local Storage/leveldb/000003.log"),
        token.as_bytes(),
    );
    write(
        &home.join(".var/app/dev.vencord.Vesktop/config/vesktop/sessionData/Local Storage/leveldb/000004.log"),
        token.as_bytes(),
    );

    let report = token::scan(&home, &config_home);
    assert_eq!(report.accounts.len(), 1);
    assert_eq!(report.accounts[0].sources.len(), 2);
}

#[test]
fn ignores_non_client_electron_profiles() {
    let home = sandbox("non-client");
    let config_home = home.join(".config");
    write(
        &config_home.join("google-chrome-for-testing/Local Storage/leveldb/000003.log"),
        token_for(UID_A).as_bytes(),
    );
    write(
        &config_home.join("discord-quest-gtk/Local Storage/leveldb/000003.log"),
        token_for(UID_B).as_bytes(),
    );

    let report = token::scan(&home, &config_home);
    assert!(report.accounts.is_empty());
}

#[test]
fn mfa_tokens_survive_the_scan_without_a_user_id() {
    let home = sandbox("mfa");
    let config_home = home.join(".config");
    let token = format!("mfa.{}", "B".repeat(84));
    write(
        &config_home.join("discordcanary/Local Storage/leveldb/000003.log"),
        token.as_bytes(),
    );

    let report = token::scan(&home, &config_home);
    assert_eq!(report.accounts.len(), 1);
    assert_eq!(report.accounts[0].user_id, None);
    assert_eq!(report.accounts[0].token.expose(), token);
}

#[test]
fn token_never_reaches_a_log_line() {
    let token = token_for(UID_A);
    let line = format!("Authorization: {token}");
    let redacted = log::redact(&line);
    assert!(!redacted.contains(&token));
    assert!(redacted.contains("[token redacted]"));
}

#[test]
fn debug_output_of_a_token_is_redacted() {
    let secret = token::SecretToken::new(token_for(UID_A));
    assert_eq!(format!("{secret:?}"), "SecretToken(<redacted>)");
    assert!(!format!("{secret:?}").contains(secret.expose()));
}

#[test]
fn api_error_messages_are_redacted_too() {
    use discord_quest_gtk::core::api::ApiError;

    let token = token_for(UID_A);
    let error = ApiError::Http {
        status: 400,
        message: format!("bad token {token}"),
    };
    assert!(!error.message().contains(&token));
    assert!(error.message().contains("[token redacted]"));

    let network = ApiError::Network(format!("POST https://discord.com/{token}"));
    assert!(!network.message().contains(&token));
}

#[test]
fn stored_token_debug_is_redacted() {
    use discord_quest_gtk::core::vault::StoredToken;

    let tok = token_for(UID_A);
    let stored = StoredToken {
        user_id: Some(123456),
        token: tok.clone(),
        client_name: "Discord".to_string(),
    };
    let dbg = format!("{stored:?}");
    assert!(!dbg.contains(&tok));
    assert!(dbg.contains("[token redacted]"));
}

#[test]
fn seventeen_digit_snowflake_token_is_redacted_and_extracted() {
    let tok = token_for("12345678901234567");
    let first_part = tok.split('.').next().unwrap();
    assert_eq!(first_part.len(), 23);

    let redacted = log::redact(&format!("token={tok}"));
    assert!(!redacted.contains(&tok));
    assert!(redacted.contains("[token redacted]"));

    let extracted = token::extract_tokens(tok.as_bytes());
    assert_eq!(extracted, vec![tok]);
}

#[test]
fn active_hours_and_daily_limit_behave_as_expected() {
    use discord_quest_gtk::core::config::Settings;
    use discord_quest_gtk::core::engine::{effective_daily_limit, is_within_active_hours};

    // Normal daytime window 09:00..23:00
    assert!(is_within_active_hours(9, 23, 12 * 60, 0, 0));
    assert!(!is_within_active_hours(9, 23, 8 * 60 + 59, 0, 0));
    assert!(!is_within_active_hours(9, 23, 23 * 60, 0, 0));

    // Overnight window 22:00..06:00
    assert!(is_within_active_hours(22, 6, 23 * 60, 0, 0));
    assert!(is_within_active_hours(22, 6, 3 * 60, 0, 0));
    assert!(!is_within_active_hours(22, 6, 12 * 60, 0, 0));

    // Daily limit determinism and bounds
    assert_eq!(effective_daily_limit(0, 2, "acc1", "2026-12-10"), 0);
    let lim = effective_daily_limit(5, 2, "acc1", "2026-12-10");
    assert!((3..=7).contains(&lim));
    assert_eq!(lim, effective_daily_limit(5, 2, "acc1", "2026-12-10"));

    // Settings normalize clamps min <= max
    let mut s = Settings {
        heartbeat_min_s: 60,
        heartbeat_max_s: 20,
        between_min_s: 300,
        between_max_s: 100,
        active_start_hour: 99,
        ..Settings::default()
    };
    s.normalize();
    assert_eq!(s.heartbeat_max_s, 60);
    assert_eq!(s.between_max_s, 300);
    assert_eq!(s.active_start_hour, 23);
}
