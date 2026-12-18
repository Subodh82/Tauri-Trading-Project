use rusqlite::{Connection, params};
use serde::Serialize;
use std::sync::Mutex;
use tauri::Manager;
use terminal_engine::{Position, Side, SymbolSpec, account, validate_order};

struct Storage(Mutex<Connection>);

#[derive(Serialize)]
struct AccountDto {
    balance: f64,
    equity: f64,
    margin: f64,
    free_margin: f64,
}
#[derive(Serialize)]
struct PositionDto {
    id: i64,
    symbol: String,
    side: String,
    volume: f64,
    entry: f64,
    stop_loss: Option<f64>,
    take_profit: Option<f64>,
    profit: f64,
}

fn specs() -> Vec<SymbolSpec> {
    vec![
        SymbolSpec {
            symbol: "EURUSD".into(),
            contract_size: 100_000.0,
            tick_size: 0.00001,
            margin_rate: 0.01,
        },
        SymbolSpec {
            symbol: "GBPUSD".into(),
            contract_size: 100_000.0,
            tick_size: 0.00001,
            margin_rate: 0.01,
        },
        SymbolSpec {
            symbol: "USDJPY".into(),
            contract_size: 100_000.0,
            tick_size: 0.001,
            margin_rate: 0.01,
        },
        SymbolSpec {
            symbol: "XAUUSD".into(),
            contract_size: 100.0,
            tick_size: 0.01,
            margin_rate: 0.02,
        },
        SymbolSpec {
            symbol: "BTCUSD".into(),
            contract_size: 1.0,
            tick_size: 0.1,
            margin_rate: 0.5,
        },
        SymbolSpec {
            symbol: "US500".into(),
            contract_size: 1.0,
            tick_size: 0.1,
            margin_rate: 0.05,
        },
    ]
}
fn ensure_db(conn: &Connection) -> rusqlite::Result<()> {
    let version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    if version < 1 {
        conn.execute_batch(include_str!("../migrations/0001_init.sql"))?;
        conn.pragma_update(None, "user_version", 1)?;
    }
    for s in specs() {
        conn.execute("INSERT OR IGNORE INTO symbols(symbol,contract_size,tick_size,margin_rate) VALUES(?1,?2,?3,?4)",params![s.symbol,s.contract_size,s.tick_size,s.margin_rate])?;
    }
    Ok(())
}
fn conn<'a>(
    state: &'a tauri::State<'_, Storage>,
) -> Result<std::sync::MutexGuard<'a, Connection>, String> {
    state
        .0
        .lock()
        .map_err(|_| "Storage lock is unavailable".into())
}

