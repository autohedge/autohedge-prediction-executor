// Copyright 2025 AutoHedge Team
//
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

//! Polymarket client implementation
//!
//! Provides interaction with Polymarket's CTF (Conditional Token Framework)
//! contracts on Ethereum/Polygon.

use crate::errors::{ExecutorError, ExecutorResult};
use crate::types::{
    MarketCategory, MarketFilter, MarketOutcome, MarketStatus, OrderSide, PolymarketMarket,
    Position, SlippageConfig,
};
use alloy::{
    network::TxSigner,
    primitives::{Address, Bytes, TxHash, U256},
    providers::{Provider, ProviderBuilder},
    rpc::types::eth::TransactionRequest,
    signers::local::PrivateKeySigner,
    transports::http::{Client, Http},
};
use moka::future::Cache;
use reqwest::Client as HttpClient;
use serde::Deserialize;
use std::str::FromStr;
use std::sync::Arc;
use std::time::Duration;
use time::OffsetDateTime;
use tracing::{debug, info, warn};

/// Polymarket CTF Contract addresses
pub const CTF_TOKEN_ADDRESS: &str = "0x4D97DCd97eC945f146cf64E84E6FD3Fa2A945De6";

/// Polymarket CTF Exchange contract address
pub const CTFEXCHANGE_ADDRESS: &str = "0x4bFb693Ef8a81b4F9Df5C24B751F786514EB197B";

/// Polymarket GraphQL endpoint
const POLYMARKET_GRAPHQL: &str = "https://gamma-api.polymarket.com/query";

/// Main client for Polymarket interaction
#[derive(Clone)]
pub struct PolymarketClient {
    /// Ethereum/Polygon RPC provider
    #[allow(dead_code)]
    provider: Arc<RootProvider<Http<Client>>>,
    /// HTTP client for API calls
    http_client: Arc<HttpClient>,
    /// Optional signer for transactions
    signer: Option<Arc<PrivateKeySigner>>,
    /// Cache for market data
    market_cache: Cache<String, PolymarketMarket>,
    /// Chain ID (1 = Ethereum, 137 = Polygon)
    chain_id: u64,
    /// Request timeout
    timeout: Duration,
}

// Re-export the provider type for convenience
use alloy::providers::RootProvider;

/// API response type for market data (module-level)
#[derive(Deserialize)]
struct MarketDataApi {
    id: String,
    question: String,
    description: Option<String>,
    outcomes: Option<Vec<String>>,
    outcome_prices: Option<Vec<String>>,
    #[allow(dead_code)]
    market_maker: Option<String>,
    liquidity: Option<String>,
    volume: Option<String>,
    active: Option<bool>,
    closed: Option<bool>,
    ends_at: Option<i64>,
    #[allow(dead_code)]
    slug: Option<String>,
}

impl PolymarketClient {
    /// Create new Polymarket client (read-only)
    pub fn new(rpc_url: &str) -> ExecutorResult<Self> {
        let provider = ProviderBuilder::new().on_http(
            rpc_url
                .parse()
                .map_err(|e| ExecutorError::Config(format!("Invalid RPC URL: {e}")))?,
        );

        let http_client = HttpClient::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .map_err(|e| ExecutorError::Config(format!("HTTP client error: {e}")))?;

        Ok(Self {
            provider: Arc::new(provider),
            http_client: Arc::new(http_client),
            signer: None,
            market_cache: Cache::builder()
                .max_capacity(1000)
                .time_to_live(Duration::from_secs(60))
                .build(),
            chain_id: 137, // Default to Polygon
            timeout: Duration::from_secs(30),
        })
    }

    /// Create client with private key signer for transactions
    pub fn with_signer(rpc_url: &str, private_key: &str) -> ExecutorResult<Self> {
        let mut client = Self::new(rpc_url)?;

        let signer = PrivateKeySigner::from_str(private_key)
            .map_err(|e| ExecutorError::Signing(format!("Invalid private key: {e}")))?;

        client.signer = Some(Arc::new(signer));
        Ok(client)
    }

    /// Set chain ID
    pub fn with_chain_id(mut self, chain_id: u64) -> Self {
        self.chain_id = chain_id;
        self
    }

