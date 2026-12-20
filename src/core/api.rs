//! Discord REST client for quests and identity.
//!
//! The requests are shaped like the official Linux desktop client: same user
//! agent, same `X-Super-Properties`. That is not a guarantee of anything, but a
//! request that looks like a browser fetch from a Rust binary is a much louder
//! signal than one that looks like the client Discord shipped.
//!
//! Everything here is blocking and belongs on a worker thread. Nothing logs a
//! credential; errors are scrubbed through [`crate::core::log::redact`].

use std::time::Duration;

use base64::Engine;
use reqwest::blocking::{Client, RequestBuilder, Response};
use reqwest::StatusCode;
use serde::{Deserialize, Serialize};

use crate::core::log::redact;
use crate::core::quest::{QuestFeed, UserStatus};
use crate::core::token::SecretToken;

const API: &str = "https://discord.com/api/v10";
const TIMEOUT: Duration = Duration::from_secs(20);

/// Build number and Electron version of a recent stable Linux build. Discord
/// does not verify these against a release manifest, but a wildly old value is
/// an easy outlier, so this is bumped with the client.
const CLIENT_VERSION: &str = "1.0.9255";
const CLIENT_BUILD: u64 = 400_000;
const CHROME_VERSION: &str = "138.0.7204.251";
const ELECTRON_VERSION: &str = "37.2.6";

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
pub enum ApiError {
    Unauthorized,
    RateLimited {
        retry_after: f64,
    },
    /// Discord wants an hCaptcha token, which only the client UI can produce.
    Captcha,
    Http {
        status: u16,
        message: String,
    },
    Network(String),
    Malformed(String),
}

impl ApiError {
    /// Every user-visible error string goes through [`crate::core::log::redact`]:
    /// a body or a URL detail must never be able to carry a token.
    pub fn message(&self) -> String {
        crate::core::log::redact(&self.raw_message())
    }

    fn raw_message(&self) -> String {
        match self {
            Self::Unauthorized => "token is no longer valid (401)".to_string(),
            Self::RateLimited { retry_after } => {
                format!("Discord rate limited requests (429, {retry_after:.0} s)")
            }
            Self::Captcha => {
                "Discord requires a CAPTCHA — claim this reward in the client".to_string()
            }
            Self::Http { status, message } => {
                if message.is_empty() {
                    format!("Discord returned HTTP {status}")
                } else {
                    format!("Discord returned HTTP {status}: {message}")
                }
            }
            Self::Network(detail) => format!("network unavailable: {detail}"),
            Self::Malformed(detail) => format!("unexpected Discord response: {detail}"),
        }
    }

    pub fn is_unauthorized(&self) -> bool {
        matches!(self, Self::Unauthorized)
    }

    pub fn retry_after(&self) -> Option<f64> {
        match self {
            Self::RateLimited { retry_after } => Some(*retry_after),
            _ => None,
        }
    }

