//! Shared test extractions.
use crate::model::*;

fn sw(high: bool, x: f64, y: f64) -> Swing { Swing { high, x, y, price: None } }
fn lvl(support: bool, y: f64) -> LevelObs { LevelObs { support, y, price: None, touches: 2, provenance: Provenance::Estimated } }

pub fn uptrend() -> Extraction {
    Extraction {
        timeframe: Some(Obs { value: Timeframe::D1, provenance: Provenance::Visible, evidence: "1D".into() }),
        swings: vec![sw(false, 0.1, 0.8), sw(true, 0.2, 0.5), sw(false, 0.3, 0.7), sw(true, 0.4, 0.4),
                     sw(false, 0.5, 0.6), sw(true, 0.6, 0.3)],
        trend: Some((Direction::Up, 0.7)),
        indicators: vec![IndicatorReading { name: "RSI".into(), params: Some("14".into()), value: Some(62.0), state: None, provenance: Provenance::Visible }],
        momentum: Some(MomentumObs { accelerating: Some(true), divergence: None }),
        ma: Some(MaObs { stacked: Bias::Bullish, price_above: vec![20, 50], price_below: vec![] }),
        volume: Some(VolumeObs { visible: true, trend: Some(Direction::Up), confirms_price: Some(true), recent_spike: false }),
        last_price_y: Some(0.3),
        levels: vec![lvl(true, 0.6), lvl(false, 0.25)],
        chart_patterns: vec![PatternObs { name: "Bull flag".into(), bias: Bias::Bullish, clarity: 0.7, bbox: None }],
        candles_visible: Some(120),
        axis_labels: vec![AxisLabel { value: 200.0, y: 0.1 }, AxisLabel { value: 100.0, y: 0.9 }],
        ..Default::default()
    }
}

/// Mirror image of `uptrend`.
pub fn downtrend() -> Extraction {
    let mut e = uptrend();
    for s in e.swings.iter_mut() { s.y = 1.0 - s.y; s.high = !s.high; }
    e.trend = Some((Direction::Down, 0.7));
    e.indicators[0].value = Some(38.0);
    e.ma = Some(MaObs { stacked: Bias::Bearish, price_above: vec![], price_below: vec![20, 50] });
    e.volume.as_mut().unwrap().trend = Some(Direction::Down);
    e.last_price_y = Some(0.7);
    e.levels = vec![lvl(false, 0.4), lvl(true, 0.75)];
    e.chart_patterns = vec![PatternObs { name: "Bear flag".into(), bias: Bias::Bearish, clarity: 0.7, bbox: None }];
    e.axis_labels = vec![AxisLabel { value: 200.0, y: 0.1 }, AxisLabel { value: 100.0, y: 0.9 }];
    e
}
