//! One rule per category. Each returns a subscore (0–100, 50 = neutral),
//! a support value (0–1: how much evidence there was) and evidence lines.
use super::{Category, CategoryScore, Evidence};
use crate::model::{Bias, Direction, Extraction, PatternObs, Provenance};

pub(super) fn evaluate(c: Category, ex: &Extraction) -> CategoryScore {
    let (subscore, support, evidence) = match c {
        Category::Trend => trend(ex),
        Category::Momentum => momentum(ex),
        Category::Volume => volume(ex),
        Category::SupportResistance => support_resistance(ex),
        Category::MaAlignment => ma(ex),
        Category::ChartPatterns => patterns(&ex.chart_patterns, 40.0, "chart pattern"),
        Category::Candles => patterns(&ex.candle_patterns, 30.0, "candlestick pattern"),
    };
    CategoryScore { category: c, subscore: subscore.clamp(0.0, 100.0), support: support.clamp(0.0, 1.0), evidence }
}

fn ev(text: impl Into<String>, bias: Bias, provenance: Provenance) -> Evidence { Evidence { text: text.into(), bias, provenance } }
fn bias_of(x: f64) -> Bias { if x > 0.0 { Bias::Bullish } else if x < 0.0 { Bias::Bearish } else { Bias::Neutral } }

/// +1 for higher, −1 for lower, from the last 4 swing highs and 4 swing lows.
/// Returns (structure −1..1, HH, LH, HL, LL).
pub(crate) fn structure(ex: &Extraction) -> Option<(f64, usize, usize, usize, usize)> {
    let mut sw = ex.swings.clone();
    sw.sort_by(|a, b| a.x.total_cmp(&b.x));
    let tail = |high: bool| { let v: Vec<f64> = sw.iter().filter(|s| s.high == high).map(|s| s.y).collect(); v[v.len().saturating_sub(4)..].to_vec() };
    let (highs, lows) = (tail(true), tail(false));
    let (mut hh, mut lh, mut hl, mut ll) = (0, 0, 0, 0);
    for w in highs.windows(2) { if w[1] < w[0] { hh += 1 } else if w[1] > w[0] { lh += 1 } }
    for w in lows.windows(2) { if w[1] < w[0] { hl += 1 } else if w[1] > w[0] { ll += 1 } }
    let n = hh + lh + hl + ll;
    if n == 0 { return None; }
    Some((((hh + hl) as f64 - (lh + ll) as f64) / n as f64, hh, lh, hl, ll))
}

/// Direction sign used by volume and momentum: trend observation first, else structure.
pub(crate) fn trend_sign(ex: &Extraction) -> f64 {
    match ex.trend {
        Some((Direction::Up, _)) => 1.0, Some((Direction::Down, _)) => -1.0, Some((Direction::Sideways, _)) => 0.0,
        None => structure(ex).map(|s| s.0.signum()).unwrap_or(0.0),
    }
}

fn trend(ex: &Extraction) -> (f64, f64, Vec<Evidence>) {
    let mut comps = Vec::new();
    let mut evidence = Vec::new();
    if let Some((s, hh, lh, hl, ll)) = structure(ex) {
        comps.push(s);
        let plural = |n: usize, w: &str| format!("{n} {w}{}", if n == 1 { "" } else { "s" });
        if hh + hl > 0 { evidence.push(ev(format!("{} and {}", plural(hh, "higher high"), plural(hl, "higher low")), Bias::Bullish, Provenance::Estimated)); }
        if lh + ll > 0 { evidence.push(ev(format!("{} and {}", plural(lh, "lower high"), plural(ll, "lower low")), Bias::Bearish, Provenance::Estimated)); }
    }
    if let Some((d, st)) = ex.trend {
        let v = match d { Direction::Up => st, Direction::Down => -st, Direction::Sideways => 0.0 };
        comps.push(v);
        let word = match d { Direction::Up => "Uptrend", Direction::Down => "Downtrend", Direction::Sideways => "Sideways range" };
        let strength = if st >= 0.67 { "strong" } else if st >= 0.34 { "moderate" } else { "weak" };
        evidence.push(ev(format!("{word} with {strength} strength"), bias_of(v), Provenance::Estimated));
    }
    if comps.is_empty() { return (50.0, 0.0, evidence); }
    let mean = comps.iter().sum::<f64>() / comps.len() as f64;
    let support = if ex.swings.len() >= 2 && structure(ex).is_some() { (ex.swings.len() as f64 / 4.0).min(1.0) } else { 0.6 };
    (50.0 + 50.0 * mean, support, evidence)
}