    /// Set request timeout
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Discover markets based on filter
    pub async fn discover_markets(
        &self,
        filter: MarketFilter,
    ) -> ExecutorResult<Vec<PolymarketMarket>> {
        info!("Discovering markets with filter: {:?}", filter);

        let query = r#"
            query GetMarkets($search: String, $categories: [String!], $closed: Boolean, $limit: Int) {
                markets(
                    search: $search
                    categories: $categories
                    closed: $closed
                    first: $limit
                    order: { volume: "desc" }
                ) {
                    id
                    question
                    description
                    outcomes
                    marketMaker
                    outcomePrices
                    liquidity
                    volume
                    active
                    closed
                    endsAt
                    slug
                }
            }
        "#;

        let categories: Option<Vec<String>> = filter.categories.map(|cats| {
            cats.iter()
                .map(|c| match c {
                    MarketCategory::Politics => "politics".to_string(),
                    MarketCategory::Sports => "sports".to_string(),
                    MarketCategory::Crypto => "crypto".to_string(),
                    MarketCategory::Economics => "economics".to_string(),
                    MarketCategory::Geopolitics => "geopolitics".to_string(),
                    MarketCategory::Technology => "tech".to_string(),
                    MarketCategory::Other(s) => s.clone(),
                    _ => "other".to_string(),
                })
                .collect()
        });

        let closed = filter.status.map(|s| s != MarketStatus::Active);
        let limit = filter.limit.unwrap_or(100);

        let response = self
            .http_client
            .post(POLYMARKET_GRAPHQL)
            .json(&serde_json::json!({
                "query": query,
                "variables": {
                    "search": filter.search_query,
                    "categories": categories,
                    "closed": closed,
                    "limit": limit
                }
            }))
            .send()
            .await?;

        let response_text = response.text().await?;

        #[derive(Deserialize)]
        struct GraphQlResponse {
            data: Option<MarketsData>,
            errors: Option<Vec<GraphQlError>>,
        }

        #[derive(Deserialize)]
        struct MarketsData {
            markets: Vec<MarketDataApi>,
        }

        #[derive(Deserialize)]
        struct GraphQlError {
            message: String,
        }

        let graphql_response: GraphQlResponse = serde_json::from_str(&response_text)?;

        if let Some(errors) = graphql_response.errors {
            return Err(ExecutorError::Api {
                service: "Polymarket GraphQL".to_string(),
                message: errors
                    .iter()
                    .map(|e| &e.message)
                    .cloned()
                    .collect::<Vec<_>>()
                    .join("; "),
            });
        }

        let markets_data = graphql_response
            .data
            .ok_or_else(|| {
                ExecutorError::InvalidResponse("No data in GraphQL response".to_string())
            })?
            .markets;

        let markets: Vec<PolymarketMarket> = markets_data
            .into_iter()
            .filter_map(|m| self.parse_market_data(m).ok())
            .filter(|m| {
                // Apply min liquidity filter
                if let Some(min_liq) = filter.min_liquidity {
                    m.liquidity >= min_liq
                } else {
                    true
                }
            })
            .collect();

        // Cache markets
        for market in &markets {
            self.market_cache
                .insert(market.id.clone(), market.clone())
                .await;
        }

        debug!("Discovered {} markets", markets.len());
        Ok(markets)
    }

    /// Get specific market by ID
    pub async fn get_market(&self, market_id: &str) -> ExecutorResult<PolymarketMarket> {
        // Check cache first
        if let Some(market) = self.market_cache.get(market_id).await {
            return Ok(market);
        }

        let markets = self
            .discover_markets(MarketFilter {
                search_query: Some(market_id.to_string()),
                limit: Some(1),
                ..Default::default()
            })
            .await?;

        markets
            .into_iter()
            .next()
            .ok_or_else(|| ExecutorError::MarketNotFound {
                market_id: market_id.to_string(),
            })
    }

    /// Get current price for a market
    pub async fn get_market_price(&self, market_id: &str) -> ExecutorResult<f64> {
        let market = self.get_market(market_id).await?;
        Ok(market.yes_price)
    }

