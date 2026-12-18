# Atlas Virtual Terminal

An MT5-inspired desktop paper-trading terminal built with Tauri 2, React, TypeScript and Rust. It includes a virtual USD account, a dark trading workspace, charting, an indicator/calculation crate, candle aggregation interfaces and local SQLite persistence. It has no broker connection and cannot place real-money trades.

## Requirements

- Node.js 22 or newer and npm
- Rust stable with the platform toolchain
- Tauri desktop prerequisites for your OS: see [Tauri prerequisites](https://tauri.app/start/prerequisites/)

## Run

```sh
npm install
npm run tauri dev
```

Build the frontend with `npm run build`; create a desktop bundle with `npm run tauri build`. On Linux, install the WebKitGTK and appindicator development packages listed in Tauri's OS prerequisites before building. On macOS, install Xcode command line tools. On Windows, install Microsoft C++ Build Tools and WebView2.

## Workspace map

```text
src/                         React terminal shell
src-tauri/                   Tauri commands and SQLite initialization
crates/engine/               Virtual account and order calculations
crates/indicators/           SMA, EMA, RSI and ATR
crates/market_data/          Provider trait and candle aggregation
docs/                        Architecture, command reference, user guide
```

## Checks

```sh
npm run build
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

CI runs these checks across Windows, macOS and Linux. To package locally, run `npm run tauri build` on each target OS. Signing and updater configuration require organization-owned certificates and are not configured in this source tree.

## Presentation walkthrough

1. Launch the terminal and point out the visible SIMULATION badge and simulated feed label.
2. Select symbols in Market Watch; change chart timeframes and toggle themes.
3. Place a small virtual BUY/SELL order and show its row in Trade.
4. Close a position and explain balance/equity and the local SQLite account state.
5. Show `docs/ARCHITECTURE.md`, `docs/API.md`, and the Rust workspace crates.

Verification results are recorded in `docs/TEST_REPORT.md`.

## Scope

The brief referenced separate specification Sections 6, 7 and 9, but those sections were not included in the supplied text. This implementation documents explicit initial contract/margin assumptions. The current UI chart and quotes are demonstrative simulation data; provider streaming, complete pending/SL/TP/hedging/stop-out workflows, full migration management, export/reporting, localization and installer signing remain follow-on work. See the architecture and API documents for the current boundary.
