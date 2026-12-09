//! Prompts. The extraction prompt asks only for observations in a fixed JSON
//! shape (see `model::Extraction`); the narrative prompt may only reuse numbers it is given.

pub const EXTRACTION_SYSTEM: &str = r#"You are a meticulous chart reader for a technical-analysis tool.
You describe what is visible in a financial chart screenshot. You do not predict, recommend, or score.

Rules:
- Report only what you can see. If something is not visible or you are unsure, use null or an empty list.
- Never compute or guess indicator values. Only report an indicator value if the number is printed on the chart.
- provenance is "visible" only for text/numbers printed on the chart; anything you judged by eye is "estimated".
- Positions are fractions of the whole image: x from 0 (left edge) to 1 (right edge), y from 0 (top edge) to 1 (bottom edge).
- Only list a pattern if it is reasonably clear; give clarity from 0 (barely suggested) to 1 (textbook).
- Output a single JSON object and nothing else."#;

const SCHEMA: &str = r#"{
  "ticker": {"value": "SYMBOL", "provenance": "visible|estimated", "evidence": "where you saw it"} | null,
  "price_shown": {"value": 123.45, "provenance": "visible", "evidence": "..."} | null,
  "timeframe": {"value": "1m|5m|15m|30m|1h|4h|1D|1W|1M|other text", "provenance": "visible|estimated", "evidence": "..."} | null,
  "date_range": {"value": "e.g. Jun–Dec 2026", "provenance": "visible|estimated", "evidence": "..."} | null,
  "chart_type": "candlestick|line|area|bar" | null,
  "log_scale": true | false | null,
  "axis_labels": [{"value": 150.0, "y": 0.12}],          // 2–6 price-axis labels you can read, with their y position
  "indicators": [{"name": "RSI", "params": "14", "value": 61.2 | null, "state": "bullish cross|bearish cross|rising|falling" | null, "provenance": "visible|estimated"}],
  "candles_visible": 120 | null,                          // approximate number of bars/candles
  "last_price_y": 0.31 | null,                            // y of the most recent close
  "swings": [{"high": true, "x": 0.42, "y": 0.30, "price": null}],   // major swing highs and lows, left to right
  "trend": ["up|down|sideways", 0.0-1.0 strength] | null,
  "consolidation": [{"x": 0.5, "y": 0.3, "w": 0.1, "h": 0.08}],
  "gaps": [{"x": 0.6, "y": 0.4, "w": 0.02, "h": 0.05}],
  "levels": [{"support": true, "y": 0.62, "price": null, "touches": 3, "provenance": "estimated"}],
  "trendlines": [{"x1": 0.1, "y1": 0.8, "x2": 0.9, "y2": 0.4, "label": "rising support"}],
  "chart_patterns": [{"name": "bull flag", "bias": "bullish|bearish|neutral", "clarity": 0.7, "bbox": {"x": 0.6, "y": 0.2, "w": 0.2, "h": 0.2}}],
  "candle_patterns": [{"name": "hammer", "bias": "bullish", "clarity": 0.8, "bbox": null}],
  "volume": {"visible": true, "trend": "up|down|sideways" | null, "confirms_price": true | false | null, "recent_spike": false} | null,
  "momentum": {"accelerating": true | false | null, "divergence": "bullish|bearish" | null} | null,
  "ma": {"stacked": "bullish|bearish|neutral", "price_above": [20, 50], "price_below": [200]} | null,
  "notes": ["anything else important, e.g. 'price axis cut off'"]
}"#;

pub fn extraction_user(manual_ticker: Option<&str>) -> String {
    let t = match manual_ticker {
        Some(t) if !t.trim().is_empty() => format!("The user says this chart is {}. ", t.trim().to_uppercase()),
        _ => String::new(),
    };
    format!("{t}Read the attached chart screenshot and fill in this JSON shape (comments explain fields; do not include comments):\n{SCHEMA}")
}

pub const NARRATIVE_SYSTEM: &str = r#"You write short, plain-English summaries of a technical-analysis result for an experienced individual investor.
Rules:
- Use only numbers that appear in the input. Do not invent prices, indicator values, targets or percentages.
- No probabilities, no price targets, no buy/sell/hold instructions.
- Treat the score as an analytical assessment, not a probability.
- Output a single JSON object: {"summary": "3-4 sentences", "bull": "1-2 sentences", "base": "1-2 sentences", "bear": "1-2 sentences"}."#;

pub fn narrative_user(report_json: &str) -> String {
    format!("Analysis result (JSON):\n{report_json}\n\nWrite the summary and the bull, base and bear scenarios.")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schema_mentions_every_extraction_field() {
        let v = serde_json::to_value(crate::model::Extraction::default()).unwrap();
        for k in v.as_object().unwrap().keys() { assert!(SCHEMA.contains(&format!("\"{k}\"")), "missing {k}"); }
    }

    #[test]
    fn manual_ticker_is_mentioned() {
        assert!(extraction_user(Some("nvda")).starts_with("The user says this chart is NVDA."));
        assert!(!extraction_user(Some(" ")).contains("The user says"));
    }
}
