# Tauri command reference

All commands are local, operate on demo state, and never call a broker.

| Command | Arguments | Result |
| --- | --- | --- |
| `get_account` | none | Balance, equity, margin and free margin for account 1 |
| `get_positions` | none | Open position list |
| `place_market_order` | `symbol`, `side` (`BUY`/`SELL`), `volume`, `price`, optional `stop_loss`, `take_profit` | New local position id; rejects unknown symbols and invalid volume/margin |
| `close_position` | `id`, `price` | Realized demo P/L; closes the position and updates balance |

The `tick` and `candle_update` event names are reserved by the provider integration contract and are not emitted by the simulator yet.
