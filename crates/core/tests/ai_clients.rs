use chartlens_core::ai::{build, AiError, ProviderConfig, ProviderKind};
use std::time::Instant;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

const PNG: &[u8] = &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 0];

fn cfg(kind: ProviderKind, endpoint: String) -> ProviderConfig {
    ProviderConfig { id: "t".into(), kind, label: "Test".into(), endpoint, model: "m-1".into(), enabled: true, paid: false, usd_per_mtok_in: 0.0, usd_per_mtok_out: 0.0 }
}
fn body(r: &Request) -> String { String::from_utf8_lossy(&r.body).to_string() }

#[tokio::test]
async fn openai_compat_vision_shape_and_parse() {
    let s = MockServer::start().await;
    Mock::given(method("POST")).and(path("/v1/chat/completions"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "choices": [{"message": {"content": "{\"ok\":1}"}}], "usage": {"prompt_tokens": 11, "completion_tokens": 7}})))
        .mount(&s).await;
    let p = build(&cfg(ProviderKind::Local, format!("{}/v1", s.uri())), None);
    let r = p.vision("sys", "user", PNG).await.unwrap();
    assert_eq!(r.text, "{\"ok\":1}");
    assert_eq!((r.input_tokens, r.output_tokens), (11, 7));
    let req = &s.received_requests().await.unwrap()[0];
    let b = body(req);
    assert!(b.contains("\"model\":\"m-1\"") && b.contains("data:image/png;base64,iVBOR"), "{b}");
}

#[tokio::test]
async fn gemini_vision_shape_and_parse() {
    let s = MockServer::start().await;
    Mock::given(method("POST")).and(path("/v1beta/models/m-1:generateContent")).and(header("x-goog-api-key", "g-key"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "candidates": [{"content": {"parts": [{"text": "{\"a\":"}, {"text": "2}"}]}}],
            "usageMetadata": {"promptTokenCount": 20, "candidatesTokenCount": 5}})))
        .mount(&s).await;
    let p = build(&cfg(ProviderKind::Gemini, format!("{}/v1beta", s.uri())), Some("g-key".into()));
    let r = p.vision("sys", "user", PNG).await.unwrap();
    assert_eq!(r.text, "{\"a\":2}");
    assert_eq!((r.input_tokens, r.output_tokens), (20, 5));
    let b = body(&s.received_requests().await.unwrap()[0]);
    assert!(b.contains("inline_data") && b.contains("iVBOR") && b.contains("application/json"), "{b}");
}

#[tokio::test]
async fn anthropic_vision_shape_and_parse() {
    let s = MockServer::start().await;
    Mock::given(method("POST")).and(path("/v1/messages")).and(header("x-api-key", "a-key")).and(header("anthropic-version", "2023-06-01"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "content": [{"type": "text", "text": "{}"}], "usage": {"input_tokens": 30, "output_tokens": 9}})))
        .mount(&s).await;
    let p = build(&cfg(ProviderKind::Anthropic, format!("{}/v1", s.uri())), Some("a-key".into()));
    let r = p.vision("sys", "user", PNG).await.unwrap();
    assert_eq!((r.text.as_str(), r.input_tokens, r.output_tokens), ("{}", 30, 9));
    let b = body(&s.received_requests().await.unwrap()[0]);
    assert!(b.contains("\"type\":\"image\"") && b.contains("iVBOR"), "{b}");
}

#[tokio::test]
async fn status_codes_map_to_errors() {
    let s = MockServer::start().await;
    Mock::given(path("/a/chat/completions")).respond_with(ResponseTemplate::new(401)).mount(&s).await;
    Mock::given(path("/b/chat/completions")).respond_with(ResponseTemplate::new(429)).mount(&s).await;
    Mock::given(path("/c/chat/completions")).respond_with(ResponseTemplate::new(200).set_body_string("not json")).mount(&s).await;
    let call = |p: &str| { let p = build(&cfg(ProviderKind::Local, format!("{}/{p}", s.uri())), None); async move { p.text("s", "u").await } };
    assert!(matches!(call("a").await, Err(AiError::Auth)));
    assert!(matches!(call("b").await, Err(AiError::RateLimited)));
    assert!(matches!(call("c").await, Err(AiError::BadResponse(_))));
}

#[tokio::test]
async fn unreachable_fails_fast() {
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let p = build(&cfg(ProviderKind::Local, format!("http://127.0.0.1:{port}/v1")), None);
    let t = Instant::now();
    assert!(matches!(p.vision("s", "u", PNG).await, Err(AiError::Unreachable(_))));
    assert!(t.elapsed().as_secs_f64() < 4.0);
}
