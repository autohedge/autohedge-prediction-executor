// Copyright 2025 AutoHedge Team
//
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

//! Client implementations for prediction market platforms

pub mod azuro;
pub mod polymarket;
pub mod zeitgeist;

pub use azuro::AzuroClient;
pub use polymarket::PolymarketClient;
pub use zeitgeist::ZeitgeistClient;
