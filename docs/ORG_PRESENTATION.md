# Organization demo and implementation guide

## Before presenting

1. Install Node.js 22+, Rust stable, and the platform prerequisites linked from `README.md`.
2. In the project root, run `npm install` followed by `npm run tauri dev`.
3. Confirm the SIMULATION badge appears and explain that all quotes and order fills are virtual.
4. If using a browser preview, run `npm run dev`; this preview stores trades only for the current page session. The desktop app stores positions in SQLite under the OS application-data directory.

## Suggested 7-minute walkthrough

1. **Product and safety (30 sec):** Introduce Atlas as a local paper terminal. Point to the simulation labels and the absence of broker credentials or broker APIs.
2. **Workspace (60 sec):** Show Market Watch, Navigator, chart area, timeframe selectors, chart styles and the bottom Toolbox. Select another symbol and switch light/dark theme.
3. **Place a demo trade (60 sec):** Set a small volume, optional stop/target, then click BUY or SELL. Show the position in Trade and its floating P/L.
4. **Account math (60 sec):** Explain balance, equity, used margin and free margin. Walk through the documented formula assumptions in `ARCHITECTURE.md`.
5. **Local persistence (45 sec):** Open the app-data SQLite database if appropriate and show accounts, positions, orders and deals. Restarting the desktop app reloads the open positions and balance.
6. **Code structure (90 sec):** Show the Rust workspace crates and their tests. `engine` holds independent account formulas, `indicators` holds series functions and `market_data` defines provider/candle types.
7. **Roadmap and quality (60 sec):** Show CI for Windows/macOS/Linux, documentation, and clearly call out the features that remain before production-like simulation: real public market feeds, automatic stop/target processing, pending orders, full indicator catalog and end-to-end UI coverage.

## Development sequence

1. Scaffold the React + TypeScript Tauri shell (`npm create tauri-app@latest . -- --template react-ts --manager npm`).
2. Keep engine, indicator and market-data logic in separate Rust workspace crates so they can compile and test without rendering UI components.
3. Add SQLite schema changes as ordered SQL files in `src-tauri/migrations`; initialize them from Tauri setup and keep order/account mutations on the Rust side.
4. Implement market data behind `MarketDataProvider`; add a provider adapter and reconnect/backfill policy before showing any feed as live.
5. Build the React shell and use the Zustand persisted layout store for chart selection, display mode and dock selection.
6. Add indicator formulas with published reference fixtures and edge-case tests before wiring them to a chart.
7. Route trading UI actions through Tauri commands; keep formulas in `terminal-engine` and persist fills atomically.
8. Add order types and risk behavior in small increments, each with deterministic tick-replay tests.
9. Add reports, settings and export after order history and account calculations have stable schemas.
10. Run `npm run build`, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`; CI repeats the Rust checks on all three desktop operating systems.
11. Build installers on each target OS. Configure code signing and auto-update only with organization-provided signing credentials.

The supplied assignment text references detailed calculation, schema and recovery sections that were not attached. Treat those references as open design inputs before expanding the corresponding roadmap areas.
