//! Builds the user-facing report from an extraction. All text here is templated
//! from computed values; the optional AI narrative is checked by `narrative::guard`.
use crate::axis::{self, AxisMap};
use crate::disclaimer::DISCLAIMER;
use crate::imaging::ImageQuality;
use crate::model::{Bias, Direction, Extraction, Obs, PatternObs, Provenance, Timeframe};
use crate::scoring::confidence::{confidence, Confidence};
use crate::scoring::{score, Category, Classification, Evidence, ScoreResult, Weights};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Mode { Quick, #[default] Professional, Deep }

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct LevelRow { pub kind: String, pub price: Option<f64>, pub y: f64, pub provenance: Provenance, pub touches: u32 }

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Scenarios { pub bull: String, pub base: String, pub bear: String }

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Report {
    pub id: String,
    pub created_at: String,
    pub mode: Mode,
    pub provider: String,
    pub ticker: Option<Obs<String>>,
    pub timeframe: Option<Obs<Timeframe>>,
    pub price_shown: Option<Obs<f64>>,
    pub last_price_estimate: Option<f64>,
    pub score: ScoreResult,
    pub confidence: Confidence,
    pub primary_trend: String,
    pub momentum: String,
    pub volume: String,
    pub patterns: Vec<PatternObs>,
    pub bullish: Vec<Evidence>,
    pub bearish: Vec<Evidence>,
    pub conflicts: Vec<String>,
    pub levels: Vec<LevelRow>,
    pub breakout_above: Option<f64>,
    pub breakdown_below: Option<f64>,
    pub invalidation: Vec<String>,
    pub limitations: Vec<String>,
    pub summary: String,
    pub scenarios: Scenarios,
    pub summary_by_ai: bool,
    pub integrity_notes: Vec<String>,
    pub disclaimer: String,
    pub extraction: Extraction,
}

fn p2(v: f64) -> String { format!("{v:.2}") }

fn horizon(tf: Option<&Timeframe>) -> &'static str {
    match tf {
        Some(t) if t.is_intraday() => "intraday / short-term",
        Some(Timeframe::D1) => "daily chart: short- to intermediate-term",
        Some(Timeframe::W1) | Some(Timeframe::MN1) => "weekly/monthly chart: long-term structure",
        Some(Timeframe::Other(_)) => "timeframe unclear",
        None => "timeframe unknown",
        Some(_) => "intraday / short-term",
    }
}

fn cat<'a>(s: &'a ScoreResult, c: Category) -> &'a crate::scoring::CategoryScore {
    s.categories.iter().find(|x| x.category == c).expect("every category is scored")
}

fn describe(s: &ScoreResult, c: Category, unknown: &str) -> String {
    let cs = cat(s, c);
    if !cs.supported() { return unknown.to_string(); }
    let tone = if cs.subscore >= 60.0 { "Bullish" } else if cs.subscore <= 40.0 { "Bearish" } else { "Neutral" };
    let lines: Vec<&str> = cs.evidence.iter().map(|e| e.text.as_str()).collect();
    if lines.is_empty() { tone.to_string() } else { format!("{tone}: {}", lines.join("; ")) }
}

