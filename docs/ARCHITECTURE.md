# Architecture

Atlas is a desktop paper-trading terminal. The Tauri process owns the SQLite database and order/account commands; React owns the dockable trading workspace; Rust workspace crates hold calculation logic independently of the UI.

```text
React workspace ── Tauri invoke ── Rust command layer ── SQLite
       │                                 │
  lightweight-charts              terminal-engine
                                   terminal-indicators
                                   terminal-market-data
```

## Crates

- `terminal-engine`: account equity/margin calculations, order validation and position value formulas.
- `terminal-indicators`: SMA, EMA, RSI and ATR functions over price series.
- `terminal-market-data`: provider contract, tick/candle models and timeframe candle aggregation.
- `src-tauri`: command boundary and local database initialization.

## Data rules

- One local demo account starts with USD 10,000.
- Forex contract size is 100,000 units; the initial margin rates and symbol specs are seeded in `src-tauri/src/lib.rs`.
- Floating P/L = signed price movement × volume × contract size. Equity = balance + floating P/L. Free margin = equity − used margin. Used margin = volume × contract size × mark × margin rate.
- The sample feed is explicitly simulated. UI quote values and backend illustrative marks are not connected to a broker or suitable for financial decisions.

## Provider interface

Implement `MarketDataProvider` in `crates/market_data` for a public market-data source. `history` returns closed OHLCV bars; `subscribe` selects symbols; `next_tick` yields timestamped bid/ask values. Adapt incoming ticks through `CandleAggregator`, persist completed candles, and publish `tick` and `candle_update` Tauri events. The current implementation intentionally ships only the simulator; no provider credentials are needed.

## Persistence and errors

SQLite lives in the OS app-data directory as `atlas-terminal.sqlite`. Tables are initialized idempotently at startup. Tauri commands return readable errors to the frontend. Add versioned SQL migration files before changing a released schema.
