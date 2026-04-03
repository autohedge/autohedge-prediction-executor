// Copyright 2025 AutoHedge Team
//
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

//! Core data types for prediction market execution

use alloy::primitives::{Address, Bytes, FixedBytes, TxHash, U256};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

/// Universal market identifier
pub type MarketId = String;

/// User wallet address
pub type WalletAddress = Address;

/// Unique order identifier
pub type OrderId = String;

/// Represents a prediction market from any supported platform
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Market {
    /// Polymarket (CTF on Ethereum/Polygon)
    Polymarket(PolymarketMarket),
    /// Zeitgeist (Polkadot/Substrate)
    Zeitgeist(ZeitgeistMarket),
    /// Azuro (Gnosis Protocol on Polygon/Arbitrum)
    Azuro(AzuroMarket),
}

impl Market {
    /// Get the market ID
    pub fn id(&self) -> &MarketId {
        match self {
            Market::Polymarket(m) => &m.id,
            Market::Zeitgeist(m) => &m.id,
            Market::Azuro(m) => &m.id,
        }
    }

    /// Get the market title
    pub fn title(&self) -> &str {
        match self {
            Market::Polymarket(m) => &m.title,
            Market::Zeitgeist(m) => &m.title,
            Market::Azuro(m) => &m.title,
        }
    }

    /// Check if market is active and accepting orders
    pub fn is_active(&self) -> bool {
        match self {
            Market::Polymarket(m) => m.status == MarketStatus::Active,
            Market::Zeitgeist(m) => m.status == MarketStatus::Active,
            Market::Azuro(m) => m.status == MarketStatus::Active,
        }
    }

    /// Get current price for YES outcome (0.0 to 1.0)
    pub fn current_price(&self) -> f64 {
        match self {
            Market::Polymarket(m) => m.yes_price,
            Market::Zeitgeist(m) => m.outcomes.first().map(|o| o.price).unwrap_or(0.5),
            Market::Azuro(m) => m.yes_price,
        }
    }
}

/// Polymarket market data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolymarketMarket {
    /// Unique market identifier
    pub id: MarketId,
    /// Market title/question
    pub title: String,
    /// Market description
    pub description: String,
    /// CTF token address
    pub ctf_token: Address,
    /// Market categories
    pub categories: Vec<MarketCategory>,
    /// Current YES price (0-1)
    pub yes_price: f64,
    /// Current NO price (0-1)
    pub no_price: f64,
    /// 24h volume
    pub volume_24h: U256,
    /// Liquidity depth
    pub liquidity: U256,
    /// Market end timestamp
    pub ends_at: Option<OffsetDateTime>,
    /// Current market status
    pub status: MarketStatus,
    /// Minimum order size
    pub min_order_size: U256,
    /// Outcome tokens (YES/NO)
    pub outcomes: Vec<MarketOutcome>,
}

/// Zeitgeist market data (Polkadot/Substrate)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZeitgeistMarket {
    /// Unique market identifier
    pub id: MarketId,
    /// Market title
    pub title: String,
    /// Market description
    pub description: String,
    /// Market categories
    pub categories: Vec<MarketCategory>,
    /// Possible outcomes
    pub outcomes: Vec<MarketOutcome>,
    /// Market type (scalar, categorical, etc.)
    pub market_type: String,
    /// Current market status
    pub status: MarketStatus,
    /// Market end timestamp
    pub ends_at: Option<OffsetDateTime>,
    /// Settlement timestamp
    pub resolves_at: Option<OffsetDateTime>,
    /// Bonds required for trading
    pub bond: U256,
    /// Slash rate
    pub slash: Option<FixedBytes<32>>,
}

/// Azuro market data (Gnosis Protocol)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AzuroMarket {
    /// Unique market identifier
    pub id: MarketId,
    /// Market title
    pub title: String,
    /// Market description
    pub description: String,
    /// Core contract address
    pub core_contract: Address,
    /// Market categories
    pub categories: Vec<MarketCategory>,
    /// Current YES price (0-1)
    pub yes_price: f64,
    /// Current NO price (0-1)
    pub no_price: f64,
    /// Liquidity pool address
    pub pool_address: Address,
    /// Condition ID
    pub condition_id: FixedBytes<32>,
    /// Market end timestamp
    pub ends_at: Option<OffsetDateTime>,
    /// Current market status
    pub status: MarketStatus,
    /// Minimum order size
    pub min_order_size: U256,
    /// Outcome slots
    pub outcome_slot_count: u8,
}

