use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SymbolSpec {
    pub symbol: String,
    pub contract_size: f64,
    pub tick_size: f64,
    pub margin_rate: f64,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Position {
    pub id: u64,
    pub symbol: String,
    pub side: Side,
    pub volume: f64,
    pub entry: f64,
    pub stop_loss: Option<f64>,
    pub take_profit: Option<f64>,
    pub profit: f64,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Side {
    Buy,
    Sell,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Account {
    pub balance: f64,
    pub equity: f64,
    pub margin: f64,
    pub free_margin: f64,
}

pub fn unrealized_profit(
    side: &Side,
    entry: f64,
    mark: f64,
    volume: f64,
    contract_size: f64,
) -> f64 {
    let direction = if *side == Side::Buy { 1.0 } else { -1.0 };
    (mark - entry) * direction * volume * contract_size
}

pub fn account(
    balance: f64,
    positions: &[Position],
    marks: &[(String, f64)],
    specs: &[SymbolSpec],
) -> Account {
    let mut floating = 0.0;
    let mut margin = 0.0;
    for p in positions {
        let mark = marks
            .iter()
            .find(|(s, _)| s == &p.symbol)
            .map(|(_, m)| *m)
            .unwrap_or(p.entry);
        let spec = specs.iter().find(|s| s.symbol == p.symbol);
        if let Some(spec) = spec {
            let pnl = unrealized_profit(&p.side, p.entry, mark, p.volume, spec.contract_size);
            floating += if p.symbol.ends_with("JPY") {
                pnl / mark
            } else {
                pnl
            };
            let margin_price = if p.symbol.starts_with("USD") {
                1.0
            } else {
                mark
            };
            margin += p.volume * spec.contract_size * margin_price * spec.margin_rate;
        }
    }
    let equity = balance + floating;
    Account {
        balance,
        equity,
        margin,
        free_margin: equity - margin,
    }
}

pub fn validate_order(
    volume: f64,
    price: f64,
    spec: &SymbolSpec,
    free_margin: f64,
) -> Result<(), String> {
    if !volume.is_finite() || volume < 0.01 || volume > 100.0 {
        return Err("Volume must be between 0.01 and 100 lots".into());
    }
    if !price.is_finite() || price <= 0.0 {
        return Err("Price must be positive and finite".into());
    }
    let margin_price = if spec.symbol.starts_with("USD") {
        1.0
    } else {
        price
    };
    let required = volume * spec.contract_size * margin_price * spec.margin_rate;
    if required > free_margin {
        return Err(format!("Insufficient free margin: need {required:.2}"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn spec() -> SymbolSpec {
        SymbolSpec {
            symbol: "EURUSD".into(),
            contract_size: 100_000.0,
            tick_size: 0.00001,
            margin_rate: 0.01,
        }
    }
    #[test]
    fn long_profit_and_short_profit_are_signed_correctly() {
        assert!((unrealized_profit(&Side::Buy, 1.1, 1.11, 1.0, 100_000.0) - 1000.0).abs() < 1e-8);
        assert!((unrealized_profit(&Side::Sell, 1.1, 1.09, 1.0, 100_000.0) - 1000.0).abs() < 1e-8);
    }
    #[test]
    fn free_margin_zero_rejects_new_order() {
        assert!(validate_order(0.01, 1.1, &spec(), 0.0).is_err());
    }
    #[test]
    fn rejects_invalid_size() {
        assert!(validate_order(0.0, 1.1, &spec(), 100000.0).is_err());
    }
}
