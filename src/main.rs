mod config;
mod dex;
mod arbitrage;
mod db;
mod utils;

use config::Config;
use dex::Dex;
use arbitrage::check_arbitrage;
use db::{init_db, log_opportunity};
use utils::to_wei;

use ethers_providers::{Provider, Http};
use ethers_core::types::Address;
use std::sync::Arc;
use tokio::time::{sleep, Duration};
use log::info;

#[tokio::main]
async fn main() {
    env_logger::init();
    let cfg = Config::load();

    let provider = Arc::new(Provider::<Http>::try_from(cfg.rpc_url.clone()).unwrap());

    let dex1 = Dex::new(cfg.dex1_name.clone(), &cfg.dex1_router, provider.clone());
    let dex2 = Dex::new(cfg.dex2_name.clone(), &cfg.dex2_router, provider.clone());

    let conn = init_db(&cfg.db_path);

    let token_in: Address = cfg.token_in.parse().unwrap();
    let token_out: Address = cfg.token_out.parse().unwrap();

    loop {
        let amount_in = to_wei(cfg.trade_size_usdc, cfg.decimals_token_in);

        let price1 = dex1.get_price(amount_in, token_in, token_out).await;
        let price2 = dex2.get_price(amount_in, token_in, token_out).await;

        if let (Some(p1), Some(p2)) = (price1, price2) {
            let res = check_arbitrage(p1, p2, &cfg);

            if res.profitable {
                info!("🚀 Arbitrage Opportunity! Buy on {} and sell on {}. Profit: {:.2} USDC",
                    res.dex_buy, res.dex_sell, res.profit);
                log_opportunity(&conn, &res);
            } else {
                info!("No arbitrage found. Prices: {}={}, {}={}", cfg.dex1_name, p1, cfg.dex2_name, p2);
            }
        } else {
            info!("⚠️ Failed to fetch prices");
        }

        sleep(Duration::from_secs(cfg.poll_interval_seconds)).await;
    }
}
