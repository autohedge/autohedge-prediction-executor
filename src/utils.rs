// Copyright 2025 AutoHedge Team
//
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

//! Utility functions for prediction market execution

use alloy::primitives::{Address, U256};
use time::OffsetDateTime;

/// Convert price to mantissa (for contract interactions)
pub fn price_to_mantissa(price: f64, decimals: u8) -> U256 {
    let multiplier = 10_f64.powi(i32::from(decimals));
    let mantissa = (price * multiplier) as u128;
    U256::from(mantissa)
}

/// Convert mantissa to price
pub fn mantissa_to_price(mantissa: U256, decimals: u8) -> f64 {
    let divisor = 10_f64.powi(i32::from(decimals));
    mantissa.to::<u128>() as f64 / divisor
}

/// Calculate minimum received amount with slippage
pub fn apply_slippage(amount: U256, slippage_bps: u64, is_output: bool) -> U256 {
    let slippage_factor = U256::from(10_000 - slippage_bps);
    let base = U256::from(10_000);

    if is_output {
        // For output: reduce the amount
        amount * slippage_factor / base
    } else {
        // For input: increase the amount
        amount * base / slippage_factor
    }
}

/// Validate address checksum
pub fn is_valid_checksum_address(address: &str) -> bool {
    address.parse::<Address>().is_ok()
}

/// Format timestamp to ISO 8601
pub fn format_timestamp(ts: OffsetDateTime) -> String {
    ts.format(&time::format_description::well_known::Iso8601::DEFAULT)
        .unwrap_or_else(|_| ts.to_string())
}

/// Calculate deadline timestamp
pub fn calculate_deadline(secs_from_now: u64) -> u64 {
    let now = OffsetDateTime::now_utc();
    (now + time::Duration::seconds(secs_from_now as i64)).unix_timestamp() as u64
}

/// Parse human-readable amount to U256
pub fn parse_amount(amount: &str, decimals: u8) -> Option<U256> {
    let parsed: f64 = amount.trim().parse().ok()?;
    if parsed < 0.0 {
        return None;
    }

    let mantissa = price_to_mantissa(parsed, decimals);
    Some(mantissa)
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloy::primitives::U256;

    #[test]
    fn test_price_to_mantissa() {
        assert_eq!(
            price_to_mantissa(0.5, 18),
            U256::from(500_000_000_000_000_000_u128)
        );
        assert_eq!(
            price_to_mantissa(1.0, 18),
            U256::from(1_000_000_000_000_000_000_u128)
        );
    }

    #[test]
    fn test_mantissa_to_price() {
        assert_eq!(
            mantissa_to_price(U256::from(500_000_000_000_000_000_u128), 18),
            0.5
        );
    }

    #[test]
    fn test_apply_slippage() {
        let amount = U256::from(1000);
        // 1% slippage (100 bps) on output
        let with_slippage = apply_slippage(amount, 100, true);
        assert_eq!(with_slippage, U256::from(990));
    }

    #[test]
    fn test_parse_amount() {
        assert_eq!(
            parse_amount("1.5", 18),
            Some(U256::from(1_500_000_000_000_000_000_u128))
        );
        assert_eq!(parse_amount("-1", 18), None);
        assert_eq!(parse_amount("invalid", 18), None);
    }

    #[test]
    fn test_calculate_deadline() {
        let deadline = calculate_deadline(60);
        let now = OffsetDateTime::now_utc().unix_timestamp() as u64;
        assert!(deadline > now);
        assert!(deadline <= now + 61); // Allow 1s tolerance
    }
}
