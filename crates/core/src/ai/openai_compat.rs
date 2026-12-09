//! OpenAI-compatible chat completions: Ollama, LM Studio, or any compatible server.
use super::{b64, post_json, u32_at, AiError, AiProvider, AiReply, ProviderConfig};
use async_trait::async_trait;
use serde_json::{json, Value};

pub(super) struct OpenAiCompat { pub cfg: ProviderConfig, pub key: Option<String>, pub client: reqwest::Client }

impl OpenAiCompat {
    async fn call(&self, system: &str, content: Value) -> Result<AiReply, AiError> {
        let url = format!("{}/chat/completions", self.cfg.endpoint.trim_end_matches('/'));
        // No response_format: LM Studio rejects json_object; the tolerant parser handles prose.
        let body = json!({ "model": self.cfg.model, "temperature": 0, "stream": false,
            "messages": [{ "role": "system", "content": system }, { "role": "user", "content": content }] });
        let mut rb = self.client.post(url);
        if let Some(k) = &self.key { rb = rb.bearer_auth(k); }
        let v = post_json(rb, &body).await?;
        let text = v.pointer("/choices/0/message/content").and_then(Value::as_str)
            .ok_or_else(|| AiError::BadResponse("no message content".into()))?.to_string();
        Ok(AiReply { text, input_tokens: u32_at(&v, "/usage/prompt_tokens"), output_tokens: u32_at(&v, "/usage/completion_tokens") })
    }
}

#[async_trait]
impl AiProvider for OpenAiCompat {
    fn config(&self) -> &ProviderConfig { &self.cfg }
    async fn vision(&self, system: &str, user: &str, png: &[u8]) -> Result<AiReply, AiError> {
        self.call(system, json!([
            { "type": "text", "text": user },
            { "type": "image_url", "image_url": { "url": format!("data:image/png;base64,{}", b64(png)) } }
        ])).await
    }
    async fn text(&self, system: &str, user: &str) -> Result<AiReply, AiError> { self.call(system, json!(user)).await }
}