/// Market outcome representation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketOutcome {
    /// Outcome name
    pub name: String,
    /// Current price (0-1)
    pub price: f64,
    /// Outcome index/id
    pub index: u8,
    /// Token address for this outcome
    pub token_address: Option<Address>,
}

/// Market status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MarketStatus {
    /// Market is open for trading
    Active,
    /// Market is closed but not yet resolved
    Closed,
    /// Market has been resolved
    Resolved,
    /// Market has been paused
    Paused,
    /// Market is pending activation
    Pending,
}

/// Market category/tags
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum MarketCategory {
    /// Politics and elections
    Politics,
    /// Sports betting
    Sports,
    /// Cryptocurrency and blockchain
    Crypto,
    /// Economics and finance
    Economics,
    /// Geopolitical events
    Geopolitics,
    /// Entertainment and pop culture
    Entertainment,
    /// Technology and innovation
    Technology,
    /// Science and research
    Science,
    /// Other custom category
    Other(String),
}

/// Filter for market discovery
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketFilter {
    /// Filter by categories
    pub categories: Option<Vec<MarketCategory>>,
    /// Filter by status
    pub status: Option<MarketStatus>,
    /// Filter by minimum liquidity
    pub min_liquidity: Option<U256>,
    /// Filter by minimum volume
    pub min_volume_24h: Option<U256>,
    /// Filter by ending before timestamp
    pub ends_before: Option<OffsetDateTime>,
    /// Filter by ending after timestamp
    pub ends_after: Option<OffsetDateTime>,
    /// Search query for title/description
    pub search_query: Option<String>,
    /// Maximum results to return
    pub limit: Option<usize>,
}

impl MarketFilter {
    /// Create a filter for active markets only
    pub fn active() -> Self {
        Self {
            status: Some(MarketStatus::Active),
            ..Default::default()
        }
    }

    /// Create a filter for specific category
    pub fn category(category: MarketCategory) -> Self {
        Self {
            categories: Some(vec![category]),
            ..Default::default()
        }
    }
}

/// Order side (buy/sell)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OrderSide {
    /// Buy shares (long)
    Buy,
    /// Sell shares (short)
    Sell,
}

/// User position in a market
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Position {
    /// Market ID
    pub market_id: MarketId,
    /// Wallet address
    pub wallet: WalletAddress,
    /// Outcome index held
    pub outcome_index: u8,
    /// Number of shares owned
    pub shares: U256,
    /// Average entry price
    pub avg_entry_price: f64,
    /// Unrealized PnL
    pub unrealized_pnl: i128,
    /// Realized PnL
    pub realized_pnl: i128,
    /// Timestamp position was opened
    pub opened_at: OffsetDateTime,
    /// Last update timestamp
    pub updated_at: OffsetDateTime,
}

/// Transaction data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
    /// Transaction hash
    pub hash: TxHash,
    /// From address
    pub from: Address,
    /// To address
    pub to: Address,
    /// Value sent
    pub value: U256,
    /// Gas limit
    pub gas_limit: u64,
    /// Gas price
    pub gas_price: Option<U256>,
    /// Input data
    pub input: Bytes,
    /// Transaction nonce
    pub nonce: u64,
    /// Block number
    pub block_number: Option<u64>,
    /// Transaction status
    pub status: TransactionStatus,
    /// Timestamp
    pub timestamp: Option<OffsetDateTime>,
}

/// Transaction status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TransactionStatus {
    /// Transaction is pending
    Pending,
    /// Transaction confirmed
    Confirmed,
    /// Transaction failed
    Failed,
    /// Transaction replaced
    Replaced,
}

/// Slippage tolerance configuration
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct SlippageConfig {
    /// Slippage tolerance in basis points (100 = 1%)
    pub basis_points: u64,
}

impl Default for SlippageConfig {
    fn default() -> Self {
        Self::from_percent(0.01)
    }
}

impl SlippageConfig {
    /// Create new slippage config with percentage (e.g., 0.01 = 1%)
    pub fn from_percent(percent: f64) -> Self {
        Self {
            basis_points: (percent * 10_000.0) as u64,
        }
    }

    /// Get slippage as decimal (0-1)
    pub fn as_decimal(&self) -> f64 {
        self.basis_points as f64 / 10_000.0
    }

    /// Default 1% slippage
    pub fn default() -> Self {
        Self::from_percent(0.01)
    }

