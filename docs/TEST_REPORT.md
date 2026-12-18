# Verification report

Local verification on Windows:

| Check | Result |
| --- | --- |
| `npm run build` | Passed |
| `cargo check --workspace` | Passed |
| `cargo fmt --all -- --check` | Passed |
| `cargo clippy --workspace --all-targets -- -D warnings` | Passed |
| `cargo test --workspace` | Passed: 8 Rust unit tests |

The Rust tests cover the seeded SQLite migration, basic long/short P/L, invalid and zero-free-margin orders, reference SMA/EMA/RSI values, and candle timeframe aggregation. CI is configured to repeat desktop build and Rust checks on Windows, macOS and Linux. Those remote CI runs, packaged installer builds, database UI restart flows, Tauri end-to-end testing, replay integration, and soak testing have not been run as part of this local verification.
