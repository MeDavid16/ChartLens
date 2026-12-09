//! Types the vision model fills in. Observations only — no scores.
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Where a value came from. Shown next to every number in the UI.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Provenance { Visible, Estimated, Calculated, External, Unknown }

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Obs<T> { pub value: T, pub provenance: Provenance, #[serde(default)] pub evidence: String }

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Timeframe { M1, M5, M15, M30, H1, H4, D1, W1, MN1, Other(String) }

impl Timeframe {
    pub fn is_intraday(&self) -> bool {
        matches!(self, Timeframe::M1 | Timeframe::M5 | Timeframe::M15 | Timeframe::M30 | Timeframe::H1 | Timeframe::H4)
    }
    pub fn as_str(&self) -> &str {
        match self {
            Timeframe::M1 => "1m", Timeframe::M5 => "5m", Timeframe::M15 => "15m", Timeframe::M30 => "30m",
            Timeframe::H1 => "1h", Timeframe::H4 => "4h", Timeframe::D1 => "1D", Timeframe::W1 => "1W",
            Timeframe::MN1 => "1M", Timeframe::Other(s) => s,
        }
    }
    /// "1M" is monthly and "1m" is one minute, so the M/m distinction is kept;
    /// everything else is case-insensitive.
    pub fn parse(raw: &str) -> Self {
        let t = raw.trim();
        if t == "1M" { return Timeframe::MN1; }
        match t.to_lowercase().replace(' ', "").as_str() {
            "1m" | "1min" => Timeframe::M1, "5m" | "5min" => Timeframe::M5,
            "15m" | "15min" => Timeframe::M15, "30m" | "30min" => Timeframe::M30,
            "1h" | "60m" | "1hour" => Timeframe::H1, "4h" | "240m" => Timeframe::H4,
            "1d" | "d" | "daily" | "1day" => Timeframe::D1, "1w" | "w" | "weekly" | "1week" => Timeframe::W1,
            "1mo" | "mn" | "monthly" | "1month" => Timeframe::MN1,
            _ => Timeframe::Other(t.to_string()),
        }
    }
}
impl Serialize for Timeframe {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> { s.serialize_str(self.as_str()) }
}
impl<'de> Deserialize<'de> for Timeframe {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> { Ok(Timeframe::parse(&String::deserialize(d)?)) }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Bias { Bullish, Bearish, Neutral }

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Direction { Up, Down, Sideways }

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct AxisLabel { pub value: f64, pub y: f64 }

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct IndicatorReading {
    pub name: String,
    #[serde(default)] pub params: Option<String>,
    #[serde(default)] pub value: Option<f64>,
    #[serde(default)] pub state: Option<String>,
    #[serde(default = "unknown")] pub provenance: Provenance,
}
fn unknown() -> Provenance { Provenance::Unknown }
fn estimated() -> Provenance { Provenance::Estimated }

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Swing { pub high: bool, pub x: f64, pub y: f64, #[serde(default)] pub price: Option<f64> }

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct LevelObs {
    pub support: bool, pub y: f64,
    #[serde(default)] pub price: Option<f64>,
    #[serde(default)] pub touches: u32,
    #[serde(default = "estimated")] pub provenance: Provenance,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct LineObs { pub x1: f64, pub y1: f64, pub x2: f64, pub y2: f64, #[serde(default)] pub label: String }

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct BoxN { pub x: f64, pub y: f64, pub w: f64, pub h: f64 }

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct PatternObs { pub name: String, pub bias: Bias, pub clarity: f64, #[serde(default)] pub bbox: Option<BoxN> }

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct VolumeObs {
    pub visible: bool,
    #[serde(default)] pub trend: Option<Direction>,
    #[serde(default)] pub confirms_price: Option<bool>,
    #[serde(default)] pub recent_spike: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct MomentumObs { #[serde(default)] pub accelerating: Option<bool>, #[serde(default)] pub divergence: Option<Bias> }

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct MaObs { pub stacked: Bias, #[serde(default)] pub price_above: Vec<u32>, #[serde(default)] pub price_below: Vec<u32> }

/// Everything the vision model may report. Coordinates are fractions (0–1) of the image.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Extraction {
    pub ticker: Option<Obs<String>>,
    pub price_shown: Option<Obs<f64>>,
    pub timeframe: Option<Obs<Timeframe>>,
    pub date_range: Option<Obs<String>>,
    pub chart_type: Option<String>,
    pub log_scale: Option<bool>,
    pub axis_labels: Vec<AxisLabel>,
    pub indicators: Vec<IndicatorReading>,
    pub candles_visible: Option<u32>,
    pub last_price_y: Option<f64>,
    pub swings: Vec<Swing>,
    pub trend: Option<(Direction, f64)>,
    pub consolidation: Vec<BoxN>,
    pub gaps: Vec<BoxN>,
    pub levels: Vec<LevelObs>,
    pub trendlines: Vec<LineObs>,
    pub chart_patterns: Vec<PatternObs>,
    pub candle_patterns: Vec<PatternObs>,
    pub volume: Option<VolumeObs>,
    pub momentum: Option<MomentumObs>,
    pub ma: Option<MaObs>,
    pub notes: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extraction_roundtrip_defaults() {
        let e: Extraction = serde_json::from_str("{}").unwrap();
        assert!(e.ticker.is_none() && e.levels.is_empty() && e.trend.is_none());

        let full = include_str!("../tests/fixtures/extraction_full.json");
        let a: Extraction = serde_json::from_str(full).unwrap();
        let b: Extraction = serde_json::from_str(&serde_json::to_string(&a).unwrap()).unwrap();
        assert_eq!(a, b);
        assert_eq!(a.timeframe.as_ref().unwrap().value, Timeframe::D1);
        assert_eq!(a.trend, Some((Direction::Up, 0.7)));
    }

    #[test]
    fn timeframe_parsing_and_intraday() {
        let p = |s: &str| serde_json::from_value::<Timeframe>(serde_json::json!(s)).unwrap();
        assert_eq!(p("5m"), Timeframe::M5);
        assert_eq!(p("4H"), Timeframe::H4);
        assert_eq!(p("daily"), Timeframe::D1);
        assert_eq!(p("1W"), Timeframe::W1);
        assert_eq!(p("1M"), Timeframe::MN1);
        assert_eq!(p("3 days"), Timeframe::Other("3 days".into()));
        assert!(p("15m").is_intraday() && !p("1D").is_intraday());
    }
}
