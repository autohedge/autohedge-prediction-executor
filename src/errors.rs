// Copyright 2025 AutoHedge Team
//
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

//! Error types for prediction market execution

use alloy::primitives::TxHash;
use thiserror::Error;

/// Result type alias for executor operations
pub type ExecutorResult<T> = Result<T, ExecutorError>;

/// Main error type for prediction market executor
#[derive(Error, Debug)]
pub enum ExecutorError {
    /// Configuration error
    #[error("Configuration error: {0}")]
    Config(String),

    /// Network/RPC error
    #[error("Network error: {0}")]
    Network(String),

    /// Transaction error
    #[error("Transaction error: {0}")]
    Transaction(String),

    /// Market not found
    #[error("Market not found: {market_id}")]
    MarketNotFound {
        /// The market ID that was not found
        market_id: String,
    },

    /// Market is closed/inactive
    #[error("Market is not active: {market_id}")]
    MarketInactive {
        /// The market ID that is inactive
        market_id: String,
    },

    /// Insufficient liquidity
    #[error("Insufficient liquidity in market: {market_id}. Required: {required}, Available: {available}")]
    InsufficientLiquidity {
        /// The market ID with insufficient liquidity
        market_id: String,
        /// Required amount for the trade
        required: String,
        /// Available amount in the market
        available: String,
    },

    /// Insufficient balance
    #[error("Insufficient balance. Required: {required}, Available: {available}")]
    InsufficientBalance {
        /// Required balance for the transaction
        required: String,
        /// Available balance in the wallet
        available: String,
    },

    /// Invalid order parameters
    #[error("Invalid order parameters: {0}")]
    InvalidOrder(String),

    /// Slippage exceeded
    #[error("Slippage exceeded. Expected: {expected_min}-{expected_max}, Got: {actual}")]
    SlippageExceeded {
        /// Expected minimum price
        expected_min: f64,
        /// Expected maximum price
        expected_max: f64,
        /// Actual price received
        actual: f64,
    },

    /// Transaction failed
    #[error("Transaction failed: {hash}")]
    TransactionFailed {
        /// Transaction hash
        hash: TxHash,
        /// Reason for failure
        reason: String,
    },

    /// Transaction out of gas
    #[error("Transaction out of gas. Hash: {hash}, Gas used: {gas_used}")]
    OutOfGas {
        /// Transaction hash
        hash: TxHash,
        /// Gas units consumed
        gas_used: u64,
    },

    /// Transaction reverted
    #[error("Transaction reverted: {0}")]
    Revert(String),

    /// Gas estimation failed
    #[error("Gas estimation failed: {0}")]
    GasEstimation(String),

    /// Signing error
    #[error("Signing error: {0}")]
    Signing(String),

    /// Nonce mismatch
    #[error("Nonce mismatch. Expected: {expected}, Got: {got}")]
    NonceMismatch {
        /// Expected nonce value
        expected: u64,
        /// Actual nonce value received
        got: u64,
    },

    /// Rate limit exceeded
    #[error("Rate limit exceeded. Retry after: {retry_after_secs}s")]
    RateLimit {
        /// Seconds to wait before retrying
        retry_after_secs: u64,
    },

    /// Circuit breaker is open
    #[error("Circuit breaker is open. Too many failures. Retry after: {retry_after_secs}s")]
    CircuitBreakerOpen {
        /// Seconds to wait before retrying
        retry_after_secs: u64,
    },

    /// Timeout
    #[error("Operation timed out after: {timeout_secs}s")]
    Timeout {
        /// Timeout duration in seconds
        timeout_secs: u64,
    },

    /// API error (external services)
    #[error("API error: {service} - {message}")]
    Api {
        /// External service name
        service: String,
        /// Error message
        message: String,
    },

    /// Serialization/deserialization error
    #[error("Serialization error: {0}")]
    Serialization(String),

    /// Invalid response from server
    #[error("Invalid response: {0}")]
    InvalidResponse(String),

    /// Authentication error
    #[error("Authentication failed: {0}")]
    Authentication(String),

    /// Position not found
    #[error("Position not found for market: {market_id}, wallet: {wallet}")]
    PositionNotFound {
        /// Market ID
        market_id: String,
        /// Wallet address
        wallet: String,
    },

    /// Invalid market outcome
    #[error("Invalid outcome index: {index} for market: {market_id}")]
    InvalidOutcome {
        /// Market ID
        market_id: String,
        /// Invalid outcome index
        index: u8,
    },

    /// Chain not supported
    #[error("Chain not supported: {chain_id}")]
    UnsupportedChain {
        /// Unsupported chain ID
        chain_id: u64,
    },

    /// Token not found
    #[error("Token not found: {address}")]
    TokenNotFound {
        /// Token address
        address: String,
    },

    /// Allowance insufficient
    #[error("Insufficient allowance. Required: {required}, Approved: {approved}")]
    InsufficientAllowance {
        /// Required allowance
        required: String,
        /// Currently approved amount
        approved: String,
    },

    /// Order queue full
    #[error("Order queue is full. Max size: {max_size}")]
    QueueFull {
        /// Maximum queue size
        max_size: usize,
    },

    /// Order already exists
    #[error("Order already exists: {order_id}")]
    OrderExists {
        /// Existing order ID
        order_id: String,
    },

    /// Generic error wrapper
    #[error("Error: {0}")]
    Other(String),
}

impl ExecutorError {
    /// Check if error is retryable
    pub fn is_retryable(&self) -> bool {
        matches!(
            self,
            Self::Network(_)
                | Self::RateLimit { .. }
                | Self::Timeout { .. }
                | Self::Api { .. }
                | Self::CircuitBreakerOpen { .. }
        )
    }

    /// Get suggested retry delay in seconds
    pub fn retry_delay_secs(&self) -> Option<u64> {
        match self {
            Self::RateLimit { retry_after_secs }
            | Self::CircuitBreakerOpen { retry_after_secs } => Some(*retry_after_secs),
            Self::Timeout { .. } => Some(5),
            Self::Network(_) => Some(2),
            _ => None,
        }
    }
}

impl From<serde_json::Error> for ExecutorError {
    fn from(err: serde_json::Error) -> Self {
        ExecutorError::Serialization(err.to_string())
    }
}

impl From<reqwest::Error> for ExecutorError {
    fn from(err: reqwest::Error) -> Self {
        if err.is_timeout() {
            ExecutorError::Timeout { timeout_secs: 30 }
        } else {
            ExecutorError::Network(err.to_string())
        }
    }
}

impl From<alloy::hex::FromHexError> for ExecutorError {
    fn from(err: alloy::hex::FromHexError) -> Self {
        ExecutorError::Config(format!("Hex decode error: {err}"))
    }
}