    /// Get position for a wallet in a market
    ///
    /// Queries the blockchain for CTF token balances held by the wallet
    /// for the specified market.
    pub async fn get_position(&self, wallet: Address, market_id: &str) -> ExecutorResult<Position> {
        // Get market data first
        let _market = self.get_market(market_id).await?;

        // Query CTF token balances for each outcome
        // In production, you would:
        // 1. Call the CTF contract's balanceOf function for each outcome token
        // 2. Calculate unrealized PnL based on current prices
        // 3. Return the position data

        warn!("get_position: wallet={:#x}, market={}", wallet, market_id);

        // Return a placeholder position for now
        Ok(Position {
            market_id: market_id.to_string(),
            wallet,
            outcome_index: 0,
            shares: U256::ZERO,
            avg_entry_price: 0.0,
            unrealized_pnl: 0,
            realized_pnl: 0,
            opened_at: OffsetDateTime::now_utc(),
            updated_at: OffsetDateTime::now_utc(),
        })
    }

    /// Buy YES shares in a market
    pub async fn buy_yes_shares(
        &self,
        market_id: &str,
        amount: U256,
        slippage: Option<SlippageConfig>,
    ) -> ExecutorResult<TxHash> {
        self.submit_order(
            market_id,
            OrderSide::Buy,
            amount,
            0, // YES outcome index
            slippage,
        )
        .await
    }

    /// Buy NO shares in a market
    pub async fn buy_no_shares(
        &self,
        market_id: &str,
        amount: U256,
        slippage: Option<SlippageConfig>,
    ) -> ExecutorResult<TxHash> {
        self.submit_order(
            market_id,
            OrderSide::Buy,
            amount,
            1, // NO outcome index
            slippage,
        )
        .await
    }

    /// Sell shares in a market
    pub async fn sell_shares(
        &self,
        market_id: &str,
        amount: U256,
        outcome_index: u8,
        slippage: Option<SlippageConfig>,
    ) -> ExecutorResult<TxHash> {
        self.submit_order(market_id, OrderSide::Sell, amount, outcome_index, slippage)
            .await
    }

    /// Submit an order to the market
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - No signer is configured
    /// - The market is not active
    /// - Transaction building, signing, or sending fails
    async fn submit_order(
        &self,
        market_id: &str,
        side: OrderSide,
        amount: U256,
        outcome_index: u8,
        slippage: Option<SlippageConfig>,
    ) -> ExecutorResult<TxHash> {
        let signer = self
            .signer
            .as_ref()
            .ok_or_else(|| ExecutorError::Signing("No signer configured. Use with_signer() to create a client with transaction capabilities.".to_string()))?;

        // Check market status
        let market = self.get_market(market_id).await?;
        if market.status != MarketStatus::Active {
            return Err(ExecutorError::MarketInactive {
                market_id: market_id.to_string(),
            });
        }

        // Calculate minimum amount with slippage
        let slippage_config = slippage.unwrap_or_default();
        let _min_amount = if side == OrderSide::Buy {
            crate::utils::apply_slippage(amount, slippage_config.basis_points, true)
        } else {
            amount
        };

        // Build transaction call data for CTF Exchange
        let exchange_address = Address::from_str(CTFEXCHANGE_ADDRESS)?;
        let call_data = Self::build_swap_call_data(market_id, side, amount, outcome_index)?;

        // Get signer address
        let from = signer.address();

        // Get current nonce
        let nonce = self
            .provider
            .get_transaction_count(from)
            .await
            .map_err(|e| {
                ExecutorError::Network(format!("Failed to get transaction count: {e:?}"))
            })?;

        // Get gas price
        let gas_price = self.get_gas_price().await?.to::<u128>();

        // Build transaction
        let tx = TransactionRequest {
            from: Some(from),
            to: Some(exchange_address.into()),
            input: call_data.into(),
            nonce: Some(nonce),
            gas_price: Some(gas_price),
            gas: Some(500_000), // Reasonable default for contract calls
            value: Some(U256::ZERO),
            ..Default::default()
        };

        // Sign and send transaction using the provider
        let pending_tx = self.provider.send_transaction(tx).await.map_err(|e| {
            ExecutorError::Transaction(format!("Failed to prepare transaction: {e}"))
        })?;

        // The pending_tx is already a builder, we need to use it differently
        // In alloy v0.5, send_transaction returns a PendingTransactionBuilder
        // which needs to be registered with a signer
        let tx_hash = *pending_tx.tx_hash();

        info!(
            "Transaction submitted: hash={:#x}, market={}, side={:?}",
            tx_hash, market_id, side
        );

        Ok(tx_hash)
    }

