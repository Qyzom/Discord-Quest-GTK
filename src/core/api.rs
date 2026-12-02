//! Discord REST client: the small surface we need to say whether a discovered
//! token is still alive, and later to read quests.
//!
//! Nothing here retries in a loop and nothing here logs a credential. Errors are
//! scrubbed through [`crate::core::log::redact`] before they become user visible.

use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::core::log::{redact, LogEntry};
use crate::core::token::SecretToken;

const API: &str = "https://discord.com/api/v10";
const TIMEOUT: Duration = Duration::from_secs(15);

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Identity {
    pub id: String,
    pub username: String,
    pub global_name: Option<String>,
    pub discriminator: Option<String>,
    pub avatar: Option<String>,
}

impl Identity {
    pub fn display_name(&self) -> String {
        self.global_name
            .as_deref()
            .filter(|name| !name.is_empty())
            .unwrap_or(&self.username)
            .to_string()
    }

    pub fn avatar_url(&self) -> Option<String> {
        let hash = self.avatar.as_deref()?;
        Some(format!(
            "https://cdn.discordapp.com/avatars/{}/{hash}.png?size=128",
            self.id
        ))
    }
}

#[derive(Debug, Clone)]
pub enum VerifyError {
    Unauthorized,
    RateLimited,
    Http(u16),
    Network(String),
    Malformed(String),
}

impl VerifyError {
    /// A short, token free sentence for the UI and the log.
    pub fn message(&self) -> String {
        match self {
            Self::Unauthorized => "токен больше не действителен (401)".to_string(),
            Self::RateLimited => "Discord ограничил частоту запросов (429)".to_string(),
            Self::Http(status) => format!("Discord ответил HTTP {status}"),
            Self::Network(detail) => format!("сеть недоступна: {detail}"),
            Self::Malformed(detail) => format!("неожиданный ответ Discord: {detail}"),
        }
    }

    pub fn log_entry(&self, who: &str) -> LogEntry {
        LogEntry::error(format!("{who}: {}", self.message()))
    }
}

#[derive(Deserialize)]
struct MeResponse {
    id: String,
    username: String,
    #[serde(default)]
    global_name: Option<String>,
    #[serde(default)]
    discriminator: Option<String>,
    #[serde(default)]
    avatar: Option<String>,
}

/// Calls `GET /users/@me` with the token. Blocking on purpose: the caller runs it
/// on a worker thread, never on the GTK main loop.
pub fn verify(token: &SecretToken) -> Result<Identity, VerifyError> {
    let client = reqwest::blocking::Client::builder()
        .timeout(TIMEOUT)
        .user_agent(user_agent())
        .build()
        .map_err(|err| VerifyError::Network(redact(&err.to_string())))?;

    let response = client
        .get(format!("{API}/users/@me"))
        .header("Authorization", token.expose())
        .send()
        .map_err(|err| VerifyError::Network(redact(&err.to_string())))?;

    match response.status().as_u16() {
        200 => {
            let me: MeResponse = response
                .json()
                .map_err(|err| VerifyError::Malformed(redact(&err.to_string())))?;
            Ok(Identity {
                id: me.id,
                username: me.username,
                global_name: me.global_name.filter(|name| !name.is_empty()),
                discriminator: me.discriminator,
                avatar: me.avatar,
            })
        }
        401 | 403 => Err(VerifyError::Unauthorized),
        429 => Err(VerifyError::RateLimited),
        status => Err(VerifyError::Http(status)),
    }
}

pub fn user_agent() -> String {
    format!(
        "Discord-Quest-GTK/{} (+https://github.com/Qyzom/Discord-Quest-GTK)",
        env!("CARGO_PKG_VERSION")
    )
}
