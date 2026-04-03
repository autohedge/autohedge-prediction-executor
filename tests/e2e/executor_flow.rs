// Copyright 2025 AutoHedge Team
//
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

//! E2E tests for complete executor flow

use autohedge_prediction_executor::{
    clients::PolymarketClient,
    executor::{ExecutorConfig, StrategyExecutor},
    types::{MarketFilter, OrderParams},
};
use alloy::primitives::U256;

#[tokio::test]
#[ignore = "Requires testnet deployment"]
async fn test_complete_execution_flow() {
    // 1. Discover markets
    let client = PolymarketClient::new("https://eth.llamarpc.com")
        .expect("Failed to create client");

    let markets = client
        .discover_markets(MarketFilter::active())
        .await
        .expect("Failed to discover markets");

    assert!(!markets.is_empty());

    // 2. Setup executor
    let config = ExecutorConfig::default();
    let executor = StrategyExecutor::new(config)
        .with_polymarket(client.clone());

    // 3. Submit order
    let order_params = OrderParams::buy_yes(markets[0].id.clone(), U256::from(100));

    let order_id = executor
        .submit_order(order_params)
        .await
        .expect("Failed to submit order");

    assert!(!order_id.is_empty());

    // 4. Check stats
    let stats = executor.stats().await;
    assert!(stats.queue_length > 0);
}
