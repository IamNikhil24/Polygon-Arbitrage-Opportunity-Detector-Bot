use ethers_core::types::U256;


pub fn to_wei(amount: f64, decimals: u8) -> U256 {
    let factor = 10u128.pow(decimals as u32);
    U256::from((amount * factor as f64) as u128)
}
