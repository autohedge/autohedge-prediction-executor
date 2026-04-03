// Copyright 2025 AutoHedge Team
//
// Licensed under the MIT License
// SPDX-License-Identifier: MIT
//
// WARNING: This software has NOT been audited.
// DO NOT use with real funds on mainnet.
// See <https://github.com/autohedge/prediction-executor/security>

//! # AutoHedge Prediction Executor
//!
//! **⚠️ SECURITY NOTICE: NOT AUDITED - USE AT YOUR OWN RISK**
//!
//! Execution library for prediction markets including:
//! - Polymarket (CTF on Ethereum)
//! - Zeitgeist (Polkadot/Substrate)
//! - Azuro (EMV on Polygon/Arbitrum)
//!
//! ## Features
//!
//! - Market discovery and filtering
//! - Order placement (buy/sell shares)
//! - Position tracking
//! - Payout claiming
//! - Gas optimization and batch execution
//!
//! ## Example
//!
//! ```no_run
//! use autohedge_prediction_executor::{PolymarketClient, MarketFilter};
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let client = PolymarketClient::new("https://rpc.example.com")?;
//!
//!     let markets = client.discover_markets(MarketFilter::active()).await?;
//!
//!     for market in markets {
//!         println!("Market: {} - YES Price: {}", market.title, market.yes_price);
//!     }
//!
//!     Ok(())
//! }
//! ```

#![warn(missing_docs)]
#![warn(clippy::all)]
#![warn(clippy::pedantic)]
#![allow(clippy::module_name_repetitions)]

pub mod clients;
pub mod errors;
pub mod executor;
pub mod types;
pub mod utils;

// Re-export commonly used types
pub use clients::{AzuroClient, PolymarketClient, ZeitgeistClient};
pub use errors::{ExecutorError, ExecutorResult};
pub use executor::{Order, OrderQueue, OrderStatus, StrategyExecutor};
pub use types::{
    AzuroMarket, Market, MarketCategory, MarketFilter, MarketOutcome, MarketStatus, OrderSide,
    PolymarketMarket, Position, Transaction, ZeitgeistMarket,
};

#[cfg(feature = "js")]
pub mod napi_bindings;

#[cfg(feature = "wasm")]
pub mod wasm_bindings;
