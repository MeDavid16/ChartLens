//! The whole analysis: prepare image → AI reads chart → parse → score → report → optional AI summary.
pub use crate::ai::chain::{ChainError, ChainPolicy, SpendLedger};
use crate::ai::chain::{run_text, run_vision};
use crate::ai::{prompts, AiProvider};
use crate::imaging::{prepare, ImageError};
use crate::model::{Obs, Provenance};
use crate::narrative::{allowed_numbers, guard};
use crate::parse::parse_extraction;
pub use crate::report::{assemble, Mode, Report};
use serde::{Deserialize, Serialize};

pub struct AnalyzeRequest { pub image: Vec<u8>, pub mode: Mode, pub manual_ticker: Option<String> }

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Stage { Preparing, Reading, Scoring, Writing, Done }

#[derive(Debug, thiserror::Error)]
pub enum PipelineError {
    #[error("{0}")]
    Image(#[from] ImageError),
    #[error("{0}")]
    Ai(#[from] ChainError),
}

#[derive(Deserialize)]
struct Narrative { summary: String, bull: String, base: String, bear: String }

/// Returns the report and the prepared PNG (what the AI saw; stored in history and shown in the UI).
pub async fn analyze(req: AnalyzeRequest, providers: &[Box<dyn AiProvider>], policy: &ChainPolicy, ledger: &dyn SpendLedger,
                     progress: impl Fn(Stage)) -> Result<(Report, Vec<u8>), PipelineError> {
    progress(Stage::Preparing);
    let img = prepare(&req.image)?;
    let ticker = req.manual_ticker.as_deref().map(str::trim).filter(|t| !t.is_empty());

    progress(Stage::Reading);
    let out = run_vision(providers, policy, ledger, prompts::EXTRACTION_SYSTEM, &prompts::extraction_user(ticker), &img.png,
                         |t| parse_extraction(t).map(|(e, _)| crate::parse::is_useful(&e)).unwrap_or(false)).await?;
    let (mut ex, mut notes) = parse_extraction(&out.reply.text).expect("validated by the chain");
    notes.extend(out.attempts.iter().map(|(l, e)| format!("{l} was skipped: {e}.")));
    if let Some(t) = ticker {
        ex.ticker = Some(Obs { value: t.to_uppercase(), provenance: Provenance::External, evidence: "entered by user".into() });
    }

    progress(Stage::Scoring);
    let mut report = assemble(ex, notes, &img.quality, req.mode, &out.provider_label);

    if req.mode != Mode::Quick && report.score.score.is_some() {
        progress(Stage::Writing);
        let compact = serde_json::json!({
            "classification": report.score.classification.label(), "score": report.score.score,
            "confidence": report.confidence.level, "primary_trend": report.primary_trend, "momentum": report.momentum,
            "volume": report.volume, "bullish": report.bullish.iter().map(|e| &e.text).collect::<Vec<_>>(),
            "bearish": report.bearish.iter().map(|e| &e.text).collect::<Vec<_>>(), "conflicts": report.conflicts,
            "breakout_above": report.breakout_above, "breakdown_below": report.breakdown_below,
            "invalidation": report.invalidation, "limitations": report.limitations,
        });
        let user = prompts::narrative_user(&compact.to_string());
        let valid = |t: &str| crate::parse::find_object::<Narrative>(t).is_some();
        match run_text(providers, policy, ledger, prompts::NARRATIVE_SYSTEM, &user, valid).await {
            Ok(o) => {
                let n: Narrative = crate::parse::find_object(&o.reply.text).expect("validated");
                let all = format!("{} {} {} {}", n.summary, n.bull, n.base, n.bear);
                match guard(&all, &allowed_numbers(&report)) {
                    Ok(_) => {
                        report.summary = n.summary;
                        report.scenarios = crate::report::Scenarios { bull: n.bull, base: n.base, bear: n.bear };
                        report.summary_by_ai = true;
                    }
                    Err(bad) => report.integrity_notes.push(format!("AI summary discarded: contained numbers not in the analysis ({}).", bad.join(", "))),
                }
            }
            Err(e) => report.integrity_notes.push(format!("AI summary unavailable; showing the standard summary. {e}")),
        }
    }
    progress(Stage::Done);
    Ok((report, img.png))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::{AiError, AiProvider, AiReply, ProviderConfig, ProviderKind};
    use crate::scoring::testdata::uptrend;
    use async_trait::async_trait;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};

    struct Mock { cfg: ProviderConfig, vision: String, text: String, text_calls: Arc<AtomicUsize> }
    #[async_trait]
    impl AiProvider for Mock {
        fn config(&self) -> &ProviderConfig { &self.cfg }
        async fn vision(&self, _: &str, _: &str, png: &[u8]) -> Result<AiReply, AiError> {
            assert!(png.starts_with(&[0x89, b'P', b'N', b'G']));
            Ok(AiReply { text: self.vision.clone(), input_tokens: 0, output_tokens: 0 })
        }
        async fn text(&self, _: &str, _: &str) -> Result<AiReply, AiError> {
            self.text_calls.fetch_add(1, Ordering::SeqCst);
            Ok(AiReply { text: self.text.clone(), input_tokens: 0, output_tokens: 0 })
        }
    }
    fn mock(label: &str, vision: &str, text: &str) -> (Box<dyn AiProvider>, Arc<AtomicUsize>) {
        let calls = Arc::new(AtomicUsize::new(0));
        let cfg = ProviderConfig { id: label.into(), kind: ProviderKind::Local, label: label.into(), endpoint: String::new(), model: "m".into(),
            enabled: true, paid: false, usd_per_mtok_in: 0.0, usd_per_mtok_out: 0.0 };
        (Box::new(Mock { cfg, vision: vision.into(), text: text.into(), text_calls: calls.clone() }), calls)
    }
    #[derive(Default)]
    struct Ledger(Mutex<f64>);
    impl SpendLedger for Ledger { fn spent_today(&self) -> f64 { *self.0.lock().unwrap() } fn record(&self, _: &str, u: f64) { *self.0.lock().unwrap() += u; } }

    fn chart_png(w: u32, h: u32) -> Vec<u8> {
        let img = image::RgbaImage::from_fn(w, h, |x, y| if (x / 10 + y / 7) % 2 == 0 { image::Rgba([20, 20, 30, 255]) } else { image::Rgba([40, 200, 90, 255]) });
        let mut out = std::io::Cursor::new(Vec::new());
        img.write_to(&mut out, image::ImageFormat::Png).unwrap();
        out.into_inner()
    }
    fn up_json() -> String { serde_json::to_string(&uptrend()).unwrap() }
    fn policy() -> ChainPolicy { ChainPolicy { local_only: false, daily_cap_usd: 0.0, extra_allowance_usd: 0.0 } }
    fn req(mode: Mode) -> AnalyzeRequest { AnalyzeRequest { image: chart_png(600, 400), mode, manual_ticker: Some("nvda".into()) } }

    #[tokio::test]
    async fn uptrend_fixture_bullish_end_to_end() {
        let (p, _) = mock("Ollama", &format!("Here you go:\n{}", up_json()), r#"{"summary":"Bullish structure.","bull":"a","base":"b","bear":"c"}"#);
        let stages = Mutex::new(Vec::new());
        let (r, png) = analyze(req(Mode::Professional), &[p], &policy(), &Ledger::default(), |s| stages.lock().unwrap().push(s)).await.unwrap();
        assert_eq!(r.score.classification, crate::scoring::Classification::Bullish);
        assert_eq!(r.provider, "Ollama");
        let t = r.ticker.unwrap();
        assert_eq!((t.value.as_str(), t.provenance), ("NVDA", Provenance::External));
        assert!(r.summary_by_ai && r.summary == "Bullish structure.");
        assert!(png.starts_with(&[0x89, b'P']));
        assert_eq!(*stages.lock().unwrap(), vec![Stage::Preparing, Stage::Reading, Stage::Scoring, Stage::Writing, Stage::Done]);
    }

    #[tokio::test]
    async fn garbage_reply_then_fallback() {
        let (a, _) = mock("Ollama", "I can't tell what this is.", "{}");
        let (b, _) = mock("Gemini", &up_json(), "{}");
        let (r, _) = analyze(req(Mode::Quick), &[a, b], &policy(), &Ledger::default(), |_| {}).await.unwrap();
        assert_eq!(r.provider, "Gemini");
        assert!(r.integrity_notes.iter().any(|n| n.contains("Ollama")));
    }

    #[tokio::test]
    async fn empty_json_reply_falls_through_to_next_provider() {
        let (a, _) = mock("Ollama", "{}", "{}");
        let (b, _) = mock("Gemini", &up_json(), "{}");
        let (r, _) = analyze(req(Mode::Quick), &[a, b], &policy(), &Ledger::default(), |_| {}).await.unwrap();
        assert_eq!(r.provider, "Gemini");
    }

    #[tokio::test]
    async fn hallucinated_narrative_discarded() {
        let (p, _) = mock("Ollama", &up_json(), r#"{"summary":"RSI is 99 and the target is 512.","bull":"a","base":"b","bear":"c"}"#);
        let (r, _) = analyze(req(Mode::Professional), &[p], &policy(), &Ledger::default(), |_| {}).await.unwrap();
        assert!(!r.summary_by_ai);
        assert!(r.summary.contains("Bullish"));
        assert!(r.integrity_notes.iter().any(|n| n.contains("AI summary discarded")));
    }

    #[tokio::test]
    async fn tiny_image_error() {
        let (p, _) = mock("Ollama", &up_json(), "{}");
        let r = AnalyzeRequest { image: chart_png(40, 40), mode: Mode::Quick, manual_ticker: None };
        assert!(matches!(analyze(r, &[p], &policy(), &Ledger::default(), |_| {}).await, Err(PipelineError::Image(_))));
    }

    #[tokio::test]
    async fn quick_mode_skips_narrative() {
        let (p, calls) = mock("Ollama", &up_json(), "{}");
        analyze(req(Mode::Quick), &[p], &policy(), &Ledger::default(), |_| {}).await.unwrap();
        assert_eq!(calls.load(Ordering::SeqCst), 0);
    }

    #[tokio::test]
    async fn all_providers_fail_is_ai_error() {
        let (p, _) = mock("Ollama", "nothing", "{}");
        assert!(matches!(analyze(req(Mode::Quick), &[p], &policy(), &Ledger::default(), |_| {}).await, Err(PipelineError::Ai(_))));
    }
}
