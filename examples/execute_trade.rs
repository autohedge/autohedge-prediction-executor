// Copyright 2025 AutoHedge Team
//
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

//! Example: Execute a trade on Polymarket

use alloy::primitives::U256;
use autohedge_prediction_executor::clients::PolymarketClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();

    // Create client with signer
    // In production, use environment variables or secure key management
    let rpc_url = std::env::var("POLYMARCHET_RPC_URL")
        .unwrap_or_else(|_| "https://eth.llamarpc.com".to_string());

    let private_key = std::env::var("PRIVATE_KEY").expect("Set PRIVATE_KEY environment variable");

    let client = PolymarketClient::with_signer(&rpc_url, &private_key)?;

    // Market ID to trade
    let market_id = std::env::var("MARKET_ID").expect("Set MARKET_ID environment variable");

    // Amount to trade (in USDC, 6 decimals)
    let amount = U256::from(100_000_000); // 100 USDC

    println!(
        "Executing trade: Buy 100 USDC of YES shares in market {}",
        market_id
    );

    // Execute buy order
    let tx_hash = client.buy_yes_shares(&market_id, amount, None).await?;

    println!("Transaction submitted: {:#x}", tx_hash);
    println!("Check status on Etherscan");

    Ok(())
}
