// Copyright 2025 AutoHedge Team
//
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

//! Integration tests for Polymarket client

use autohedge_prediction_executor::clients::PolymarketClient;
use autohedge_prediction_executor::types::MarketFilter;

#[tokio::test]
#[ignore = "Requires RPC connection"]
async fn test_discover_markets() {
    let client = PolymarketClient::new("https://eth.llamarpc.com")
        .expect("Failed to create client");

    let filter = MarketFilter::active();
    let markets = client.discover_markets(filter).await.expect("Failed to discover markets");

    assert!(!markets.is_empty());
    println!("Found {} markets", markets.len());
}

#[tokio::test]
#[ignore = "Requires RPC connection"]
async fn test_get_specific_market() {
    let client = PolymarketClient::new("https://eth.llamarpc.com")
        .expect("Failed to create client");

    // This would use a real market ID in production
    let market_id = "example_market_id";

    let result = client.get_market(market_id).await;

    // We expect this to fail with an invalid ID
    assert!(result.is_err());
}
