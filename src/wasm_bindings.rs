// Copyright 2025 AutoHedge Team
//
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

//! WASM bindings for browser/edge runtime

#![cfg(feature = "wasm")]

use wasm_bindgen::prelude::*;

/// Initialize the executor
#[wasm_bindgen]
pub fn init() {
    console_error_panic_hook::set_once();
}

/// Calculate hedge coefficient
#[wasm_bindgen]
pub fn calculate_hedge(position_value: f64, volatility: f64) -> f64 {
    position_value * volatility * 0.5
}