fn momentum(ex: &Extraction) -> (f64, f64, Vec<Evidence>) {
    let mut comps = Vec::new();
    let mut evidence = Vec::new();
    for i in &ex.indicators {
        let up = i.name.to_uppercase();
        if up.contains("RSI") {
            if let Some(v) = i.value {
                let s = 20.0 + 60.0 * ((v - 30.0) / 40.0).clamp(0.0, 1.0);
                comps.push(s);
                let zone = if v >= 70.0 { " (overbought zone)" } else if v <= 30.0 { " (oversold zone)" } else { "" };
                evidence.push(ev(format!("RSI {v:.1}{zone}"), bias_of(s - 50.0), i.provenance));
            }
        } else if up.contains("STOCH") {
            if let Some(v) = i.value {
                let s = 20.0 + 60.0 * ((v - 20.0) / 60.0).clamp(0.0, 1.0);
                comps.push(s);
                evidence.push(ev(format!("Stochastic {v:.1}"), bias_of(s - 50.0), i.provenance));
            }
        }
        if up.contains("MACD") || up.contains("RSI") || up.contains("STOCH") {
            if let Some(st) = i.state.as_deref().map(str::to_lowercase) {
                let s = if st.contains("bull") { 65.0 } else if st.contains("bear") { 35.0 } else { continue };
                comps.push(s);
                evidence.push(ev(format!("{} {}", i.name, st), bias_of(s - 50.0), i.provenance));
            }
        }
    }
    let has_ind = !comps.is_empty();
    let mut s = if has_ind { comps.iter().sum::<f64>() / comps.len() as f64 } else { 50.0 };
    let sign = trend_sign(ex);
    let mut has_obs = false;
    if let Some(m) = &ex.momentum {
        if let Some(acc) = m.accelerating {
            has_obs = true;
            let adj = if acc { 10.0 * sign } else { -10.0 * sign };
            s += adj;
            if sign != 0.0 { evidence.push(ev(if acc { "Momentum accelerating with the trend" } else { "Momentum decelerating" }, bias_of(adj), Provenance::Estimated)); }
        }
        if let Some(d) = m.divergence {
            has_obs = true;
            let adj = match d { Bias::Bullish => 20.0, Bias::Bearish => -20.0, Bias::Neutral => 0.0 };
            s += adj;
            if adj != 0.0 { evidence.push(ev(format!("{} divergence", if adj > 0.0 { "Bullish" } else { "Bearish" }), d, Provenance::Estimated)); }
        }
    }
    let support = if has_ind { 1.0 } else if has_obs { 0.5 } else { 0.0 };
    (s, support, evidence)
}

fn volume(ex: &Extraction) -> (f64, f64, Vec<Evidence>) {
    let Some(v) = ex.volume.as_ref().filter(|v| v.visible) else { return (50.0, 0.0, vec![]) };
    let sign = trend_sign(ex);
    let mut s = 50.0;
    let mut evidence = Vec::new();
    match v.confirms_price {
        Some(true) => { s += 20.0 * sign; if sign != 0.0 { evidence.push(ev("Volume confirms the price move", bias_of(sign), Provenance::Estimated)); } }
        Some(false) => { s -= 15.0 * sign; if sign != 0.0 { evidence.push(ev("Volume does not confirm the price move", bias_of(-sign), Provenance::Estimated)); } }
        None => {}
    }
    if v.recent_spike { s += 5.0 * sign; evidence.push(ev("Recent volume spike", bias_of(sign), Provenance::Estimated)); }
    (s, if v.confirms_price.is_some() { 0.8 } else { 0.4 }, evidence)
}

