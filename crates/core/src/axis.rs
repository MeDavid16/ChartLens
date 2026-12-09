//! Maps pixel rows (0–1 from top) to prices using labels read off the price axis.
use crate::model::{AxisLabel, Extraction, Provenance};
use serde::{Deserialize, Serialize};

/// price = a + b·y (linear) or exp(a + b·y) (log scale).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct AxisMap { pub log: bool, pub a: f64, pub b: f64 }

impl AxisMap {
    pub fn price_at(&self, y: f64) -> f64 {
        let v = self.a + self.b * y;
        if self.log { v.exp() } else { v }
    }
}

/// Least-squares fit through ≥2 axis labels. Returns None when labels are
/// too few, not strictly decreasing downward, or (log) non-positive.
pub fn fit(labels: &[AxisLabel], log_hint: Option<bool>) -> Option<AxisMap> {
    let mut pts: Vec<&AxisLabel> = labels.iter().filter(|l| l.value.is_finite() && l.y.is_finite()).collect();
    if pts.len() < 2 { return None; }
    pts.sort_by(|a, b| a.y.total_cmp(&b.y));
    if pts.windows(2).any(|w| !(w[1].y > w[0].y && w[1].value < w[0].value)) { return None; }
    let log = log_hint.unwrap_or(false);
    if log && pts.iter().any(|p| p.value <= 0.0) { return None; }
    let n = pts.len() as f64;
    let ys: Vec<f64> = pts.iter().map(|p| p.y).collect();
    let vs: Vec<f64> = pts.iter().map(|p| if log { p.value.ln() } else { p.value }).collect();
    let my = ys.iter().sum::<f64>() / n;
    let mv = vs.iter().sum::<f64>() / n;
    let cov: f64 = ys.iter().zip(&vs).map(|(y, v)| (y - my) * (v - mv)).sum();
    let var: f64 = ys.iter().map(|y| (y - my).powi(2)).sum();
    if var <= 0.0 { return None; }
    let b = cov / var;
    Some(AxisMap { log, a: mv - b * my, b })
}

/// Give every level and swing without a price an estimated one.
pub fn fill_prices(ex: &mut Extraction, m: &AxisMap) {
    for l in ex.levels.iter_mut().filter(|l| l.price.is_none()) {
        l.price = Some(m.price_at(l.y));
        l.provenance = Provenance::Estimated;
    }
    for s in ex.swings.iter_mut().filter(|s| s.price.is_none()) { s.price = Some(m.price_at(s.y)); }
}

/// Estimated price of the last candle, if its row is known.
pub fn last_price(ex: &Extraction, m: &AxisMap) -> Option<f64> { ex.last_price_y.map(|y| m.price_at(y)) }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{AxisLabel, LevelObs, Provenance, Swing};

    fn l(y: f64, v: f64) -> AxisLabel { AxisLabel { value: v, y } }

    #[test]
    fn linear_fit_two_labels() {
        let m = fit(&[l(0.1, 200.0), l(0.9, 100.0)], None).unwrap();
        assert!(!m.log);
        assert!((m.price_at(0.5) - 150.0).abs() < 1e-9);
    }

    #[test]
    fn log_fit() {
        let m = fit(&[l(0.1, 1000.0), l(0.9, 10.0)], Some(true)).unwrap();
        assert!((m.price_at(0.5) - 100.0).abs() < 0.5);
    }

    #[test]
    fn none_with_one_label() { assert!(fit(&[l(0.5, 10.0)], None).is_none()); }

    #[test]
    fn rejects_non_monotonic() {
        // Prices must fall as y grows (screen y points down).
        assert!(fit(&[l(0.1, 100.0), l(0.9, 200.0)], None).is_none());
        assert!(fit(&[l(0.1, 200.0), l(0.5, 100.0), l(0.9, 150.0)], None).is_none());
    }

    #[test]
    fn fills_levels_as_estimated() {
        let mut ex = Extraction {
            levels: vec![
                LevelObs { support: true, y: 0.5, price: None, touches: 2, provenance: Provenance::Unknown },
                LevelObs { support: false, y: 0.2, price: Some(190.0), touches: 1, provenance: Provenance::Visible },
            ],
            swings: vec![Swing { high: true, x: 0.3, y: 0.9, price: None }],
            ..Default::default()
        };
        let m = fit(&[l(0.1, 200.0), l(0.9, 100.0)], None).unwrap();
        fill_prices(&mut ex, &m);
        assert!((ex.levels[0].price.unwrap() - 150.0).abs() < 1e-9);
        assert_eq!(ex.levels[0].provenance, Provenance::Estimated);
        assert_eq!(ex.levels[1].price, Some(190.0));
        assert_eq!(ex.levels[1].provenance, Provenance::Visible);
        assert!((ex.swings[0].price.unwrap() - 100.0).abs() < 1e-9);
    }
}