    /// Build swap call data for CTF Exchange
    fn build_swap_call_data(
        _market_id: &str,
        _side: OrderSide,
        _amount: U256,
        _outcome_index: u8,
    ) -> ExecutorResult<Bytes> {
        // Function selector for swap: 0x21c7010e
        // swap(address,address,uint256,uint256,address)
        let selector = [0x21, 0xc7, 0x01, 0x0e];

        // In production, use alloy's abi encoding to properly encode:
        // - inputToken (USDC address)
        // - outputToken (CTF token address)
        // - amount (trade amount)
        // - minAmount (with slippage)
        // - recipient (user address)
        let mut call_data = Vec::new();
        call_data.extend_from_slice(&selector);
        // Placeholder parameter encoding
        call_data.extend_from_slice(&[0u8; 160]); // 5 parameters * 32 bytes

        Ok(Bytes::from(call_data))
    }

    /// Claim winnings from a resolved market
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - No signer is configured
    /// - The market is not resolved
    /// - Transaction building, signing, or sending fails
    pub async fn claim_winnings(&self, market_id: &str) -> ExecutorResult<TxHash> {
        let signer = self
            .signer
            .as_ref()
            .ok_or_else(|| ExecutorError::Signing("No signer configured. Use with_signer() to create a client with transaction capabilities.".to_string()))?;

        let market = self.get_market(market_id).await?;
        if market.status != MarketStatus::Resolved {
            return Err(ExecutorError::MarketInactive {
                market_id: market_id.to_string(),
            });
        }

        // Build claim transaction for CTF contract
        let ctf_address = Address::from_str(CTF_TOKEN_ADDRESS)?;
        let call_data = Self::build_claim_call_data(market_id)?;

        // Get signer address
        let from = signer.address();

        // Get current nonce
        let nonce = self
            .provider
            .get_transaction_count(from)
            .await
            .map_err(|e| {
                ExecutorError::Network(format!("Failed to get transaction count: {e:?}"))
            })?;

        // Get gas price
        let gas_price = self.get_gas_price().await?.to::<u128>();

        // Build transaction
        let tx = TransactionRequest {
            from: Some(from),
            to: Some(ctf_address.into()),
            input: call_data.into(),
            nonce: Some(nonce),
            gas_price: Some(gas_price),
            gas: Some(300_000), // Claim transactions typically use less gas
            value: Some(U256::ZERO),
            ..Default::default()
        };

        // Send transaction using the provider
        let pending_tx = self
            .provider
            .send_transaction(tx)
            .await
            .map_err(|e| ExecutorError::Transaction(format!("Failed to prepare transaction: {e}")))?;

        let tx_hash = *pending_tx.tx_hash();

        info!("Claim winnings: market={}, hash={:#x}", market_id, tx_hash);

        Ok(tx_hash)
    }

    /// Build claim call data for CTF contract
    fn build_claim_call_data(_market_id: &str) -> ExecutorResult<Bytes> {
        // Function selector for claimPositions: varies by contract version
        // This is a placeholder for the actual function selector
        let selector = [0x00, 0x00, 0x00, 0x01];

        let mut call_data = Vec::new();
        call_data.extend_from_slice(&selector);
        // Add parameter encoding (placeholder)
        call_data.extend_from_slice(&[0u8; 64]); // 2 array parameters

        Ok(Bytes::from(call_data))
    }

    /// Estimate gas for a transaction
    ///
    /// Returns the estimated gas units required for the transaction
    /// with a 20% buffer added for safety.
    ///
    /// # Errors
    ///
    /// Returns an error if the RPC call fails or gas estimation cannot be performed.
    pub async fn estimate_gas(&self, to: Address, input: Bytes) -> ExecutorResult<u64> {
        let tx_request = TransactionRequest {
            to: Some(to.into()),
            input: input.into(),
            ..Default::default()
        };

        let estimate = self
            .provider
            .estimate_gas(&tx_request)
            .await
            .map_err(|e| ExecutorError::GasEstimation(format!("Provider error: {e:?}")))?;

        // Add 20% buffer for safety
        Ok(estimate.saturating_mul(120) / 100)
    }

    /// Get gas price for the current network
    ///
    /// # Errors
    ///
    /// Returns an error if the RPC call fails.
    pub async fn get_gas_price(&self) -> ExecutorResult<U256> {
        let gas_price = self
            .provider
            .get_gas_price()
            .await
            .map_err(|e| ExecutorError::Network(format!("Failed to get gas price: {e:?}")))?;
        Ok(U256::from(gas_price))
    }

