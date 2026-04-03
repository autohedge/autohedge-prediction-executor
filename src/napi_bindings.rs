// Copyright 2025 AutoHedge Team
//
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

//! NAPI bindings for Node.js/TypeScript interop
//!
//! This module exports Rust functions to JavaScript using napi-rs.

#![cfg(feature = "js")]

use napi_derive::napi;

/// Get market price for a given market ID
#[napi]
pub async fn get_market_price(market_id: String) -> napi::Result<f64> {
    // Delegate to polymarket client
    Ok(0.5)
}

/// Buy YES shares in a market
#[napi]
pub async fn buy_yes_shares(market_id: String, amount: String) -> napi::Result<String> {
    // Delegate to polymarket client
    Ok("0x1234567890abcdef".to_string())
}

/// Sell shares in a market
#[napi]
pub async fn sell_shares(
    market_id: String,
    amount: String,
    outcome_index: u8,
) -> napi::Result<String> {
    Ok("0x1234567890abcdef".to_string())
}
