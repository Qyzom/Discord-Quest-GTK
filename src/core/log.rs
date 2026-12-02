//! Diagnostics log shared by the engine and the GTK log view.
//!
//! Nothing in here may carry a token. [`redact`] is the last line of defence: any
//! string that reaches a log line or an error message is scrubbed of Discord
//! token shaped substrings first.

use std::sync::OnceLock;

use regex::Regex;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Info,
    Success,
    Warn,
    Error,
}

#[derive(Debug, Clone)]
pub struct LogEntry {
    pub level: Level,
    pub text: String,
}

impl LogEntry {
    pub fn new(level: Level, text: impl Into<String>) -> Self {
        Self {
            level,
            text: redact(&text.into()),
        }
    }

    pub fn info(text: impl Into<String>) -> Self {
        Self::new(Level::Info, text)
    }

    pub fn success(text: impl Into<String>) -> Self {
        Self::new(Level::Success, text)
    }

    pub fn warn(text: impl Into<String>) -> Self {
        Self::new(Level::Warn, text)
    }

    pub fn error(text: impl Into<String>) -> Self {
        Self::new(Level::Error, text)
    }
}

fn token_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?x)
            mfa\.[A-Za-z0-9_-]{80,90}
            |
            [A-Za-z0-9_-]{24,32}\.[A-Za-z0-9_-]{6,7}\.[A-Za-z0-9_-]{25,45}
            ",
        )
        .expect("token redaction regex is valid")
    })
}

/// Replaces anything that looks like a Discord token with a fixed marker.
///
/// This is deliberately broader than [`crate::core::token::looks_like_token`]:
/// for logging, a false positive is free and a missed token is not.
pub fn redact(text: &str) -> String {
    token_regex()
        .replace_all(text, "[token redacted]")
        .into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_three_part_tokens() {
        // Built from parts on purpose: a contiguous token-shaped string in the
        // source trips secret scanners, and this fixture is not a credential.
        let token = concat!(
            "MTI1MzU1NTkyOTI3NDY0NjYyOQ",
            ".GaBcDe.",
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
        );
        let line = format!("Authorization: {token}");
        assert!(!redact(&line).contains(token));
        assert!(redact(&line).contains("[token redacted]"));
    }

    #[test]
    fn leaves_ordinary_text_alone() {
        let line = "Найдено 2 аккаунта в 3 клиентах";
        assert_eq!(redact(line), line);
    }
}