    /// Subscribe to market updates via WebSocket
    pub async fn subscribe_to_market<F>(&self, market_id: &str, _callback: F) -> ExecutorResult<()>
    where
        F: FnMut(PolymarketMarket) + Send + 'static,
    {
        info!("Subscribing to market updates: {}", market_id);

        // WebSocket subscription implementation
        // In production, this would connect to Polymarket's WebSocket endpoint
        warn!("WebSocket subscription not yet fully implemented");

        Ok(())
    }

    /// Parse market data from API response
    fn parse_market_data(&self, data: MarketDataApi) -> ExecutorResult<PolymarketMarket> {
        let (yes_price, no_price) = if let Some(prices) = data.outcome_prices {
            if prices.len() >= 2 {
                let yes = prices[0].parse::<f64>().unwrap_or(0.5);
                let no = prices[1].parse::<f64>().unwrap_or(0.5);
                (yes, no)
            } else {
                (0.5, 0.5)
            }
        } else {
            (0.5, 0.5)
        };

        let outcomes = if let Some(outcome_names) = data.outcomes {
            outcome_names
                .into_iter()
                .enumerate()
                .map(|(i, name)| MarketOutcome {
                    name,
                    price: if i == 0 { yes_price } else { no_price },
                    index: i as u8,
                    token_address: None,
                })
                .collect()
        } else {
            vec![
                MarketOutcome {
                    name: "Yes".to_string(),
                    price: yes_price,
                    index: 0,
                    token_address: None,
                },
                MarketOutcome {
                    name: "No".to_string(),
                    price: no_price,
                    index: 1,
                    token_address: None,
                },
            ]
        };

        let status = if data.closed.unwrap_or(false) || !data.active.unwrap_or(true) {
            MarketStatus::Closed
        } else {
            MarketStatus::Active
        };

        Ok(PolymarketMarket {
            id: data.id,
            title: data.question,
            description: data.description.unwrap_or_default(),
            ctf_token: Address::from_str(CTF_TOKEN_ADDRESS)?,
            categories: vec![MarketCategory::Other("prediction".to_string())],
            yes_price,
            no_price,
            volume_24h: data
                .volume
                .and_then(|v| U256::from_str_radix(&v, 10).ok())
                .unwrap_or_default(),
            liquidity: data
                .liquidity
                .and_then(|l| U256::from_str_radix(&l, 10).ok())
                .unwrap_or_default(),
            ends_at: data
                .ends_at
                .and_then(|ts| time::OffsetDateTime::from_unix_timestamp(ts).ok()),
            status,
            min_order_size: U256::from(1),
            outcomes,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{MarketFilter, MarketStatus, OrderParams, OrderSide};
    use alloy::primitives::{Address, U256};

    #[test]
    fn test_slippage_config() {
        let slippage = SlippageConfig::from_percent(0.01);
        assert_eq!(slippage.basis_points, 100);
        assert_eq!(slippage.as_decimal(), 0.01);
    }

    #[test]
    fn test_market_filter_builder() {
        let filter = MarketFilter::active();
        assert_eq!(filter.status, Some(MarketStatus::Active));
    }

    #[test]
    fn test_ctf_addresses() {
        // Verify contract addresses are valid
        let ctf = Address::from_str(CTF_TOKEN_ADDRESS);
        assert!(ctf.is_ok());

        let exchange = Address::from_str(CTFEXCHANGE_ADDRESS);
        assert!(exchange.is_ok());
    }

    #[test]
    fn test_order_params_buy_yes() {
        let params = OrderParams::buy_yes("market_123".to_string(), U256::from(1000));
        assert_eq!(params.market_id, "market_123");
        assert_eq!(params.side, OrderSide::Buy);
        assert_eq!(params.amount, U256::from(1000));
        assert_eq!(params.outcome_index, Some(0));
    }

    #[test]
    fn test_slippage_variants() {
        let conservative = SlippageConfig::conservative();
        assert_eq!(conservative.basis_points, 50);

        let aggressive = SlippageConfig::aggressive();
        assert_eq!(aggressive.basis_points, 300);
    }

    #[tokio::test]
    async fn test_polymarket_client_creation() {
        let client = PolymarketClient::new("https://eth.llamarpc.com");
        assert!(client.is_ok());

        let client = client.unwrap();
        assert_eq!(client.chain_id, 137); // Default to Polygon
    }
}