    pub fn log_entry(&self, who: &str) -> crate::core::log::LogEntry {
        crate::core::log::LogEntry::error(format!("{who}: {}", self.message()))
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

#[derive(Deserialize)]
struct Channel {
    id: String,
    #[serde(default)]
    #[serde(rename = "type")]
    kind: i64,
}

#[derive(Deserialize)]
struct Guild {
    id: String,
}

#[derive(Deserialize)]
struct GuildChannel {
    id: String,
    #[serde(default)]
    #[serde(rename = "type")]
    kind: i64,
}

#[derive(Deserialize)]
struct DiscordErrorBody {
    #[serde(default)]
    message: String,
    #[serde(default)]
    retry_after: Option<f64>,
    #[serde(default)]
    captcha_key: Option<serde_json::Value>,
    #[serde(default)]
    captcha_sitekey: Option<String>,
}

/// A token bound to an HTTP client and the headers the desktop client sends.
pub struct DiscordApi {
    client: Client,
    token: SecretToken,
}

impl DiscordApi {
    pub fn new(token: SecretToken) -> Result<Self, ApiError> {
        let mut headers = reqwest::header::HeaderMap::new();
        headers.insert(
            reqwest::header::AUTHORIZATION,
            reqwest::header::HeaderValue::from_str(token.expose())
                .map_err(|_| ApiError::Unauthorized)?,
        );
        headers.insert(
            "X-Super-Properties",
            reqwest::header::HeaderValue::from_str(&super_properties())
                .map_err(|_| ApiError::Malformed("super properties".into()))?,
        );
        headers.insert(
            reqwest::header::ACCEPT,
            reqwest::header::HeaderValue::from_static("*/*"),
        );
        headers.insert(
            reqwest::header::CONTENT_TYPE,
            reqwest::header::HeaderValue::from_static("application/json"),
        );
        headers.insert(
            "X-Discord-Locale",
            reqwest::header::HeaderValue::from_static("en-US"),
        );
        headers.insert(
            "X-Discord-Timezone",
            reqwest::header::HeaderValue::from_static("UTC"),
        );
        headers.insert(
            reqwest::header::ORIGIN,
            reqwest::header::HeaderValue::from_static("https://discord.com"),
        );
        headers.insert(
            reqwest::header::REFERER,
            reqwest::header::HeaderValue::from_static("https://discord.com/channels/@me"),
        );

        let client = Client::builder()
            .timeout(TIMEOUT)
            .user_agent(user_agent())
            .default_headers(headers)
            .build()
            .map_err(|err| ApiError::Network(redact(&err.to_string())))?;

        Ok(Self { client, token })
    }

    pub fn token(&self) -> &SecretToken {
        &self.token
    }

    /// `GET /users/@me`
    pub fn verify(&self) -> Result<Identity, ApiError> {
        let response = self.send(self.client.get(format!("{API}/users/@me")))?;
        let me: MeResponse = response
            .json()
            .map_err(|err| ApiError::Malformed(redact(&err.to_string())))?;
        Ok(Identity {
            id: me.id,
            username: me.username,
            global_name: me.global_name.filter(|name| !name.is_empty()),
            discriminator: me.discriminator,
            avatar: me.avatar,
        })
    }

    /// `GET /quests/@me`
    pub fn fetch_quests(&self) -> Result<QuestFeed, ApiError> {
        let response = self.send(self.client.get(format!("{API}/quests/@me")))?;
        response
            .json()
            .map_err(|err| ApiError::Malformed(redact(&err.to_string())))
    }

    /// `POST /quests/{id}/enroll`
    pub fn enroll(&self, quest_id: &str, sealed: Option<&str>) -> Result<UserStatus, ApiError> {
        let body = serde_json::json!({
            "location": 11,
            "is_targeted": false,
            "metadata_sealed": null,
            "traffic_metadata_sealed": sealed,
        });
        let response = self.send(
            self.client
                .post(format!("{API}/quests/{quest_id}/enroll"))
                .json(&body),
        )?;
        response
            .json()
            .map_err(|err| ApiError::Malformed(redact(&err.to_string())))
    }

    /// `POST /quests/{id}/heartbeat` with a voice/DM stream key.
    pub fn heartbeat(
        &self,
        quest_id: &str,
        application_id: &str,
        stream_key: &str,
        terminal: bool,
    ) -> Result<UserStatus, ApiError> {
        let body = serde_json::json!({
            "stream_key": stream_key,
            "application_id": application_id,
            "terminal": terminal,
        });
        let response = self.send(
            self.client
                .post(format!("{API}/quests/{quest_id}/heartbeat"))
                .json(&body),
        )?;
        response
            .json()
            .map_err(|err| ApiError::Malformed(redact(&err.to_string())))
    }

    /// `POST /quests/{id}/video-progress`
    pub fn video_progress(&self, quest_id: &str, timestamp: f64) -> Result<UserStatus, ApiError> {
        let body = serde_json::json!({ "timestamp": timestamp });
        let response = self.send(
            self.client
                .post(format!("{API}/quests/{quest_id}/video-progress"))
                .json(&body),
        )?;
        response
            .json()
            .map_err(|err| ApiError::Malformed(redact(&err.to_string())))
    }

    /// `POST /quests/{id}/claim-reward`
    pub fn claim(
        &self,
        quest_id: &str,
        sealed: Option<&str>,
    ) -> Result<serde_json::Value, ApiError> {
        let body = serde_json::json!({
            "platform": 0,
            "location": 11,
            "is_targeted": false,
            "metadata_sealed": null,
            "traffic_metadata_sealed": sealed,
        });
        let response = self.send(
            self.client
                .post(format!("{API}/quests/{quest_id}/claim-reward"))
                .json(&body),
        )?;
        response
            .json()
            .map_err(|err| ApiError::Malformed(redact(&err.to_string())))
    }

    /// A stream key Discord accepts for activity/desktop/stream heartbeats.
    ///
    /// For `prefer_guild = false`, a DM call is preferred (needs no server or
    /// second participant), falling back to the first visible voice channel.
    /// For `prefer_guild = true` (`STREAM_ON_DESKTOP`), a guild voice channel is
    /// preferred first, falling back to a DM call.
    pub fn stream_key(&self, user_id: &str) -> Result<String, ApiError> {
        self.stream_key_for(user_id, false)
    }

    pub fn stream_key_for(&self, user_id: &str, prefer_guild: bool) -> Result<String, ApiError> {
        if prefer_guild {
            if let Some(key) = self.first_guild_stream_key(user_id)? {
                return Ok(key);
            }
            if let Some(key) = self.first_dm_stream_key(user_id)? {
                return Ok(key);
            }
        } else {
            if let Some(key) = self.first_dm_stream_key(user_id)? {
                return Ok(key);
            }
            if let Some(key) = self.first_guild_stream_key(user_id)? {
                return Ok(key);
            }
        }

        Err(ApiError::Malformed(
            "no DM or voice channels available for stream_key".into(),
        ))
    }

    fn first_dm_stream_key(&self, user_id: &str) -> Result<Option<String>, ApiError> {
        let channels: Vec<Channel> = self
            .send(self.client.get(format!("{API}/users/@me/channels")))?
            .json()
            .map_err(|err| ApiError::Malformed(redact(&err.to_string())))?;
        Ok(channels
            .iter()
            .find(|channel| channel.kind == 1)
            .or_else(|| channels.iter().find(|channel| channel.kind == 3))
            .map(|dm| format!("call:{}:{user_id}", dm.id)))
    }

    fn first_guild_stream_key(&self, user_id: &str) -> Result<Option<String>, ApiError> {
        let guilds: Vec<Guild> = self
            .send(self.client.get(format!("{API}/users/@me/guilds")))?
            .json()
            .map_err(|err| ApiError::Malformed(redact(&err.to_string())))?;
        for guild in &guilds {
            let response = match self.send(
                self.client
                    .get(format!("{API}/guilds/{}/channels", guild.id)),
            ) {
                Ok(resp) => resp,
                Err(ApiError::Http {
                    status: 403 | 404, ..
                }) => continue,
                Err(err) => return Err(err),
            };
            let channels: Vec<GuildChannel> = response
                .json()
                .map_err(|err| ApiError::Malformed(redact(&err.to_string())))?;
            if let Some(voice) = channels.iter().find(|channel| channel.kind == 2) {
                return Ok(Some(format!("guild:{}:{}:{user_id}", guild.id, voice.id)));
            }
        }
        Ok(None)
    }

    fn send(&self, request: RequestBuilder) -> Result<Response, ApiError> {
        let response = request
            .send()
            .map_err(|err| ApiError::Network(redact(&err.to_string())))?;
        let status = response.status();
        if status.is_success() {
            return Ok(response);
        }

        let retry_after = response
            .headers()
            .get("retry-after")
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.parse::<f64>().ok())
            .filter(|value| value.is_finite() && *value >= 0.0);

        let body: Option<DiscordErrorBody> = response.json().ok();
        let message = body
            .as_ref()
            .map(|body| redact(&body.message))
            .unwrap_or_default();

        // Checked before 401/403: a challenge is not a dead token.
        let wants_captcha = body
            .as_ref()
            .is_some_and(|body| body.captcha_key.is_some() || body.captcha_sitekey.is_some());

        match status {
            _ if wants_captcha => Err(ApiError::Captcha),
            StatusCode::UNAUTHORIZED => Err(ApiError::Unauthorized),
            StatusCode::TOO_MANY_REQUESTS => Err(ApiError::RateLimited {
                retry_after: retry_after
                    .or_else(|| {
                        body.as_ref()
                            .and_then(|body| body.retry_after)
                            .filter(|value| value.is_finite() && *value >= 0.0)
                    })
                    .unwrap_or(5.0),
            }),
            _ => Err(ApiError::Http {
                status: status.as_u16(),
                message,
            }),
        }
    }
}

/// Kept for the identity check that predates the quest client.
pub fn verify(token: &SecretToken) -> Result<Identity, ApiError> {
    DiscordApi::new(token.clone())?.verify()
}

fn cdn_client() -> Option<&'static Client> {
    static CLIENT: std::sync::OnceLock<Option<Client>> = std::sync::OnceLock::new();
    CLIENT
        .get_or_init(|| {
            Client::builder()
                .timeout(Duration::from_secs(8))
                .build()
                .ok()
        })
        .as_ref()
}

