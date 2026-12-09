//! Google Gemini generateContent.
use super::{b64, post_json, u32_at, AiError, AiProvider, AiReply, ProviderConfig};
use async_trait::async_trait;
use serde_json::{json, Value};

pub(super) struct Gemini { pub cfg: ProviderConfig, pub key: Option<String>, pub client: reqwest::Client }

impl Gemini {
    async fn call(&self, system: &str, parts: Value) -> Result<AiReply, AiError> {
        let key = self.key.as_deref().ok_or(AiError::Auth)?;
        let url = format!("{}/models/{}:generateContent", self.cfg.endpoint.trim_end_matches('/'), self.cfg.model);
        let body = json!({
            "systemInstruction": { "parts": [{ "text": system }] },
            "contents": [{ "role": "user", "parts": parts }],
            "generationConfig": { "temperature": 0, "responseMimeType": "application/json" }
        });
        let v = post_json(self.client.post(url).header("x-goog-api-key", key), &body).await?;
        let parts = v.pointer("/candidates/0/content/parts").and_then(Value::as_array)
            .ok_or_else(|| AiError::BadResponse("no candidate content (possibly blocked)".into()))?;
        let text: String = parts.iter().filter_map(|p| p.get("text").and_then(Value::as_str)).collect();
        Ok(AiReply { text, input_tokens: u32_at(&v, "/usageMetadata/promptTokenCount"), output_tokens: u32_at(&v, "/usageMetadata/candidatesTokenCount") })
    }
}

#[async_trait]
impl AiProvider for Gemini {
    fn config(&self) -> &ProviderConfig { &self.cfg }
    async fn vision(&self, system: &str, user: &str, png: &[u8]) -> Result<AiReply, AiError> {
        self.call(system, json!([{ "text": user }, { "inline_data": { "mime_type": "image/png", "data": b64(png) } }])).await
    }
    async fn text(&self, system: &str, user: &str) -> Result<AiReply, AiError> { self.call(system, json!([{ "text": user }])).await }
}
