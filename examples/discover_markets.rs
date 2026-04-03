// Copyright 2025 AutoHedge Team
//
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

//! Example: Discover and list Polymarket markets

use autohedge_prediction_executor::clients::PolymarketClient;
use autohedge_prediction_executor::types::MarketFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging
    tracing_subscriber::fmt::init();

    // Create client
    let client = PolymarketClient::new("https://eth.llamarpc.com")?;

    // Discover active markets
    let filter = MarketFilter {
        status: Some(autohedge_prediction_executor::types::MarketStatus::Active),
        limit: Some(20),
        ..Default::default()
    };

    let markets = client.discover_markets(filter).await?;

    println!("Found {} active markets:\n", markets.len());

    for market in markets {
        println!("┌─────────────────────────────────────────────────────┐");
        println!("│ ID: {}", market.id);
        println!("│ Title: {}", market.title);
        println!(
            "│ YES Price: {:.2}% | NO Price: {:.2}%",
            market.yes_price * 100.0,
            market.no_price * 100.0
        );
        println!(
            "│ Volume: {:.2} | Liquidity: {:.2}",
            market.volume_24h.to::<u128>() as f64 / 1e18,
            market.liquidity.to::<u128>() as f64 / 1e18
        );
        if let Some(ends) = market.ends_at {
            println!("│ Ends: {}", ends);
        }
        println!("└─────────────────────────────────────────────────────┘");
    }

    Ok(())
}