/// Downloads a user's avatar image bytes from Discord CDN.
pub fn fetch_avatar(url: &str) -> Option<Vec<u8>> {
    if !url.starts_with("https://cdn.discordapp.com/") {
        return None;
    }
    let resp = cdn_client()?.get(url).send().ok()?;
    if !resp.status().is_success() {
        return None;
    }
    resp.bytes().ok().map(|b| b.to_vec())
}

fn super_properties() -> String {
    let payload = format!(
        "{{\"os\":\"Linux\",\"browser\":\"Discord Client\",\"device\":\"\",\
         \"system_locale\":\"en-US\",\"client_version\":\"{CLIENT_VERSION}\",\
         \"release_channel\":\"stable\",\"client_build_number\":{CLIENT_BUILD},\
         \"native_build_number\":null,\"client_event_source\":null}}"
    );
    base64::engine::general_purpose::STANDARD.encode(payload)
}

pub fn user_agent() -> String {
    format!(
        "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) \
         discord/{CLIENT_VERSION} Chrome/{CHROME_VERSION} Electron/{ELECTRON_VERSION} \
         Safari/537.36"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn super_properties_are_base64_json() {
        let decoded = base64::engine::general_purpose::STANDARD
            .decode(super_properties())
            .expect("base64");
        let json: serde_json::Value = serde_json::from_slice(&decoded).expect("json");
        assert_eq!(json["os"], "Linux");
        assert_eq!(json["client_version"], CLIENT_VERSION);
    }
}