    /// Conservative 0.5% slippage
    pub fn conservative() -> Self {
        Self::from_percent(0.005)
    }

    /// Aggressive 3% slippage
    pub fn aggressive() -> Self {
        Self::from_percent(0.03)
    }
}

/// Order parameters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderParams {
    /// Market ID
    pub market_id: MarketId,
    /// Order side
    pub side: OrderSide,
    /// Amount to trade (in collateral)
    pub amount: U256,
    /// Outcome index (for multi-outcome markets)
    pub outcome_index: Option<u8>,
    /// Price limit (for limit orders)
    pub price_limit: Option<f64>,
    /// Slippage tolerance
    pub slippage: SlippageConfig,
    /// Expiration timestamp
    pub expires_at: Option<OffsetDateTime>,
}

impl OrderParams {
    /// Create new buy order for YES outcome
    pub fn buy_yes(market_id: MarketId, amount: U256) -> Self {
        Self {
            market_id,
            side: OrderSide::Buy,
            amount,
            outcome_index: Some(0),
            price_limit: None,
            slippage: SlippageConfig::default(),
            expires_at: None,
        }
    }

    /// Create new sell order for YES outcome
    pub fn sell_yes(market_id: MarketId, amount: U256) -> Self {
        Self {
            market_id,
            side: OrderSide::Sell,
            amount,
            outcome_index: Some(0),
            price_limit: None,
            slippage: SlippageConfig::default(),
            expires_at: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_market_status_display() {
        assert_eq!(MarketStatus::Active, MarketStatus::Active);
        assert_eq!(MarketStatus::Closed, MarketStatus::Closed);
        assert_eq!(MarketStatus::Resolved, MarketStatus::Resolved);
    }

    #[test]
    fn test_slippage_config_default() {
        let config = SlippageConfig::default();
        assert_eq!(config.basis_points, 100); // 1%
        assert_eq!(config.as_decimal(), 0.01);
    }

    #[test]
    fn test_slippage_config_from_percent() {
        let config = SlippageConfig::from_percent(0.02);
        assert_eq!(config.basis_points, 200); // 2%
        assert_eq!(config.as_decimal(), 0.02);
    }

    #[test]
    fn test_slippage_config_conservative() {
        let config = SlippageConfig::conservative();
        assert_eq!(config.basis_points, 50); // 0.5%
        assert_eq!(config.as_decimal(), 0.005);
    }

    #[test]
    fn test_slippage_config_aggressive() {
        let config = SlippageConfig::aggressive();
        assert_eq!(config.basis_points, 300); // 3%
        assert_eq!(config.as_decimal(), 0.03);
    }

    #[test]
    fn test_market_filter_active() {
        let filter = MarketFilter::active();
        assert_eq!(filter.status, Some(MarketStatus::Active));
        assert!(filter.categories.is_none());
        assert!(filter.search_query.is_none());
    }

    #[test]
    fn test_market_filter_category() {
        let filter = MarketFilter::category(MarketCategory::Crypto);
        assert_eq!(filter.categories, Some(vec![MarketCategory::Crypto]));
    }

    #[test]
    fn test_order_params_buy_yes() {
        let params = OrderParams::buy_yes("market_1".to_string(), U256::from(100));
        assert_eq!(params.market_id, "market_1");
        assert_eq!(params.side, OrderSide::Buy);
        assert_eq!(params.amount, U256::from(100));
        assert_eq!(params.outcome_index, Some(0));
        assert!(params.price_limit.is_none());
    }

    #[test]
    fn test_order_params_sell_yes() {
        let params = OrderParams::sell_yes("market_1".to_string(), U256::from(100));
        assert_eq!(params.market_id, "market_1");
        assert_eq!(params.side, OrderSide::Sell);
        assert_eq!(params.amount, U256::from(100));
        assert_eq!(params.outcome_index, Some(0));
    }

    #[test]
    fn test_order_side_equality() {
        assert_eq!(OrderSide::Buy, OrderSide::Buy);
        assert_eq!(OrderSide::Sell, OrderSide::Sell);
        assert_ne!(OrderSide::Buy, OrderSide::Sell);
    }

    #[test]
    fn test_market_category_variants() {
        let _politics = MarketCategory::Politics;
        let _sports = MarketCategory::Sports;
        let _crypto = MarketCategory::Crypto;
        let _custom = MarketCategory::Other("custom".to_string());
    }
}
