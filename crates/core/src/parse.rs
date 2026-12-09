//! Turns a model reply into a sanitised `Extraction`. Local models are messy:
//! prose around the JSON, trailing commas, numbers as strings, impossible values.
use crate::model::{BoxN, Extraction};
use regex::Regex;
use serde_json::{Map, Value};
use std::sync::OnceLock;

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum ParseError { NoJson, Invalid(String) }

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParseError::NoJson => write!(f, "The AI reply contained no analysis data."),
            ParseError::Invalid(e) => write!(f, "The AI reply could not be read: {e}"),
        }
    }
}

/// Parse and sanitise. Returns the extraction plus data-integrity notes
/// describing anything that was dropped or corrected.
pub fn parse_extraction(reply: &str) -> Result<(Extraction, Vec<String>), ParseError> {
    let obj = find_json_object(reply).ok_or(ParseError::NoJson)?;
    let mut notes = Vec::new();
    let mut obj = obj;
    coerce_fields(&mut obj, &mut notes);
    let mut ex = deserialize_tolerant(obj, &mut notes);
    sanitise(&mut ex, &mut notes);
    Ok((ex, notes))
}

/// First JSON object in `text` that deserializes as `T` (prose and trailing commas tolerated).
pub fn find_object<T: serde::de::DeserializeOwned>(text: &str) -> Option<T> {
    find_json_object(text).and_then(|m| serde_json::from_value(Value::Object(m)).ok())
}

fn trailing_commas() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r",(\s*[}\]])").unwrap())
}

/// True when the extraction holds at least one chart observation the scorer can use.
/// A reply like `{}` or `{"error": "..."}` parses but is not a reading of the chart.
pub fn is_useful(ex: &Extraction) -> bool {
    !ex.swings.is_empty() || ex.trend.is_some() || !ex.levels.is_empty() || ex.indicators.iter().any(|i| i.value.is_some() || i.state.is_some())
}

/// First balanced top-level `{…}` (string-aware) that parses as a JSON object.
/// If a balanced object fails to parse, its inner objects are skipped too, so a
/// nested value such as `price_shown` is never mistaken for the whole reply.
fn find_json_object(text: &str) -> Option<Map<String, Value>> {
    let bytes = text.as_bytes();
    let mut skip_to = 0usize;
    for (start, _) in text.match_indices('{') {
        if start < skip_to { continue; }
        let (mut depth, mut in_str, mut esc) = (0i32, false, false);
        for (i, &b) in bytes.iter().enumerate().skip(start) {
            if in_str {
                match (esc, b) { (true, _) => esc = false, (false, b'\\') => esc = true, (false, b'"') => in_str = false, _ => {} }
                continue;
            }
            match b {
                b'"' => in_str = true,
                b'{' => depth += 1,
                b'}' => {
                    depth -= 1;
                    if depth == 0 {
                        let cleaned = trailing_commas().replace_all(&text[start..=i], "$1");
                        if let Ok(Value::Object(m)) = serde_json::from_str::<Value>(&cleaned) { return Some(m); }
                        skip_to = i + 1;
                        break;
                    }
                }
                _ => {}
            }
        }
    }
    None
}

fn num(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.trim().trim_end_matches('%').replace(['$', ',', ' '], "").parse().ok(),
        _ => None,
    }
}

/// Coerce `keys` on an object to numbers. Required keys that fail → Err(key);
/// optional keys that fail → set to null.
fn fix_obj(o: &mut Map<String, Value>, required: &[&str], optional: &[&str]) -> Result<(), String> {
    for k in required {
        match o.get(*k).and_then(num) { Some(n) => { o.insert((*k).into(), n.into()); } None => return Err((*k).into()) }
    }
    for k in optional {
        if let Some(v) = o.get(*k) {
            if v.is_null() { continue; }
            match num(v) { Some(n) => { o.insert((*k).into(), n.into()); } None => { o.insert((*k).into(), Value::Null); } }
        }
    }
    Ok(())
}

fn fix_list(root: &mut Map<String, Value>, key: &str, required: &[&str], optional: &[&str], notes: &mut Vec<String>) {
    let Some(Value::Array(items)) = root.get_mut(key) else { return };
    items.retain_mut(|it| {
        let Value::Object(o) = it else { notes.push(format!("Dropped a malformed {key} entry.")); return false };
        if key.ends_with("patterns") {
            if let Some(Value::Object(b)) = o.get_mut("bbox") {
                if fix_obj(b, &["x", "y", "w", "h"], &[]).is_err() { o.insert("bbox".into(), Value::Null); }
            }
        }
        match fix_obj(o, required, optional) {
            Ok(()) => true,
            Err(k) => { notes.push(format!("Dropped a {key} entry with an unreadable {k}.")); false }
        }
    });
}

