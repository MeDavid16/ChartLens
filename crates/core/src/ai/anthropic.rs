//! Anthropic Messages API.
use super::{b64, post_json, u32_at, AiError, AiProvider, AiReply, ProviderConfig};
use async_trait::async_trait;
use serde_json::{json, Value};

pub(super) struct Anthropic { pub cfg: ProviderConfig, pub key: Option<String>, pub client: reqwest::Client }

impl Anthropic {
    async fn call(&self, system: &str, content: Value) -> Result<AiReply, AiError> {
        let key = self.key.as_deref().ok_or(AiError::Auth)?;
        let url = format!("{}/messages", self.cfg.endpoint.trim_end_matches('/'));
        let body = json!({ "model": self.cfg.model, "max_tokens": 4096, "temperature": 0, "system": system,
            "messages": [{ "role": "user", "content": content }] });
        let rb = self.client.post(url).header("x-api-key", key).header("anthropic-version", "2023-06-01");
        let v = post_json(rb, &body).await?;
        let blocks = v.get("content").and_then(Value::as_array).ok_or_else(|| AiError::BadResponse("no content".into()))?;
        let text: String = blocks.iter().filter(|b| b.get("type").and_then(Value::as_str) == Some("text"))
            .filter_map(|b| b.get("text").and_then(Value::as_str)).collect();
        Ok(AiReply { text, input_tokens: u32_at(&v, "/usage/input_tokens"), output_tokens: u32_at(&v, "/usage/output_tokens") })
    }
}

#[async_trait]
impl AiProvider for Anthropic {
    fn config(&self) -> &ProviderConfig { &self.cfg }
    async fn vision(&self, system: &str, user: &str, png: &[u8]) -> Result<AiReply, AiError> {
        self.call(system, json!([
            { "type": "image", "source": { "type": "base64", "media_type": "image/png", "data": b64(png) } },
            { "type": "text", "text": user }
        ])).await
    }
    async fn text(&self, system: &str, user: &str) -> Result<AiReply, AiError> { self.call(system, json!(user)).await }
}
