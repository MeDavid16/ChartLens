//! Analytical confidence: how much to trust the score, separate from the score itself.
use super::{rules::MIN_CLARITY, ScoreResult};
use crate::imaging::ImageQuality;
use crate::model::Extraction;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ConfidenceLevel { Low, Medium, High }

impl ConfidenceLevel {
    pub fn from_value(v: u8) -> Self { if v >= 70 { Self::High } else if v >= 40 { Self::Medium } else { Self::Low } }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Confidence { pub value: u8, pub level: ConfidenceLevel, pub reasons: Vec<String> }

pub fn confidence(ex: &Extraction, q: &ImageQuality, s: &ScoreResult) -> Confidence {
    let mut reasons = Vec::new();
    let mut flag = |cond: bool, why: &str| if cond { reasons.push(why.to_string()) };

    let quality = q.score.clamp(0.0, 1.0);
    let tf = if ex.timeframe.is_some() { 1.0 } else { 0.0 };
    let axis = if ex.axis_labels.len() >= 2 { 1.0 } else { 0.0 };
    let history = ex.candles_visible.map(|n| (n as f64 / 60.0).min(1.0)).unwrap_or(0.0);
    let coverage = s.supported_weight.clamp(0.0, 1.0);
    let subs: Vec<f64> = s.categories.iter().filter(|c| c.supported()).map(|c| c.subscore).collect();
    let agreement = if subs.len() >= 2 {
        let m = subs.iter().sum::<f64>() / subs.len() as f64;
        let sd = (subs.iter().map(|v| (v - m).powi(2)).sum::<f64>() / subs.len() as f64).sqrt();
        1.0 - (sd / 30.0).min(1.0)
    } else { 0.5 };
    let clarity = ex.chart_patterns.iter().chain(&ex.candle_patterns).map(|p| p.clarity).filter(|c| *c >= MIN_CLARITY).fold(f64::NAN, f64::max);
    let clarity = if clarity.is_nan() { 0.5 } else { clarity };
    let conflict = subs.iter().any(|v| *v >= 65.0) && subs.iter().any(|v| *v <= 35.0);

    flag(quality < 0.5, "Screenshot is blurry or low quality");
    flag(tf == 0.0, "Timeframe not identified");
    flag(axis == 0.0, "Price axis not readable");
    flag(history < 0.5, "Short price history visible");
    flag(coverage < 0.5, "Many analysis categories lack evidence");
    flag(agreement < 0.5, "Indicators disagree with each other");
    flag(conflict, "Bullish and bearish evidence conflict");

    let raw = 100.0 * (0.20 * quality + 0.10 * tf + 0.15 * axis + 0.15 * history + 0.20 * coverage + 0.10 * agreement + 0.10 * clarity)
        - if conflict { 10.0 } else { 0.0 };
    let value = raw.round().clamp(0.0, 100.0) as u8;
    Confidence { value, level: ConfidenceLevel::from_value(value), reasons }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::imaging::ImageQuality;
    use crate::model::*;
    use crate::scoring::{score, testdata::*, Weights};

    fn good() -> ImageQuality { ImageQuality { sharpness: 0.9, contrast: 0.8, score: 0.86 } }
    fn blurry() -> ImageQuality { ImageQuality { sharpness: 0.05, contrast: 0.3, score: 0.15 } }

    #[test]
    fn clear_uptrend_is_high() {
        let e = uptrend();
        let c = confidence(&e, &good(), &score(&e, None, &Weights::default()));
        assert_eq!(c.level, ConfidenceLevel::High, "{c:?}");
    }

    #[test]
    fn blurry_lowers_confidence() {
        let e = uptrend();
        let s = score(&e, None, &Weights::default());
        let a = confidence(&e, &good(), &s);
        let b = confidence(&e, &blurry(), &s);
        assert!(b.value < a.value);
        assert!(b.reasons.iter().any(|r| r.contains("blurry") || r.contains("quality")));
    }

    #[test]
    fn missing_timeframe_reason_present() {
        let mut e = uptrend();
        e.timeframe = None;
        let c = confidence(&e, &good(), &score(&e, None, &Weights::default()));
        assert!(c.reasons.iter().any(|r| r == "Timeframe not identified"), "{:?}", c.reasons);
    }

    #[test]
    fn conflict_penalty_applied() {
        let mut e = uptrend();
        let s1 = score(&e, None, &Weights::default());
        let base = confidence(&e, &good(), &s1);
        e.ma = Some(MaObs { stacked: Bias::Bearish, price_above: vec![], price_below: vec![20, 50] });
        let s2 = score(&e, None, &Weights::default());
        let c = confidence(&e, &good(), &s2);
        assert!(c.reasons.iter().any(|r| r.contains("conflict")), "{:?}", c.reasons);
        assert!(c.value + 10 <= base.value, "{} vs {}", c.value, base.value);
    }

    #[test]
    fn levels_thresholds() {
        assert_eq!(ConfidenceLevel::from_value(70), ConfidenceLevel::High);
        assert_eq!(ConfidenceLevel::from_value(69), ConfidenceLevel::Medium);
        assert_eq!(ConfidenceLevel::from_value(40), ConfidenceLevel::Medium);
        assert_eq!(ConfidenceLevel::from_value(39), ConfidenceLevel::Low);
    }
}