fn coerce_fields(root: &mut Map<String, Value>, notes: &mut Vec<String>) {
    if let Some(Value::Object(o)) = root.get_mut("price_shown") {
        if fix_obj(o, &["value"], &[]).is_err() {
            root.remove("price_shown");
            notes.push("Displayed price was unreadable and was dropped.".into());
        }
    }
    for k in ["candles_visible", "last_price_y"] {
        if let Some(v) = root.get(k) {
            if !v.is_null() {
                let n = num(v);
                root.insert(k.into(), n.map(|n| if k == "candles_visible" { Value::from(n.max(0.0).round() as u64) } else { n.into() }).unwrap_or(Value::Null));
            }
        }
    }
    if let Some(Value::Array(t)) = root.get_mut("trend") {
        match t.get(1).and_then(num) { Some(n) if t.len() == 2 => t[1] = n.into(), _ => { root.insert("trend".into(), Value::Null); } }
    }
    fix_list(root, "axis_labels", &["value", "y"], &[], notes);
    fix_list(root, "indicators", &[], &["value"], notes);
    fix_list(root, "swings", &["x", "y"], &["price"], notes);
    fix_list(root, "levels", &["y"], &["price", "touches"], notes);
    fix_list(root, "trendlines", &["x1", "y1", "x2", "y2"], &[], notes);
    fix_list(root, "consolidation", &["x", "y", "w", "h"], &[], notes);
    fix_list(root, "gaps", &["x", "y", "w", "h"], &[], notes);
    fix_list(root, "chart_patterns", &["clarity"], &[], notes);
    fix_list(root, "candle_patterns", &["clarity"], &[], notes);
    if let Some(Value::Array(levels)) = root.get_mut("levels") {
        for l in levels.iter_mut() {
            if let Some(t) = l.get_mut("touches") { if let Some(n) = t.as_f64() { *t = Value::from(n.max(0.0).round() as u64); } }
        }
    }
}

/// Deserialize; if the whole object fails, keep every top-level field that
/// deserializes on its own and note the ones that do not.
fn deserialize_tolerant(obj: Map<String, Value>, notes: &mut Vec<String>) -> Extraction {
    if let Ok(ex) = serde_json::from_value::<Extraction>(Value::Object(obj.clone())) { return ex; }
    let mut keep = Map::new();
    for (k, v) in obj {
        let mut one = Map::new();
        one.insert(k.clone(), v.clone());
        if serde_json::from_value::<Extraction>(Value::Object(one)).is_ok() {
            keep.insert(k, v);
        } else {
            notes.push(format!("Ignored unreadable field \"{k}\" in the AI reply."));
        }
    }
    serde_json::from_value(Value::Object(keep)).unwrap_or_default()
}

fn c01(v: f64) -> f64 { if v.is_finite() { v.clamp(0.0, 1.0) } else { 0.0 } }
fn cbox(b: &mut BoxN) { b.x = c01(b.x); b.y = c01(b.y); b.w = c01(b.w).min(1.0 - b.x); b.h = c01(b.h).min(1.0 - b.y); }
fn pos(p: &mut Option<f64>) { if matches!(p, Some(v) if !(v.is_finite() && *v > 0.0)) { *p = None; } }

/// Indicators bounded 0–100.
const BOUNDED: [&str; 4] = ["RSI", "STOCH", "ADX", "MFI"];