#[tauri::command]
fn get_account(state: tauri::State<'_, Storage>) -> Result<AccountDto, String> {
    let db = conn(&state)?;
    let balance: f64 = db
        .query_row("SELECT balance FROM accounts WHERE id=1", [], |r| r.get(0))
        .map_err(|e| e.to_string())?;
    let mut stmt=db.prepare("SELECT id,symbol,side,volume,entry,stop_loss,take_profit FROM positions WHERE account_id=1").map_err(|e|e.to_string())?;
    let positions = stmt
        .query_map([], |r| {
            Ok(Position {
                id: r.get::<_, i64>(0)? as u64,
                symbol: r.get(1)?,
                side: if r.get::<_, String>(2)? == "BUY" {
                    Side::Buy
                } else {
                    Side::Sell
                },
                volume: r.get(3)?,
                entry: r.get(4)?,
                stop_loss: r.get(5)?,
                take_profit: r.get(6)?,
                profit: 0.0,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    let marks = specs()
        .iter()
        .map(|s| {
            (
                s.symbol.clone(),
                match s.symbol.as_str() {
                    "EURUSD" => 1.0842,
                    "GBPUSD" => 1.2710,
                    "USDJPY" => 149.37,
                    "XAUUSD" => 2034.6,
                    "BTCUSD" => 67432.1,
                    _ => 5234.2,
                },
            )
        })
        .collect::<Vec<_>>();
    let a = account(balance, &positions, &marks, &specs());
    Ok(AccountDto {
        balance: a.balance,
        equity: a.equity,
        margin: a.margin,
        free_margin: a.free_margin,
    })
}
#[tauri::command]
fn get_positions(state: tauri::State<'_, Storage>) -> Result<Vec<PositionDto>, String> {
    let db = conn(&state)?;
    let mut stmt=db.prepare("SELECT id,symbol,side,volume,entry,stop_loss,take_profit FROM positions WHERE account_id=1 ORDER BY id DESC").map_err(|e|e.to_string())?;
    stmt.query_map([], |r| {
        Ok(PositionDto {
            id: r.get(0)?,
            symbol: r.get(1)?,
            side: r.get(2)?,
            volume: r.get(3)?,
            entry: r.get(4)?,
            stop_loss: r.get(5)?,
            take_profit: r.get(6)?,
            profit: 0.0,
        })
    })
    .map_err(|e| e.to_string())?
    .collect::<Result<Vec<_>, _>>()
    .map_err(|e| e.to_string())
}
#[tauri::command]
fn place_market_order(
    symbol: String,
    side: String,
    volume: f64,
    price: f64,
    stop_loss: Option<f64>,
    take_profit: Option<f64>,
    state: tauri::State<'_, Storage>,
) -> Result<i64, String> {
    let db = conn(&state)?;
    let spec = specs()
        .into_iter()
        .find(|s| s.symbol == symbol)
        .ok_or("Unknown symbol")?;
    let s = if side == "BUY" {
        Side::Buy
    } else if side == "SELL" {
        Side::Sell
    } else {
        return Err("Side must be BUY or SELL".into());
    };
    let balance: f64 = db
        .query_row("SELECT balance FROM accounts WHERE id=1", [], |r| r.get(0))
        .map_err(|e| e.to_string())?;
    let mut stmt = db
        .prepare("SELECT symbol,side,volume,entry FROM positions WHERE account_id=1")
        .map_err(|e| e.to_string())?;
    let current = stmt
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, f64>(2)?,
                r.get::<_, f64>(3)?,
            ))
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    drop(stmt);
    let marks = specs()
        .iter()
        .map(|s| {
            (
                s.symbol.clone(),
                match s.symbol.as_str() {
                    "EURUSD" => 1.0842,
                    "GBPUSD" => 1.2710,
                    "USDJPY" => 149.37,
                    "XAUUSD" => 2034.6,
                    "BTCUSD" => 67432.1,
                    _ => 5234.2,
                },
            )
        })
        .collect::<Vec<_>>();
    let mut floating = 0.0;
    let mut used_margin = 0.0;
    for (sym, side_text, vol, entry) in current {
        let mark = marks
            .iter()
            .find(|(s, _)| s == &sym)
            .map(|(_, m)| *m)
            .unwrap_or(entry);
        if let Some(sp) = specs().iter().find(|x| x.symbol == sym) {
            let direction = if side_text == "BUY" { 1.0 } else { -1.0 };
            let raw = (mark - entry) * direction * vol * sp.contract_size;
            floating += if sym.ends_with("JPY") {
                raw / mark
            } else {
                raw
            };
            let margin_price = if sym.starts_with("USD") { 1.0 } else { mark };
            used_margin += vol * sp.contract_size * margin_price * sp.margin_rate;
        }
    }
    validate_order(volume, price, &spec, balance + floating - used_margin)?;
    let side_text = if s == Side::Buy { "BUY" } else { "SELL" };
    db.execute("INSERT INTO orders(account_id,symbol,side,volume,order_type,status) VALUES(1,?1,?2,?3,'MARKET','FILLED')",params![symbol,side_text,volume]).map_err(|e|e.to_string())?;
    let order = db.last_insert_rowid();
    db.execute("INSERT INTO positions(account_id,order_id,symbol,side,volume,entry,stop_loss,take_profit) VALUES(1,?1,?2,?3,?4,?5,?6,?7)",params![order,symbol,side_text,volume,price,stop_loss,take_profit]).map_err(|e|e.to_string())?;
    let id = db.last_insert_rowid();
    db.execute("INSERT INTO deals(account_id,position_id,symbol,side,volume,price) VALUES(1,?1,?2,?3,?4,?5)",params![id,symbol,side_text,volume,price]).map_err(|e|e.to_string())?;
    Ok(id)
}
#[tauri::command]
fn close_position(id: i64, price: f64, state: tauri::State<'_, Storage>) -> Result<f64, String> {
    let mut db = conn(&state)?;
    let tx = db.transaction().map_err(|e| e.to_string())?;
    let (symbol, side, volume, entry): (String, String, f64, f64) = tx
        .query_row(
            "SELECT symbol,side,volume,entry FROM positions WHERE id=?1 AND account_id=1",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .map_err(|e| e.to_string())?;
    let spec = specs()
        .into_iter()
        .find(|s| s.symbol == symbol)
        .ok_or("Unknown symbol")?;
    let direction = if side == "BUY" { 1.0 } else { -1.0 };
    let raw_profit = (price - entry) * direction * volume * spec.contract_size;
    let profit = if symbol.ends_with("JPY") {
        raw_profit / price
    } else {
        raw_profit
    };
    tx.execute(
        "UPDATE accounts SET balance=balance+?1 WHERE id=1",
        [profit],
    )
    .map_err(|e| e.to_string())?;
    tx.execute("INSERT INTO deals(account_id,position_id,symbol,side,volume,price,profit) VALUES(1,?1,?2,?3,?4,?5,?6)",params![id,symbol,side,volume,price,profit]).map_err(|e|e.to_string())?;
    tx.execute("DELETE FROM positions WHERE id=?1", [id])
        .map_err(|e| e.to_string())?;
    tx.commit().map_err(|e| e.to_string())?;
    Ok(profit)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let db = Connection::open(dir.join("atlas-terminal.sqlite"))?;
            ensure_db(&db)?;
            app.manage(Storage(Mutex::new(db)));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_account,
            get_positions,
            place_market_order,
            close_position
        ])
        .run(tauri::generate_context!())
        .expect("error while running Atlas Virtual Terminal");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migration_creates_seeded_demo_account_and_is_idempotent() {
        let db = Connection::open_in_memory().unwrap();
        ensure_db(&db).unwrap();
        ensure_db(&db).unwrap();
        let (name, balance): (String, f64) = db
            .query_row("SELECT name,balance FROM accounts WHERE id=1", [], |row| {
                Ok((row.get(0)?, row.get(1)?))
            })
            .unwrap();
        let symbols: i64 = db
            .query_row("SELECT COUNT(*) FROM symbols", [], |row| row.get(0))
            .unwrap();
        assert_eq!(name, "Demo account");
        assert_eq!(balance, 10_000.0);
        assert_eq!(symbols, 6);
    }
}
