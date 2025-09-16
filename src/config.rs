use serde::Deserialize;
use std::fs;

#[derive(Debug, Deserialize)]
pub struct Config {
    pub rpc_url: String,
    pub token_in: String,
    pub token_out: String,
    pub dex1_name: String,
    pub dex1_router: String,
    pub dex2_name: String,
    pub dex2_router: String,
    pub trade_size_usdc: f64,
    pub min_profit_usdc: f64,
    pub simulated_gas_usdc: f64,
    pub poll_interval_seconds: u64,
    pub db_path: String,
    pub decimals_token_in: u8,
    pub decimals_token_out: u8,
}

impl Config {
    pub fn load() -> Self {
        let data = fs::read_to_string("config.toml")
            .expect("❌ Failed to read config.toml");
        toml::from_str(&data).expect("❌ Failed to parse config.toml")
    }
}
