use ethers_providers::{Provider, Http};
use ethers_contract::abigen;
use ethers_core::types::{U256, Address};
use std::sync::Arc;

abigen!(
    IUniswapV2Router,
    r#"[
        function getAmountsOut(uint amountIn, address[] memory path) external view returns (uint[] memory amounts)
    ]"#
);

pub struct Dex {
    pub name: String,
    pub router: IUniswapV2Router<Provider<Http>>,
}

impl Dex {
    pub fn new(name: String, router_address: &str, provider: Arc<Provider<Http>>) -> Self {
        let addr: Address = router_address.parse().unwrap();
        let router = IUniswapV2Router::new(addr, provider.clone());
        Dex { name, router }
    }

    pub async fn get_price(
        &self,
        amount_in: U256,
        token_in: Address,
        token_out: Address,
    ) -> Option<U256> {
        let path = vec![token_in, token_out];
        match self.router.get_amounts_out(amount_in, path).call().await {
            Ok(amounts) => Some(amounts.last().unwrap().clone()),
            Err(_) => None,
        }
    }
}