pub fn assemble(mut ex: Extraction, notes: Vec<String>, q: &ImageQuality, mode: Mode, provider: &str) -> Report {
    let map: Option<AxisMap> = axis::fit(&ex.axis_labels, ex.log_scale);
    if let Some(m) = &map { axis::fill_prices(&mut ex, m); }
    let last_price_estimate = map.as_ref().and_then(|m| axis::last_price(&ex, m));
    let sr = score(&ex, None, &Weights::default());
    let conf = confidence(&ex, q, &sr);
    let tf = ex.timeframe.as_ref().map(|t| &t.value);
    let hz = horizon(tf);

    let trend_cs = cat(&sr, Category::Trend);
    let primary_trend = if trend_cs.supported() {
        let word = match ex.trend.map(|t| t.0) {
            Some(Direction::Up) => "Uptrend", Some(Direction::Down) => "Downtrend", Some(Direction::Sideways) => "Sideways",
            None if trend_cs.subscore >= 60.0 => "Uptrend", None if trend_cs.subscore <= 40.0 => "Downtrend", None => "Sideways",
        };
        format!("{word} ({hz})")
    } else { format!("Not determinable ({hz})") };

    let mut bullish = Vec::new();
    let mut bearish = Vec::new();
    for cs in sr.categories.iter().filter(|c| c.supported()) {
        for e in &cs.evidence {
            match e.bias { Bias::Bullish => bullish.push(e.clone()), Bias::Bearish => bearish.push(e.clone()), Bias::Neutral => {} }
        }
    }
    let supported: Vec<_> = sr.categories.iter().filter(|c| c.supported()).collect();
    let mut conflicts = Vec::new();
    for a in supported.iter().filter(|c| c.subscore >= 65.0) {
        for b in supported.iter().filter(|c| c.subscore <= 35.0) {
            conflicts.push(format!("{} points bullish while {} points bearish.", a.category.label(), b.category.label()));
        }
    }

    let mut levels: Vec<LevelRow> = ex.levels.iter().map(|l| LevelRow {
        kind: if l.support { "Support" } else { "Resistance" }.into(), price: l.price, y: l.y, provenance: l.provenance, touches: l.touches,
    }).collect();
    levels.sort_by(|a, b| a.y.total_cmp(&b.y));
    let (breakout_above, breakdown_below) = match ex.last_price_y {
        Some(py) => (
            ex.levels.iter().filter(|l| l.y < py && !l.support).max_by(|a, b| a.y.total_cmp(&b.y)).and_then(|l| l.price),
            ex.levels.iter().filter(|l| l.y > py && l.support).min_by(|a, b| a.y.total_cmp(&b.y)).and_then(|l| l.price),
        ),
        None => (None, None),
    };

    let class = sr.classification;
    let bullish_side = matches!(class, Classification::StronglyBullish | Classification::Bullish | Classification::ModeratelyBullish);
    let bearish_side = matches!(class, Classification::StronglyBearish | Classification::Bearish | Classification::ModeratelyBearish);
    let mut invalidation = Vec::new();
    if bullish_side {
        invalidation.push(match breakdown_below { Some(p) => format!("A decisive close below support at {}", p2(p)), None => "A decisive close below the nearest support".into() });
        invalidation.push("A lower low that breaks the higher-low sequence".into());
    } else if bearish_side {
        invalidation.push(match breakout_above { Some(p) => format!("A decisive close above resistance at {}", p2(p)), None => "A decisive close above the nearest resistance".into() });
        invalidation.push("A higher high that breaks the lower-high sequence".into());
    } else if sr.score.is_some() {
        invalidation.push("A breakout from the current range in either direction would replace the neutral read".into());
    }

    let mut limitations = vec!["Screenshot shows a historical period; it is not a live quote.".to_string()];
    if tf.map(|t| t.is_intraday()).unwrap_or(false) {
        limitations.push("Intraday chart: trend read is short-term only; indicators are those shown on the chart.".into());
    }
    if map.is_none() { limitations.push("The price axis could not be read, so levels are positions on the chart without prices.".into()); }
    limitations.push("Indicators were read from the screenshot, not calculated from market data.".into());
    for c in sr.categories.iter().filter(|c| !c.supported()) { limitations.push(format!("{}: not enough visible evidence.", c.category.label())); }
    limitations.extend(conf.reasons.iter().cloned());

    let (summary, scenarios) = templates(&sr, &conf, &primary_trend, breakout_above, breakdown_below, &bullish, &bearish);

    Report {
        id: uuid::Uuid::new_v4().to_string(),
        created_at: chrono::Local::now().to_rfc3339(),
        mode, provider: provider.to_string(),
        ticker: ex.ticker.clone(), timeframe: ex.timeframe.clone(), price_shown: ex.price_shown.clone(), last_price_estimate,
        primary_trend,
        momentum: describe(&sr, Category::Momentum, "Not determinable from this chart"),
        volume: describe(&sr, Category::Volume, "Volume not visible or not readable"),
        patterns: ex.chart_patterns.iter().chain(&ex.candle_patterns).filter(|p| p.clarity >= 0.6).cloned().collect(),
        bullish, bearish, conflicts, levels, breakout_above, breakdown_below, invalidation, limitations,
        summary, scenarios, summary_by_ai: false,
        integrity_notes: notes, disclaimer: DISCLAIMER.to_string(),
        score: sr, confidence: conf, extraction: ex,
    }
}

