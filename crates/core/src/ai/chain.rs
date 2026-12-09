//! Local-first provider chain: try each enabled provider in order, skip cloud
//! providers in local-only mode, and never exceed the daily spend cap.
use super::{AiError, AiProvider, AiReply};

/// Tokens assumed for one analysis when estimating a paid call.
pub const EST_INPUT_TOKENS: f64 = 1500.0;
pub const EST_OUTPUT_TOKENS: f64 = 2000.0;

pub trait SpendLedger: Send + Sync {
    fn spent_today(&self) -> f64;
    fn record(&self, provider: &str, usd: f64);
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChainPolicy {
    pub local_only: bool,
    pub daily_cap_usd: f64,
    /// One-off amount the user approved for this request, on top of whatever room is left under the cap.
    pub extra_allowance_usd: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChainOutcome { pub reply: AiReply, pub provider_label: String, pub attempts: Vec<(String, String)>, pub cost_usd: f64 }

#[derive(Clone, Debug, PartialEq, thiserror::Error)]
pub enum ChainError {
    #[error("No AI provider could analyse the chart. {}", describe(.0))]
    AllFailed(Vec<(String, String)>),
    #[error("Local and free AI were unavailable. {label} would cost about ${est_usd:.2}.")]
    NeedsPaidConsent { label: String, est_usd: f64, attempts: Vec<(String, String)> },
}

fn describe(a: &[(String, String)]) -> String {
    if a.is_empty() { return "No provider is enabled.".into(); }
    a.iter().map(|(l, e)| format!("{l}: {e}")).collect::<Vec<_>>().join("; ")
}

enum Call<'a> { Vision(&'a [u8]), Text }

pub async fn run_vision(providers: &[Box<dyn AiProvider>], policy: &ChainPolicy, ledger: &dyn SpendLedger,
                        system: &str, user: &str, png: &[u8], validate: impl Fn(&str) -> bool) -> Result<ChainOutcome, ChainError> {
    run(providers, policy, ledger, system, user, Call::Vision(png), validate).await
}

pub async fn run_text(providers: &[Box<dyn AiProvider>], policy: &ChainPolicy, ledger: &dyn SpendLedger,
                      system: &str, user: &str, validate: impl Fn(&str) -> bool) -> Result<ChainOutcome, ChainError> {
    run(providers, policy, ledger, system, user, Call::Text, validate).await
}

