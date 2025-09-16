Polygon Arbitrage Opportunity Detector Bot

Overview
A Rust bot that detects potential arbitrage opportunities on the Polygon network.
It fetches token pair prices (WETH/USDC) from QuickSwap and SushiSwap, calculates simulated profit, and logs opportunities to terminal and SQLite DB.

Run the Bot
Build and run:
cargo build --release
RUST_LOG=info cargo run --release

Output example
[INFO  polygon_arb_bot] No arbitrage found. Prices: QuickSwap=220257158205884377, SushiSwap=219556877420644572
[INFO  polygon_arb_bot] No arbitrage found. Prices: QuickSwap=220257158205884377, SushiSwap=219556877420644572

Configuration
Edit config.toml to set:
RPC URL
DEX router addresses
Token addresses
Trade size
Minimum profit threshold
