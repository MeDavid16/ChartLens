//! AI providers. Every provider only *describes* the chart; scoring is done in code.
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::time::Duration;

mod anthropic;
pub mod chain;
mod gemini;
mod openai_compat;
pub mod prompts;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ProviderKind { Local, Gemini, Anthropic }

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ProviderConfig {
    pub id: String,
    pub kind: ProviderKind,
    pub label: String,
    pub endpoint: String,
    pub model: String,
    pub enabled: bool,
    /// Paid providers are subject to the daily spend cap.
    pub paid: bool,
    pub usd_per_mtok_in: f64,
    pub usd_per_mtok_out: f64,
}

impl ProviderConfig {
    /// Name of this provider's key in the OS keyring.
    pub fn secret_name(&self) -> String { format!("provider:{}", self.id) }
    pub fn is_cloud(&self) -> bool { self.kind != ProviderKind::Local }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AiReply { pub text: String, pub input_tokens: u32, pub output_tokens: u32 }

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum AiError {
    #[error("not reachable ({0})")]
    Unreachable(String),
    #[error("timed out")]
    Timeout,
    #[error("API key missing or rejected")]
    Auth,
    #[error("rate limited")]
    RateLimited,
    #[error("HTTP {0}: {1}")]
    Http(u16, String),
    #[error("unexpected response: {0}")]
    BadResponse(String),
}

#[async_trait]
pub trait AiProvider: Send + Sync {
    fn config(&self) -> &ProviderConfig;
    async fn vision(&self, system: &str, user: &str, png: &[u8]) -> Result<AiReply, AiError>;
    async fn text(&self, system: &str, user: &str) -> Result<AiReply, AiError>;
}

pub fn build(cfg: &ProviderConfig, api_key: Option<String>) -> Box<dyn AiProvider> {
    let client = http_client(cfg.kind == ProviderKind::Local);
    match cfg.kind {
        ProviderKind::Local => Box::new(openai_compat::OpenAiCompat { cfg: cfg.clone(), key: api_key, client }),
        ProviderKind::Gemini => Box::new(gemini::Gemini { cfg: cfg.clone(), key: api_key, client }),
        ProviderKind::Anthropic => Box::new(anthropic::Anthropic { cfg: cfg.clone(), key: api_key, client }),
    }
}

/// Connect timeout 3 s so a sleeping desktop is skipped quickly; local models
/// get 90 s to answer, cloud models 60 s.
fn http_client(local: bool) -> reqwest::Client {
    reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(3))
        .timeout(Duration::from_secs(if local { 90 } else { 60 }))
        .user_agent(concat!("ChartLensAI/", env!("CARGO_PKG_VERSION")))
        .build()
        .expect("HTTP client")
}

pub(crate) fn b64(png: &[u8]) -> String {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.encode(png)
}

/// Send, map transport and status errors, return JSON.
pub(crate) async fn post_json(rb: reqwest::RequestBuilder, body: &serde_json::Value) -> Result<serde_json::Value, AiError> {
    let resp = rb.json(body).send().await.map_err(|e| {
        if e.is_timeout() { AiError::Timeout } else if e.is_connect() { AiError::Unreachable(crate::redact::redact(&e.to_string())) } else { AiError::Unreachable(crate::redact::redact(&e.to_string())) }
    })?;
    let status = resp.status().as_u16();
    let text = resp.text().await.map_err(|e| if e.is_timeout() { AiError::Timeout } else { AiError::BadResponse(e.to_string()) })?;
    match status {
        200..=299 => serde_json::from_str(&text).map_err(|_| AiError::BadResponse("response was not JSON".into())),
        401 | 403 => Err(AiError::Auth),
        429 => Err(AiError::RateLimited),
        _ => Err(AiError::Http(status, crate::redact::redact(&text.chars().take(300).collect::<String>()))),
    }
}

pub(crate) fn u32_at(v: &serde_json::Value, ptr: &str) -> u32 { v.pointer(ptr).and_then(|x| x.as_u64()).unwrap_or(0) as u32 }
