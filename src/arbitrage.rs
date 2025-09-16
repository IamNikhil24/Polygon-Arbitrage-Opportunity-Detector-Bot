use ethers_core::types::U256;
use crate::config::Config;

pub struct ArbResult {
    pub profitable: bool,
    pub profit: f64,
    pub dex_buy: String,
    pub dex_sell: String,
}

pub fn check_arbitrage(
    price1: U256,
    price2: U256,
    cfg: &Config,
) -> ArbResult {
    let p1 = price1.as_u128() as f64 / 10f64.powi(cfg.decimals_token_out as i32);
    let p2 = price2.as_u128() as f64 / 10f64.powi(cfg.decimals_token_out as i32);

    let trade_size = cfg.trade_size_usdc;

    let buy1_sell2 = (p2 - p1) * trade_size / p1;
    let buy2_sell1 = (p1 - p2) * trade_size / p2;

    let mut profit = 0.0;
    let mut dex_buy = "".to_string();
    let mut dex_sell = "".to_string();

    if buy1_sell2 > cfg.min_profit_usdc {
        profit = buy1_sell2 - cfg.simulated_gas_usdc;
        dex_buy = cfg.dex1_name.clone();
        dex_sell = cfg.dex2_name.clone();
    } else if buy2_sell1 > cfg.min_profit_usdc {
        profit = buy2_sell1 - cfg.simulated_gas_usdc;
        dex_buy = cfg.dex2_name.clone();
        dex_sell = cfg.dex1_name.clone();
    }

    ArbResult {
        profitable: profit > cfg.min_profit_usdc,
        profit,
        dex_buy,
        dex_sell,
    }
}
