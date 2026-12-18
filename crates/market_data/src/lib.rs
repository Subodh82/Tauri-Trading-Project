use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Tick {
    pub symbol: String,
    pub bid: f64,
    pub ask: f64,
    pub time_ms: i64,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Candle {
    pub symbol: String,
    pub timeframe_seconds: u32,
    pub time: i64,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: u64,
}
pub trait MarketDataProvider {
    type Error;
    fn history(
        &self,
        symbol: &str,
        timeframe_seconds: u32,
        from: i64,
        to: i64,
    ) -> Result<Vec<Candle>, Self::Error>;
    fn subscribe(&mut self, symbols: &[String]) -> Result<(), Self::Error>;
    fn next_tick(&mut self) -> Result<Option<Tick>, Self::Error>;
}
#[derive(Default)]
pub struct CandleAggregator {
    open: BTreeMap<(String, u32, i64), Candle>,
}
impl CandleAggregator {
    pub fn on_tick(&mut self, tick: &Tick, timeframe_seconds: u32) -> Option<Candle> {
        if timeframe_seconds == 0 {
            return None;
        }
        let time = tick.time_ms / 1000 / timeframe_seconds as i64 * timeframe_seconds as i64;
        let key = (tick.symbol.clone(), timeframe_seconds, time);
        let price = (tick.bid + tick.ask) / 2.0;
        match self.open.get_mut(&key) {
            Some(c) => {
                c.high = c.high.max(price);
                c.low = c.low.min(price);
                c.close = price;
                c.volume += 1;
                Some(c.clone())
            }
            None => {
                let c = Candle {
                    symbol: tick.symbol.clone(),
                    timeframe_seconds,
                    time,
                    open: price,
                    high: price,
                    low: price,
                    close: price,
                    volume: 1,
                };
                self.open.insert(key, c.clone());
                Some(c)
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn aggregates_ticks_in_time_bucket() {
        let mut a = CandleAggregator::default();
        let t = |p, t| Tick {
            symbol: "EURUSD".into(),
            bid: p,
            ask: p,
            time_ms: t,
        };
        a.on_tick(&t(1.1, 61_000), 60);
        let c = a.on_tick(&t(1.2, 90_000), 60).unwrap();
        assert_eq!(c.open, 1.1);
        assert_eq!(c.high, 1.2);
        assert_eq!(c.volume, 2);
    }
}
