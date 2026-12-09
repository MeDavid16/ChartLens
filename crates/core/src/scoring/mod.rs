//! Deterministic technical score. No AI output is ever read as a score.
use crate::model::{Bias, Extraction, Provenance};
use serde::{Deserialize, Serialize};

pub mod confidence;
mod rules;
#[cfg(test)]
pub(crate) mod testdata;

/// A category counts toward the score only at or above this support.
pub const SUPPORTED: f64 = 0.4;
/// Below this share of total weight the result is Insufficient Data.
pub const MIN_COVERAGE: f64 = 0.40;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Category { Trend, Momentum, Volume, SupportResistance, MaAlignment, ChartPatterns, Candles }

impl Category {
    pub fn label(&self) -> &'static str {
        match self {
            Category::Trend => "Trend and market structure", Category::Momentum => "Momentum",
            Category::Volume => "Volume confirmation", Category::SupportResistance => "Support and resistance",
            Category::MaAlignment => "Moving average alignment", Category::ChartPatterns => "Chart patterns",
            Category::Candles => "Candlestick patterns",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Weights(pub [(Category, f64); 7]);

impl Default for Weights {
    fn default() -> Self {
        use Category::*;
        Weights([(Trend, 25.0), (Momentum, 20.0), (Volume, 15.0), (SupportResistance, 15.0), (MaAlignment, 10.0), (ChartPatterns, 10.0), (Candles, 5.0)])
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Evidence { pub text: String, pub bias: Bias, pub provenance: Provenance }

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct CategoryScore { pub category: Category, pub subscore: f64, pub support: f64, pub evidence: Vec<Evidence> }

impl CategoryScore {
    pub fn supported(&self) -> bool { self.support >= SUPPORTED }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Classification { StronglyBullish, Bullish, ModeratelyBullish, Neutral, ModeratelyBearish, Bearish, StronglyBearish, InsufficientData }

impl Classification {
    pub fn from_score(s: u8) -> Self {
        match s {
            85..=u8::MAX => Self::StronglyBullish, 70..=84 => Self::Bullish, 55..=69 => Self::ModeratelyBullish,
            45..=54 => Self::Neutral, 30..=44 => Self::ModeratelyBearish, 15..=29 => Self::Bearish, _ => Self::StronglyBearish,
        }
    }
    pub fn label(&self) -> &'static str {
        match self {
            Self::StronglyBullish => "Strongly bullish", Self::Bullish => "Bullish", Self::ModeratelyBullish => "Moderately bullish",
            Self::Neutral => "Neutral or mixed", Self::ModeratelyBearish => "Moderately bearish", Self::Bearish => "Bearish",
            Self::StronglyBearish => "Strongly bearish", Self::InsufficientData => "Insufficient data",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ScoreResult {
    pub score: Option<u8>,
    pub classification: Classification,
    pub categories: Vec<CategoryScore>,
    /// Share (0–1) of total weight whose category was supported.
    pub supported_weight: f64,
}

/// `price`: verified latest price, reserved for phase 2 (verified data); unused in stage 1.
pub fn score(ex: &Extraction, _price: Option<f64>, w: &Weights) -> ScoreResult {
    let categories: Vec<CategoryScore> = w.0.iter().map(|(c, _)| rules::evaluate(*c, ex)).collect();
    let total: f64 = w.0.iter().map(|(_, wt)| wt).sum();
    let (mut sw, mut acc) = (0.0, 0.0);
    for (cs, (_, wt)) in categories.iter().zip(w.0.iter()) {
        if cs.supported() { sw += wt; acc += wt * cs.subscore; }
    }
    let supported_weight = if total > 0.0 { sw / total } else { 0.0 };
    let trend_ok = categories.iter().any(|c| c.category == Category::Trend && c.supported());
    let score = if trend_ok && supported_weight >= MIN_COVERAGE && sw > 0.0 { Some((acc / sw).round().clamp(0.0, 100.0) as u8) } else { None };
    let classification = score.map(Classification::from_score).unwrap_or(Classification::InsufficientData);
    ScoreResult { score, classification, categories, supported_weight }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::*;
    use testdata::*;

    #[test]
    fn classic_uptrend_scores_bullish() {
        let r = score(&uptrend(), None, &Weights::default());
        let s = r.score.unwrap();
        assert!((70..=84).contains(&s), "score {s}");
        assert_eq!(r.classification, Classification::Bullish);
    }

    #[test]
    fn downtrend_bearish() {
        let r = score(&downtrend(), None, &Weights::default());
        let s = r.score.unwrap();
        assert!((15..=29).contains(&s), "score {s}");
        assert_eq!(r.classification, Classification::Bearish);
    }

    #[test]
    fn no_trend_is_insufficient() {
        let mut e = uptrend();
        e.swings.clear();
        e.trend = None;
        let r = score(&e, None, &Weights::default());
        assert_eq!(r.score, None);
        assert_eq!(r.classification, Classification::InsufficientData);
    }

    #[test]
    fn low_coverage_is_insufficient() {
        let e = Extraction { trend: Some((Direction::Up, 0.6)), ..Default::default() };
        let r = score(&e, None, &Weights::default());
        assert_eq!(r.classification, Classification::InsufficientData);
        assert!((r.supported_weight - 0.25).abs() < 1e-9);
    }

    #[test]
    fn missing_categories_renormalise_not_neutral() {
        let e = Extraction {
            trend: Some((Direction::Up, 0.6)),
            indicators: vec![IndicatorReading { name: "RSI".into(), params: None, value: Some(70.0), state: None, provenance: Provenance::Visible }],
            ..Default::default()
        };
        let r = score(&e, None, &Weights::default());
        assert_eq!(r.score, Some(80));
        assert!((r.supported_weight - 0.45).abs() < 1e-9);
    }

    #[test]
    fn weak_patterns_ignored() {
        let base = score(&uptrend(), None, &Weights::default());
        let mut e = uptrend();
        e.candle_patterns.push(PatternObs { name: "Shooting star".into(), bias: Bias::Bearish, clarity: 0.5, bbox: None });
        let r = score(&e, None, &Weights::default());
        assert_eq!(r.score, base.score);
        assert!(!r.categories.iter().any(|c| c.category == Category::Candles && c.support >= SUPPORTED));
    }

    #[test]
    fn evidence_lists_both_sides() {
        let r = score(&downtrend(), None, &Weights::default());
        let ev: Vec<&Evidence> = r.categories.iter().flat_map(|c| &c.evidence).collect();
        assert!(ev.iter().any(|e| e.bias == Bias::Bearish));
        assert!(ev.iter().any(|e| e.text.contains("lower high") || e.text.contains("lower low")));
    }

    #[test]
    fn bands_exact() {
        use Classification::*;
        for (s, c) in [(0, StronglyBearish), (14, StronglyBearish), (15, Bearish), (29, Bearish), (30, ModeratelyBearish),
                       (44, ModeratelyBearish), (45, Neutral), (54, Neutral), (55, ModeratelyBullish), (69, ModeratelyBullish),
                       (70, Bullish), (84, Bullish), (85, StronglyBullish), (100, StronglyBullish)] {
            assert_eq!(Classification::from_score(s), c, "score {s}");
        }
        assert_eq!(Classification::Neutral.label(), "Neutral or mixed");
    }
}
