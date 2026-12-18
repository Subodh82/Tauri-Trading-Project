use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Ohlc {
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
}
pub fn sma(values: &[f64], period: usize) -> Vec<Option<f64>> {
    values
        .iter()
        .enumerate()
        .map(|(i, _)| {
            if period == 0 || i + 1 < period {
                None
            } else {
                Some(values[i + 1 - period..=i].iter().sum::<f64>() / period as f64)
            }
        })
        .collect()
}
pub fn ema(values: &[f64], period: usize) -> Vec<Option<f64>> {
    if period == 0 {
        return vec![None; values.len()];
    }
    let alpha = 2.0 / (period as f64 + 1.0);
    let mut prev = None;
    values
        .iter()
        .map(|value| {
            let next = prev.map_or(*value, |p: f64| alpha * value + (1.0 - alpha) * p);
            prev = Some(next);
            Some(next)
        })
        .collect()
}
pub fn rsi(values: &[f64], period: usize) -> Vec<Option<f64>> {
    let mut out = vec![None; values.len()];
    if period == 0 || values.len() <= period {
        return out;
    }
    let mut gain = 0.0;
    let mut loss = 0.0;
    for i in 1..=period {
        let d = values[i] - values[i - 1];
        gain += d.max(0.0);
        loss += (-d).max(0.0);
    }
    gain /= period as f64;
    loss /= period as f64;
    out[period] = Some(if loss == 0.0 {
        100.0
    } else {
        100.0 - 100.0 / (1.0 + gain / loss)
    });
    for i in period + 1..values.len() {
        let d = values[i] - values[i - 1];
        gain = (gain * (period - 1) as f64 + d.max(0.0)) / period as f64;
        loss = (loss * (period - 1) as f64 + (-d).max(0.0)) / period as f64;
        out[i] = Some(if loss == 0.0 {
            100.0
        } else {
            100.0 - 100.0 / (1.0 + gain / loss)
        });
    }
    out
}
pub fn atr(candles: &[Ohlc], period: usize) -> Vec<Option<f64>> {
    let mut tr = Vec::with_capacity(candles.len());
    let mut prior: Option<f64> = None;
    for c in candles {
        let range = match prior {
            Some(close) => (c.high - c.low)
                .max((c.high - close).abs())
                .max((c.low - close).abs()),
            None => c.high - c.low,
        };
        tr.push(range);
        prior = Some(c.close);
    }
    sma(&tr, period)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sma_reference() {
        assert_eq!(
            sma(&[1., 2., 3., 4.], 3),
            vec![None, None, Some(2.), Some(3.)]
        );
    }
    #[test]
    fn ema_reference() {
        let e = ema(&[1., 2., 3.], 3);
        assert_eq!(e, vec![Some(1.), Some(1.5), Some(2.25)]);
    }
    #[test]
    fn rising_rsi_is_one_hundred() {
        assert_eq!(rsi(&[1., 2., 3., 4.], 2)[3], Some(100.));
    }
}