fn sanitise(ex: &mut Extraction, notes: &mut Vec<String>) {
    ex.indicators.retain(|i| !i.name.trim().is_empty());
    for i in ex.indicators.iter_mut() {
        let up = i.name.to_uppercase();
        // Only numbers printed on the chart are kept; a model's own estimate of an indicator is a fabricated number.
        if i.value.is_some() && i.provenance != crate::model::Provenance::Visible {
            notes.push(format!("{} value was not printed on the chart and was discarded.", i.name));
            i.value = None;
        }
        if let Some(v) = i.value {
            let bounded = BOUNDED.iter().any(|b| up.contains(b));
            if !v.is_finite() || (bounded && !(0.0..=100.0).contains(&v)) {
                notes.push(format!("{} value {v} is impossible and was discarded.", i.name));
                i.value = None;
            }
        }
    }
    if let Some(p) = &mut ex.price_shown { if !(p.value.is_finite() && p.value > 0.0) { notes.push("Displayed price was not a valid price.".into()); ex.price_shown = None; } }
    ex.axis_labels.retain(|a| a.value.is_finite());
    for a in ex.axis_labels.iter_mut() { a.y = c01(a.y); }
    for s in ex.swings.iter_mut() { s.x = c01(s.x); s.y = c01(s.y); pos(&mut s.price); }
    for l in ex.levels.iter_mut() { l.y = c01(l.y); pos(&mut l.price); }
    for t in ex.trendlines.iter_mut() { t.x1 = c01(t.x1); t.y1 = c01(t.y1); t.x2 = c01(t.x2); t.y2 = c01(t.y2); }
    for b in ex.consolidation.iter_mut().chain(ex.gaps.iter_mut()) { cbox(b); }
    for p in ex.chart_patterns.iter_mut().chain(ex.candle_patterns.iter_mut()) {
        if p.clarity > 1.0 || p.clarity < 0.0 { notes.push(format!("{} clarity {} was out of range and was clamped.", p.name, p.clarity)); }
        p.clarity = c01(p.clarity);
        if let Some(b) = &mut p.bbox { cbox(b); }
    }
    ex.last_price_y = ex.last_price_y.map(c01);
    if let Some(t) = &mut ex.trend { t.1 = c01(t.1); }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIN: &str = r#"{"trend":["up",0.6],"swings":[]}"#;

    #[test]
    fn prose_wrapped_json() {
        let reply = format!("Sure! ```json\n{MIN}\n``` Hope this helps {{not json}}");
        let (ex, _) = parse_extraction(&reply).unwrap();
        assert_eq!(ex.trend.unwrap().1, 0.6);
    }

    #[test]
    fn trailing_commas_and_string_numbers() {
        let reply = r#"{"price_shown":{"value":"$1,123.40","provenance":"visible","evidence":"tag",},
            "chart_patterns":[{"name":"Flag","bias":"bullish","clarity":"high"},
                              {"name":"Wedge","bias":"bearish","clarity":"0.8"}],}"#;
        let (ex, notes) = parse_extraction(reply).unwrap();
        assert_eq!(ex.price_shown.unwrap().value, 1123.40);
        assert_eq!(ex.chart_patterns.len(), 1);
        assert_eq!(ex.chart_patterns[0].name, "Wedge");
        assert!(notes.iter().any(|n| n.contains("clarity")), "{notes:?}");
    }

    #[test]
    fn clamps_out_of_range() {
        let reply = r#"{"indicators":[{"name":"RSI","value":140,"provenance":"visible"}],
            "chart_patterns":[{"name":"Cup","bias":"bullish","clarity":3.0,"bbox":{"x":-0.2,"y":0.5,"w":1.4,"h":0.2}}],
            "last_price_y":1.7,"trend":["down",4]}"#;
        let (ex, notes) = parse_extraction(reply).unwrap();
        assert_eq!(ex.indicators[0].value, None);
        assert!(notes.iter().any(|n| n.contains("RSI")));
        let p = &ex.chart_patterns[0];
        assert_eq!(p.clarity, 1.0);
        let b = p.bbox.unwrap();
        assert_eq!((b.x, b.w), (0.0, 1.0));
        assert_eq!(ex.last_price_y, Some(1.0));
        assert_eq!(ex.trend.unwrap().1, 1.0);
    }

    #[test]
    fn visible_indicator_value_requires_indicator_name() {
        let reply = r#"{"indicators":[{"name":"","value":55,"provenance":"visible"},{"name":"MACD","state":"bullish"}]}"#;
        let (ex, _) = parse_extraction(reply).unwrap();
        assert_eq!(ex.indicators.len(), 1);
        assert_eq!(ex.indicators[0].name, "MACD");
    }

    #[test]
    fn indicator_values_must_be_printed_on_the_chart() {
        let reply = r#"{"indicators":[{"name":"RSI","value":62,"provenance":"estimated"},
                                      {"name":"MACD","value":1.2},
                                      {"name":"Stochastic","value":80,"provenance":"visible"}]}"#;
        let (ex, notes) = parse_extraction(reply).unwrap();
        assert_eq!(ex.indicators[0].value, None);
        assert_eq!(ex.indicators[1].value, None);
        assert_eq!(ex.indicators[2].value, Some(80.0));
        assert!(notes.iter().any(|n| n.contains("RSI") && n.contains("not printed")), "{notes:?}");
    }

    #[test]
    fn negative_prices_dropped() {
        let reply = r#"{"levels":[{"support":true,"y":0.5,"price":-3}],"axis_labels":[{"value":"abc","y":0.2},{"value":100,"y":0.5}]}"#;
        let (ex, _) = parse_extraction(reply).unwrap();
        assert_eq!(ex.levels[0].price, None);
        assert_eq!(ex.axis_labels.len(), 1);
    }

    #[test]
    fn nested_object_not_taken_as_root() {
        let reply = r#"{'trend': 'up', "price_shown": {"value": 5, "provenance": "visible"}}"#;
        assert_eq!(parse_extraction(reply).unwrap_err(), ParseError::NoJson);
    }

    #[test]
    fn empty_or_unrelated_object_is_not_useful() {
        assert!(!is_useful(&parse_extraction("{}").unwrap().0));
        assert!(!is_useful(&parse_extraction(r#"{"error":"cannot see a chart"}"#).unwrap().0));
        assert!(is_useful(&parse_extraction(MIN).unwrap().0));
        assert!(is_useful(&parse_extraction(r#"{"levels":[{"support":true,"y":0.5}]}"#).unwrap().0));
    }

    #[test]
    fn no_json_errors() {
        assert_eq!(parse_extraction("I cannot analyze this").unwrap_err(), ParseError::NoJson);
    }
}