async fn run(providers: &[Box<dyn AiProvider>], policy: &ChainPolicy, ledger: &dyn SpendLedger,
             system: &str, user: &str, call: Call<'_>, validate: impl Fn(&str) -> bool) -> Result<ChainOutcome, ChainError> {
    let mut attempts = Vec::new();
    let mut consent: Option<(String, f64)> = None;
    for p in providers {
        let c = p.config();
        if !c.enabled || (policy.local_only && c.is_cloud()) { continue; }
        if c.paid {
            let est = (EST_INPUT_TOKENS * c.usd_per_mtok_in + EST_OUTPUT_TOKENS * c.usd_per_mtok_out) / 1e6;
            // Room left under the daily cap, plus any one-off amount approved for this request.
            let room = (policy.daily_cap_usd - ledger.spent_today()).max(0.0) + policy.extra_allowance_usd;
            if est > room + 1e-12 {
                consent.get_or_insert((c.label.clone(), est));
                continue;
            }
        }
        let res: Result<AiReply, AiError> = match call {
            Call::Vision(png) => p.vision(system, user, png).await,
            Call::Text => p.text(system, user).await,
        };
        match res {
            Ok(reply) if validate(&reply.text) => {
                let cost = if c.paid { (reply.input_tokens as f64 * c.usd_per_mtok_in + reply.output_tokens as f64 * c.usd_per_mtok_out) / 1e6 } else { 0.0 };
                if cost > 0.0 { ledger.record(&c.label, cost); }
                return Ok(ChainOutcome { reply, provider_label: c.label.clone(), attempts, cost_usd: cost });
            }
            Ok(_) => attempts.push((c.label.clone(), "gave an unreadable answer".into())),
            Err(e) => attempts.push((c.label.clone(), e.to_string())),
        }
    }
    match consent {
        Some((label, est_usd)) => Err(ChainError::NeedsPaidConsent { label, est_usd, attempts }),
        None => Err(ChainError::AllFailed(attempts)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::{AiError, AiProvider, AiReply, ProviderConfig, ProviderKind};
    use async_trait::async_trait;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};

    struct Mock { cfg: ProviderConfig, reply: Result<String, AiError>, calls: Arc<AtomicUsize> }
    #[async_trait]
    impl AiProvider for Mock {
        fn config(&self) -> &ProviderConfig { &self.cfg }
        async fn vision(&self, _: &str, _: &str, _: &[u8]) -> Result<AiReply, AiError> { self.text("", "").await }
        async fn text(&self, _: &str, _: &str) -> Result<AiReply, AiError> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            self.reply.clone().map(|text| AiReply { text, input_tokens: 1_000_000, output_tokens: 0 })
        }
    }
    fn mock(kind: ProviderKind, label: &str, paid: bool, reply: Result<&str, AiError>) -> (Box<dyn AiProvider>, Arc<AtomicUsize>) {
        let calls = Arc::new(AtomicUsize::new(0));
        let cfg = ProviderConfig { id: label.into(), kind, label: label.into(), endpoint: String::new(), model: "m".into(),
            enabled: true, paid, usd_per_mtok_in: if paid { 3.0 } else { 0.0 }, usd_per_mtok_out: if paid { 15.0 } else { 0.0 } };
        (Box::new(Mock { cfg, reply: reply.map(String::from), calls: calls.clone() }), calls)
    }
    #[derive(Default)]
    struct Ledger(Mutex<f64>);
    impl SpendLedger for Ledger {
        fn spent_today(&self) -> f64 { *self.0.lock().unwrap() }
        fn record(&self, _: &str, usd: f64) { *self.0.lock().unwrap() += usd; }
    }
    fn policy(local_only: bool, cap: f64) -> ChainPolicy { ChainPolicy { local_only, daily_cap_usd: cap, extra_allowance_usd: 0.0 } }
    const OK: fn(&str) -> bool = |t| t.starts_with('{');

    #[tokio::test]
    async fn falls_through_unreachable_local_to_gemini() {
        let (a, _) = mock(ProviderKind::Local, "Ollama", false, Err(AiError::Unreachable("refused".into())));
        let (b, _) = mock(ProviderKind::Gemini, "Gemini", false, Ok("{}"));
        let out = run_vision(&[a, b], &policy(false, 0.0), &Ledger::default(), "s", "u", &[], OK).await.unwrap();
        assert_eq!(out.provider_label, "Gemini");
        assert_eq!(out.attempts.len(), 1);
        assert!(out.attempts[0].1.contains("not reachable"));
    }

    #[tokio::test]
    async fn invalid_json_moves_to_next() {
        let (a, _) = mock(ProviderKind::Local, "Ollama", false, Ok("I see a chart"));
        let (b, _) = mock(ProviderKind::Gemini, "Gemini", false, Ok("{}"));
        let out = run_vision(&[a, b], &policy(false, 0.0), &Ledger::default(), "s", "u", &[], OK).await.unwrap();
        assert_eq!(out.provider_label, "Gemini");
        assert!(out.attempts[0].1.contains("unreadable"));
    }

    #[tokio::test]
    async fn local_only_never_calls_cloud() {
        let (a, _) = mock(ProviderKind::Local, "Ollama", false, Err(AiError::Timeout));
        let (b, gcalls) = mock(ProviderKind::Gemini, "Gemini", false, Ok("{}"));
        let err = run_vision(&[a, b], &policy(true, 5.0), &Ledger::default(), "s", "u", &[], OK).await.unwrap_err();
        assert!(matches!(err, ChainError::AllFailed(_)));
        assert_eq!(gcalls.load(Ordering::SeqCst), 0);
    }

    #[tokio::test]
    async fn zero_cap_returns_needs_consent_not_call() {
        let (a, _) = mock(ProviderKind::Local, "Ollama", false, Err(AiError::Timeout));
        let (c, ccalls) = mock(ProviderKind::Anthropic, "Claude", true, Ok("{}"));
        let err = run_vision(&[a, c], &policy(false, 0.0), &Ledger::default(), "s", "u", &[], OK).await.unwrap_err();
        match err { ChainError::NeedsPaidConsent { label, est_usd, .. } => { assert_eq!(label, "Claude"); assert!((est_usd - 0.0345).abs() < 1e-9); } e => panic!("{e:?}") }
        assert_eq!(ccalls.load(Ordering::SeqCst), 0);
    }

    #[tokio::test]
    async fn consent_allowance_permits_one_paid_call_and_records_spend() {
        let (c, ccalls) = mock(ProviderKind::Anthropic, "Claude", true, Ok("{}"));
        let ledger = Ledger::default();
        let mut p = policy(false, 0.0);
        p.extra_allowance_usd = 0.05;
        // Mock reports 1M input tokens at $3/M → $3.00 actual cost recorded.
        let out = run_vision(&[c], &p, &ledger, "s", "u", &[], OK).await.unwrap();
        assert_eq!(out.provider_label, "Claude");
        assert_eq!(ccalls.load(Ordering::SeqCst), 1);
        assert!((ledger.spent_today() - 3.0).abs() < 1e-9);
        assert!((out.cost_usd - 3.0).abs() < 1e-9);
    }

    #[tokio::test]
    async fn consent_still_works_after_earlier_paid_spend_today() {
        let (c, ccalls) = mock(ProviderKind::Anthropic, "Claude", true, Ok("{}"));
        let ledger = Ledger::default();
        ledger.record("Claude", 0.03); // an earlier approved call today
        let mut p = policy(false, 0.0);
        p.extra_allowance_usd = 0.0345 * 1.5;
        run_vision(&[c], &p, &ledger, "s", "u", &[], OK).await.unwrap();
        assert_eq!(ccalls.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn disabled_providers_skipped() {
        let (mut a, acalls) = mock(ProviderKind::Local, "Ollama", false, Ok("{}"));
        let (b, _) = mock(ProviderKind::Gemini, "Gemini", false, Ok("{}"));
        // Rebuild `a` disabled.
        let mut cfg = a.config().clone();
        cfg.enabled = false;
        a = Box::new(Mock { cfg, reply: Ok("{}".into()), calls: acalls.clone() });
        let out = run_text(&[a, b], &policy(false, 0.0), &Ledger::default(), "s", "u", OK).await.unwrap();
        assert_eq!(out.provider_label, "Gemini");
        assert_eq!(acalls.load(Ordering::SeqCst), 0);
    }
}