fn support_resistance(ex: &Extraction) -> (f64, f64, Vec<Evidence>) {
    let Some(py) = ex.last_price_y else { return (50.0, 0.0, vec![]) };
    if ex.levels.is_empty() { return (50.0, 0.0, vec![]); }
    let support = (ex.levels.len() as f64 * 0.3).min(1.0);
    let fmt = |p: Option<f64>| p.map(|p| format!(" near {p:.2}")).unwrap_or_default();
    // Screen y grows downward: a level with y > py is below the price.
    let broken_res = ex.levels.iter().filter(|l| !l.support && l.y > py + 0.01).min_by(|a, b| a.y.total_cmp(&b.y));
    let broken_sup = ex.levels.iter().filter(|l| l.support && l.y < py - 0.01).max_by(|a, b| a.y.total_cmp(&b.y));
    let sup_below = ex.levels.iter().filter(|l| l.support && l.y >= py).min_by(|a, b| a.y.total_cmp(&b.y));
    let res_above = ex.levels.iter().filter(|l| !l.support && l.y <= py).max_by(|a, b| a.y.total_cmp(&b.y));
    let (s, e) = match (broken_res, broken_sup) {
        (Some(r), None) => (75.0, ev(format!("Price has broken above resistance{}", fmt(r.price)), Bias::Bullish, r.provenance)),
        (None, Some(l)) => (25.0, ev(format!("Price has broken below support{}", fmt(l.price)), Bias::Bearish, l.provenance)),
        _ => match (sup_below, res_above) {
            (Some(l), _) if l.y - py <= 0.15 => (60.0, ev(format!("Price is holding just above support{}", fmt(l.price)), Bias::Bullish, l.provenance)),
            (_, Some(r)) if py - r.y <= 0.15 => (40.0, ev(format!("Price is pressing into resistance{}", fmt(r.price)), Bias::Bearish, r.provenance)),
            _ => (50.0, ev("Price is between support and resistance", Bias::Neutral, Provenance::Estimated)),
        },
    };
    (s, support, vec![e])
}

fn ma(ex: &Extraction) -> (f64, f64, Vec<Evidence>) {
    let Some(m) = &ex.ma else { return (50.0, 0.0, vec![]) };
    let base = match m.stacked { Bias::Bullish => 80.0, Bias::Bearish => 20.0, Bias::Neutral => 50.0 };
    let s = base + 5.0 * (m.price_above.len() as f64 - m.price_below.len() as f64);
    let list = |v: &Vec<u32>| v.iter().map(|p| p.to_string()).collect::<Vec<_>>().join("/");
    let mut evidence = vec![ev(match m.stacked { Bias::Bullish => "Moving averages stacked bullishly", Bias::Bearish => "Moving averages stacked bearishly", Bias::Neutral => "Moving averages mixed" }, m.stacked, Provenance::Estimated)];
    if !m.price_above.is_empty() { evidence.push(ev(format!("Price above the {}-period averages", list(&m.price_above)), Bias::Bullish, Provenance::Estimated)); }
    if !m.price_below.is_empty() { evidence.push(ev(format!("Price below the {}-period averages", list(&m.price_below)), Bias::Bearish, Provenance::Estimated)); }
    (s, 0.8, evidence)
}

pub(crate) const MIN_CLARITY: f64 = 0.6;

fn patterns(ps: &[PatternObs], span: f64, kind: &str) -> (f64, f64, Vec<Evidence>) {
    let clear: Vec<&PatternObs> = ps.iter().filter(|p| p.clarity >= MIN_CLARITY).collect();
    if clear.is_empty() { return (50.0, 0.0, vec![]); }
    let sign = |b: Bias| match b { Bias::Bullish => 1.0, Bias::Bearish => -1.0, Bias::Neutral => 0.0 };
    let total: f64 = clear.iter().map(|p| p.clarity).sum();
    let m = clear.iter().map(|p| sign(p.bias) * p.clarity).sum::<f64>() / total;
    let evidence = clear.iter().map(|p| ev(format!("Possible {} ({kind}, clarity {:.0}%)", p.name, p.clarity * 100.0), p.bias, Provenance::Estimated)).collect();
    let support = clear.iter().map(|p| p.clarity).fold(0.0, f64::max);
    (50.0 + span * m, support, evidence)
}
