//! Guards the optional AI-written summary: it may not introduce numbers.
use crate::report::Report;
use regex::Regex;
use serde_json::Value;
use std::sync::OnceLock;

fn numbers() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"-?\d[\d,]*(?:\.\d+)?").unwrap())
}

/// Classification band boundaries may always be mentioned.
const BANDS: [f64; 14] = [0.0, 14.0, 15.0, 29.0, 30.0, 44.0, 45.0, 54.0, 55.0, 69.0, 70.0, 84.0, 85.0, 100.0];

/// Ok(text) when every number in `text` is within 0.5% of an allowed value,
/// an integer 1–10, or a band boundary. Err lists the offending tokens.
pub fn guard(text: &str, allowed: &[f64]) -> Result<String, Vec<String>> {
    let bad: Vec<String> = numbers().find_iter(text).filter_map(|m| {
        let tok = m.as_str();
        let v: f64 = tok.replace(',', "").parse().ok()?;
        let ok = (v.fract() == 0.0 && (1.0..=10.0).contains(&v))
            || BANDS.contains(&v)
            || allowed.iter().any(|a| (a - v).abs() <= a.abs() * 0.005 + 1e-9);
        (!ok).then(|| tok.to_string())
    }).collect();
    if bad.is_empty() { Ok(text.to_string()) } else { Err(bad) }
}

/// Every number in the report, including numbers inside its text fields.
pub fn allowed_numbers(r: &Report) -> Vec<f64> {
    fn walk(v: &Value, out: &mut Vec<f64>) {
        match v {
            Value::Number(n) => { if let Some(f) = n.as_f64() { out.push(f) } }
            Value::String(s) => out.extend(numbers().find_iter(s).filter_map(|m| m.as_str().replace(',', "").parse::<f64>().ok())),
            Value::Array(a) => a.iter().for_each(|x| walk(x, out)),
            Value::Object(o) => o.iter().filter(|(k, _)| *k != "id" && *k != "created_at" && *k != "disclaimer").for_each(|(_, x)| walk(x, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    walk(&serde_json::to_value(r).unwrap_or(Value::Null), &mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guard_accepts_known_numbers() {
        assert!(guard("Support near 101.5 and a score of 77.", &[101.50, 77.0]).is_ok());
        assert!(guard("Watch the 1,234.0 area.", &[1234.0]).is_ok());
        assert!(guard("Two scenarios and 3 risks.", &[]).is_ok());
    }

    #[test]
    fn guard_rejects_invented() {
        assert_eq!(guard("RSI is 72 and support at 101.5", &[101.5]).unwrap_err(), vec!["72".to_string()]);
        assert!(guard("Target 250", &[200.0]).is_err());
    }

    #[test]
    fn allowed_numbers_includes_report_values() {
        let r = crate::report::assemble(crate::scoring::testdata::uptrend(), vec![], &crate::imaging::ImageQuality { sharpness: 0.9, contrast: 0.8, score: 0.86 }, crate::report::Mode::Quick, "T");
        let a = allowed_numbers(&r);
        assert!(a.contains(&(r.score.score.unwrap() as f64)));
        assert!(a.iter().any(|v| (v - 181.25).abs() < 1e-6));
    }
}