fn templates(sr: &ScoreResult, conf: &Confidence, trend: &str, up: Option<f64>, down: Option<f64>, bull: &[Evidence], bear: &[Evidence]) -> (String, Scenarios) {
    let Some(score) = sr.score else {
        let why = if conf.reasons.is_empty() { String::new() } else { format!(" {}.", conf.reasons.join("; ")) };
        return (
            format!("Insufficient data for a reliable technical read.{why} Try a larger, sharper capture that shows the price axis, the timeframe and more history."),
            Scenarios {
                bull: "Not assessed: insufficient data.".into(), base: "Not assessed: insufficient data.".into(), bear: "Not assessed: insufficient data.".into(),
            },
        );
    };
    let top = |v: &[Evidence]| v.first().map(|e| e.text.to_lowercase()).unwrap_or_else(|| "no clear signal".into());
    let summary = format!(
        "{} (score {score}, {} confidence). {trend}. Main bullish signal: {}. Main bearish signal: {}.",
        sr.classification.label(), match conf.level { crate::scoring::confidence::ConfidenceLevel::High => "high", crate::scoring::confidence::ConfidenceLevel::Medium => "medium", _ => "low" },
        top(bull), top(bear),
    );
    let lvl = |p: Option<f64>, word: &str| p.map(|p| format!("{word} {}", p2(p))).unwrap_or_else(|| format!("{word} the nearest level"));
    let scenarios = Scenarios {
        bull: format!("Price holds above {} and pushes through {}, with rising volume and momentum confirming.", lvl(down, "support at"), lvl(up, "resistance at")),
        base: "Price continues to respect the current support and resistance levels while the existing structure stays intact.".into(),
        bear: format!("Price loses {} and fails to reclaim it, with momentum turning lower.", lvl(down, "support at")),
    };
    (summary, scenarios)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::imaging::ImageQuality;
    use crate::model::*;
    use crate::scoring::testdata::*;

    fn q() -> ImageQuality { ImageQuality { sharpness: 0.9, contrast: 0.8, score: 0.86 } }

    #[test]
    fn insufficient_report_has_no_score_and_reasons() {
        let r = assemble(Extraction::default(), vec![], &q(), Mode::Quick, "Test");
        assert_eq!(r.score.score, None);
        assert!(r.summary.starts_with("Insufficient data for a reliable technical read."));
        assert!(!r.limitations.is_empty());
    }

    #[test]
    fn intraday_trend_text_short_term() {
        let mut e = uptrend();
        e.timeframe = Some(Obs { value: Timeframe::M15, provenance: Provenance::Visible, evidence: "15m".into() });
        let r = assemble(e, vec![], &q(), Mode::Quick, "Test");
        assert!(r.primary_trend.contains("intraday"), "{}", r.primary_trend);
        assert!(!r.primary_trend.to_lowercase().contains("long-term"));
        assert!(r.limitations.iter().any(|l| l.starts_with("Intraday chart")));
    }

    #[test]
    fn disclaimer_present_verbatim() {
        let r = assemble(uptrend(), vec![], &q(), Mode::Quick, "Test");
        assert_eq!(r.disclaimer, crate::disclaimer::DISCLAIMER);
        assert!(r.disclaimer.contains("not probabilities of investment success"));
        assert!(r.limitations.iter().any(|l| l.contains("not a live quote")));
    }

    #[test]
    fn breakout_from_nearest_resistance() {
        let r = assemble(uptrend(), vec![], &q(), Mode::Quick, "Test");
        // Axis: y 0.1 → 200, 0.9 → 100. Resistance at y 0.25 → 181.25; support y 0.6 → 137.5.
        assert!((r.breakout_above.unwrap() - 181.25).abs() < 1e-6);
        assert!((r.breakdown_below.unwrap() - 137.5).abs() < 1e-6);
        assert!(r.invalidation.iter().any(|t| t.contains("137.50")));
        assert!(r.levels.iter().all(|l| l.provenance == Provenance::Estimated));
    }

    #[test]
    fn bullish_report_has_evidence_and_classification_text() {
        let r = assemble(uptrend(), vec!["note".into()], &q(), Mode::Professional, "Ollama");
        assert!(!r.bullish.is_empty());
        assert!(r.summary.contains("Bullish"));
        assert_eq!(r.integrity_notes, vec!["note".to_string()]);
        assert_eq!(r.provider, "Ollama");
    }

    #[test]
    fn no_axis_means_no_prices() {
        let mut e = uptrend();
        e.axis_labels.clear();
        let r = assemble(e, vec![], &q(), Mode::Quick, "Test");
        assert_eq!(r.breakout_above, None);
        assert!(r.levels.iter().all(|l| l.price.is_none()));
        assert!(r.limitations.iter().any(|l| l.contains("price axis")));
    }
}
