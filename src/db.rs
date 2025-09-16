use rusqlite::{params, Connection};
use crate::arbitrage::ArbResult;

pub fn init_db(path: &str) -> Connection {
    let conn = Connection::open(path).expect("❌ Failed to open SQLite DB");
    conn.execute(
        "CREATE TABLE IF NOT EXISTS opportunities (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            timestamp DATETIME DEFAULT CURRENT_TIMESTAMP,
            dex_buy TEXT,
            dex_sell TEXT,
            profit REAL
        )",
        [],
    ).unwrap();
    conn
}

pub fn log_opportunity(conn: &Connection, res: &ArbResult) {
    conn.execute(
        "INSERT INTO opportunities (dex_buy, dex_sell, profit) VALUES (?1, ?2, ?3)",
        params![res.dex_buy, res.dex_sell, res.profit],
    ).unwrap();
}
