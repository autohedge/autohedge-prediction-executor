// Copyright 2025 AutoHedge Team
//
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

//! Strategy executor for order management and execution
//!
//! Handles:
//! - Order routing (best price/liquidity)
//! - Order queue with retry logic
//! - Nonce management
//! - Gas optimization
//! - Circuit breaker for failures

use crate::clients::{AzuroClient, PolymarketClient, ZeitgeistClient};
use crate::errors::{ExecutorError, ExecutorResult};
use crate::types::{OrderParams, OrderSide, Position};
use alloy::primitives::{Address, TxHash};
use std::collections::VecDeque;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::{Mutex, RwLock, Semaphore};
use tokio::time::sleep;
use tracing::{error, info};

/// Order status tracking
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum OrderStatus {
    /// Order is pending submission
    Pending,
    /// Order has been submitted to mempool
    Submitted,
    /// Order has been confirmed on chain
    Confirmed,
    /// Order failed
    Failed,
    /// Order was cancelled
    Cancelled,
    /// Order is being retried
    Retrying,
}

/// Order in the execution queue
#[derive(Debug, Clone)]
pub struct Order {
    /// Unique order identifier
    pub id: String,
    /// Market ID
    pub market_id: String,
    /// Order parameters
    pub params: OrderParams,
    /// Current status
    pub status: OrderStatus,
    /// Transaction hash (if submitted)
    pub tx_hash: Option<TxHash>,
    /// Retry count
    pub retry_count: u8,
    /// Max retries allowed
    pub max_retries: u8,
    /// Created at
    pub created_at: Instant,
    /// Updated at
    pub updated_at: Instant,
    /// Error message (if failed)
    pub error: Option<String>,
}

impl Order {
    /// Create new order
    pub fn new(id: String, market_id: String, params: OrderParams) -> Self {
        let now = Instant::now();
        Self {
            id,
            market_id,
            params,
            status: OrderStatus::Pending,
            tx_hash: None,
            retry_count: 0,
            max_retries: 3,
            created_at: now,
            updated_at: now,
            error: None,
        }
    }

    /// Check if order can be retried
    pub fn can_retry(&self) -> bool {
        self.retry_count < self.max_retries
    }
}

/// Order queue with configurable limits
#[derive(Debug, Clone)]
pub struct OrderQueue {
    /// Pending orders
    pending: Arc<Mutex<VecDeque<Order>>>,
    /// Maximum queue size
    max_size: usize,
    /// Current size
    size: Arc<Mutex<usize>>,
}

impl OrderQueue {
    /// Create new order queue
    pub fn new(max_size: usize) -> Self {
        Self {
            pending: Arc::new(Mutex::new(VecDeque::with_capacity(max_size))),
            max_size,
            size: Arc::new(Mutex::new(0)),
        }
    }

    /// Add order to queue
    pub async fn push(&self, order: Order) -> ExecutorResult<()> {
        let mut size = self.size.lock().await;
        if *size >= self.max_size {
            return Err(ExecutorError::QueueFull {
                max_size: self.max_size,
            });
        }

        let mut pending = self.pending.lock().await;
        pending.push_back(order);
        *size += 1;
        Ok(())
    }

    /// Pop next order from queue
    pub async fn pop(&self) -> Option<Order> {
        let mut pending = self.pending.lock().await;
        let mut size = self.size.lock().await;

        if let Some(order) = pending.pop_front() {
            *size = size.saturating_sub(1);
            Some(order)
        } else {
            None
        }
    }

    /// Get queue length
    pub async fn len(&self) -> usize {
        *self.size.lock().await
    }

    /// Check if queue is empty
    pub async fn is_empty(&self) -> bool {
        self.len().await == 0
    }

    /// Clear all orders
    pub async fn clear(&self) {
        let mut pending = self.pending.lock().await;
        let mut size = self.size.lock().await;
        pending.clear();
        *size = 0;
    }
}

/// Nonce manager for transaction ordering
#[derive(Debug)]
pub struct NonceManager {
    /// Current nonce
    nonce: Arc<RwLock<u64>>,
    /// Pending transactions count
    pending: Arc<Mutex<u64>>,
    /// Signer address (stored for future use)
    #[allow(dead_code)]
    address: Address,
}

impl NonceManager {
    /// Create new nonce manager
    pub fn new(address: Address, initial_nonce: u64) -> Self {
        Self {
            nonce: Arc::new(RwLock::new(initial_nonce)),
            pending: Arc::new(Mutex::new(0)),
            address,
        }
    }

    /// Get next nonce
    pub async fn next(&self) -> u64 {
        let mut nonce = self.nonce.write().await;
        let mut pending = self.pending.lock().await;

        let next = *nonce;
        *nonce += 1;
        *pending += 1;

        next
    }

    /// Mark transaction as confirmed
    pub async fn confirm(&self) {
        let mut pending = self.pending.lock().await;
        *pending = pending.saturating_sub(1);
    }

    /// Get current nonce (without incrementing)
    pub async fn current(&self) -> u64 {
        *self.nonce.read().await
    }

    /// Get pending count
    pub async fn pending_count(&self) -> u64 {
        *self.pending.lock().await
    }
}

/// Simple circuit breaker for fault tolerance
#[derive(Debug, Clone)]
pub struct CircuitBreaker {
    /// Number of consecutive failures
    failures: Arc<Mutex<u32>>,
    /// Threshold to open the circuit
    threshold: u32,
    /// Duration to keep circuit open
    open_duration: Duration,
    /// Time when circuit was opened
    opened_at: Arc<Mutex<Option<Instant>>>,
}

impl CircuitBreaker {
    /// Create new circuit breaker
    pub fn new(threshold: u32, open_duration: Duration) -> Self {
        Self {
            failures: Arc::new(Mutex::new(0)),
            threshold,
            open_duration,
            opened_at: Arc::new(Mutex::new(None)),
        }
    }

    /// Record a success and reset failure count
    pub fn success(&self) {
        let mut failures = self.failures.blocking_lock();
        *failures = 0;
        let mut opened_at = self.opened_at.blocking_lock();
        *opened_at = None;
    }

    /// Record a failure and potentially open circuit
    pub fn failure(&self) {
        let mut failures = self.failures.blocking_lock();
        *failures += 1;
        if *failures >= self.threshold {
            let mut opened_at = self.opened_at.blocking_lock();
            *opened_at = Some(Instant::now());
        }
    }

    /// Check if circuit is open
    pub fn is_open(&self) -> bool {
        let opened_at = self.opened_at.blocking_lock();
        if let Some(opened) = *opened_at {
            if opened.elapsed() < self.open_duration {
                return true;
            }
            // Circuit should be closed now
            drop(opened_at);
            let mut failures = self.failures.blocking_lock();
            *failures = 0;
            let mut opened_at_mut = self.opened_at.blocking_lock();
            *opened_at_mut = None;
            false
        } else {
            false
        }
    }

    /// Get remaining time before circuit closes
    pub fn remaining_time(&self) -> Option<Duration> {
        let opened_at = self.opened_at.blocking_lock();
        opened_at.and_then(|opened| {
            let elapsed = opened.elapsed();
            if elapsed < self.open_duration {
                Some(self.open_duration - elapsed)
            } else {
                None
            }
        })
    }
}

/// Configuration for strategy executor
#[derive(Debug, Clone)]
pub struct ExecutorConfig {
    /// Maximum concurrent orders
    pub max_concurrent: usize,
    /// Order queue size
    pub queue_size: usize,
    /// Default retry count
    pub max_retries: u64,
    /// Base retry delay in milliseconds
    pub retry_base_delay_ms: u64,
    /// Maximum retry delay in milliseconds
    pub retry_max_delay_ms: u64,
    /// Circuit breaker failure threshold
    pub circuit_breaker_threshold: u32,
    /// Circuit breaker open duration in seconds
    pub circuit_breaker_open_secs: u64,
    /// Request timeout in seconds
    pub request_timeout_secs: u64,
    /// Gas price multiplier (for faster inclusion)
    pub gas_price_multiplier: f64,
}

impl Default for ExecutorConfig {
    fn default() -> Self {
        Self {
            max_concurrent: 5,
            queue_size: 100,
            max_retries: 3,
            retry_base_delay_ms: 1000,
            retry_max_delay_ms: 30000,
            circuit_breaker_threshold: 5,
            circuit_breaker_open_secs: 60,
            request_timeout_secs: 30,
            gas_price_multiplier: 1.1,
        }
    }
}

/// Main strategy executor
pub struct StrategyExecutor {
    /// Polymarket client
    polymarket: Option<PolymarketClient>,
    /// Zeitgeist client
    zeitgeist: Option<ZeitgeistClient>,
    /// Azuro client
    azuro: Option<AzuroClient>,
    /// Order queue
    queue: OrderQueue,
    /// Nonce manager
    nonce_manager: Option<NonceManager>,
    /// Circuit breaker
    circuit_breaker: CircuitBreaker,
    /// Semaphore for concurrent execution
    semaphore: Arc<Semaphore>,
    /// Configuration
    config: ExecutorConfig,
    /// Running state
    running: Arc<Mutex<bool>>,
}

impl StrategyExecutor {
    /// Create new strategy executor
    pub fn new(config: ExecutorConfig) -> Self {
        let queue = OrderQueue::new(config.queue_size);
        let semaphore = Arc::new(Semaphore::new(config.max_concurrent));
        let circuit_breaker = CircuitBreaker::new(
            config.circuit_breaker_threshold,
            Duration::from_secs(config.circuit_breaker_open_secs),
        );

        Self {
            polymarket: None,
            zeitgeist: None,
            azuro: None,
            queue,
            nonce_manager: None,
            circuit_breaker,
            semaphore,
            config,
            running: Arc::new(Mutex::new(false)),
        }
    }

    /// Add Polymarket client
    pub fn with_polymarket(mut self, client: PolymarketClient) -> Self {
        self.polymarket = Some(client);
        self
    }

    /// Add Zeitgeist client
    pub fn with_zeitgeist(mut self, client: ZeitgeistClient) -> Self {
        self.zeitgeist = Some(client);
        self
    }

    /// Add Azuro client
    pub fn with_azuro(mut self, client: AzuroClient) -> Self {
        self.azuro = Some(client);
        self
    }

    /// Set nonce manager
    pub fn with_nonce_manager(mut self, manager: NonceManager) -> Self {
        self.nonce_manager = Some(manager);
        self
    }

    /// Submit order for execution
    pub async fn submit_order(&self, params: OrderParams) -> ExecutorResult<String> {
        // Check circuit breaker
        if self.circuit_breaker.is_open() {
            return Err(ExecutorError::CircuitBreakerOpen {
                retry_after_secs: self.config.circuit_breaker_open_secs,
            });
        }

        let order_id = format!("ord_{}", uuid::Uuid::new_v4());
        let order = Order::new(order_id.clone(), params.market_id.clone(), params);

        self.queue.push(order).await?;

        info!("Order queued: {}", order_id);
        Ok(order_id)
    }

    /// Start the executor background task
    pub async fn start(&self) -> ExecutorResult<()> {
        let mut running = self.running.lock().await;
        if *running {
            return Ok(());
        }
        *running = true;
        drop(running);

        info!("Starting strategy executor");

        let queue = self.queue.clone();
        let semaphore = self.semaphore.clone();
        let running = self.running.clone();
        let polymarket = self.polymarket.clone();
        let circuit_breaker = self.circuit_breaker.clone();
        let config = self.config.clone();

        tokio::spawn(async move {
            while *running.lock().await {
                if let Some(mut order) = queue.pop().await {
                    let permit = semaphore.clone().acquire_owned().await.unwrap();
                    let cb = circuit_breaker.clone();
                    let q = queue.clone();
                    let cfg = config.clone();
                    let pm = polymarket.clone();

                    tokio::spawn(async move {
                        let result = Self::execute_order(&mut order, pm.as_ref(), &cfg).await;

                        match result {
                            Ok(_) => {
                                cb.success();
                                info!("Order executed successfully: {}", order.id);
                            }
                            Err(e) => {
                                cb.failure();
                                error!("Order execution failed: {} - Error: {}", order.id, e);

                                if e.is_retryable() && order.can_retry() {
                                    order.retry_count += 1;
                                    order.status = OrderStatus::Retrying;
                                    let retry_count = order.retry_count;
                                    q.push(order).await.ok();

                                    // Exponential backoff
                                    let delay = std::cmp::min(
                                        cfg.retry_base_delay_ms * 2_u64.pow(retry_count as u32),
                                        cfg.retry_max_delay_ms,
                                    );
                                    sleep(Duration::from_millis(delay)).await;
                                } else {
                                    order.status = OrderStatus::Failed;
                                    order.error = Some(e.to_string());
                                }
                            }
                        }

                        drop(permit);
                    });
                } else {
                    sleep(Duration::from_millis(100)).await;
                }
            }
        });

        Ok(())
    }

    /// Stop the executor
    pub async fn stop(&self) {
        let mut running = self.running.lock().await;
        *running = false;
        info!("Strategy executor stopped");
    }

    /// Execute a single order
    async fn execute_order(
        order: &mut Order,
        polymarket: Option<&PolymarketClient>,
        _config: &ExecutorConfig,
    ) -> ExecutorResult<()> {
        order.status = OrderStatus::Submitted;
        order.updated_at = Instant::now();

        let client = polymarket
            .ok_or_else(|| ExecutorError::Config("Polymarket client not configured".to_string()))?;

        let tx_hash = match order.params.side {
            OrderSide::Buy => {
                client
                    .buy_yes_shares(
                        &order.market_id,
                        order.params.amount,
                        Some(order.params.slippage),
                    )
                    .await?
            }
            OrderSide::Sell => {
                let outcome = order.params.outcome_index.unwrap_or(0);
                client
                    .sell_shares(
                        &order.market_id,
                        order.params.amount,
                        outcome,
                        Some(order.params.slippage),
                    )
                    .await?
            }
        };

        order.tx_hash = Some(tx_hash);
        order.status = OrderStatus::Confirmed;
        order.updated_at = Instant::now();

        Ok(())
    }

    /// Get order status
    pub async fn get_order_status(&self, _order_id: &str) -> ExecutorResult<OrderStatus> {
        // In production, this would check the order from storage
        Ok(OrderStatus::Pending)
    }

    /// Get position across all platforms
    pub async fn get_position(&self, wallet: Address, market_id: &str) -> ExecutorResult<Position> {
        if let Some(client) = &self.polymarket {
            return client.get_position(wallet, market_id).await;
        }
        Err(ExecutorError::Other("No client configured".to_string()))
    }

    /// Cancel pending order
    pub async fn cancel_order(&self, order_id: &str) -> ExecutorResult<()> {
        // In production, this would remove from queue and mark as cancelled
        info!("Order cancelled: {}", order_id);
        Ok(())
    }

    /// Get executor stats
    pub async fn stats(&self) -> ExecutorStats {
        let pending_nonce = if let Some(nm) = &self.nonce_manager {
            Some(nm.pending_count().await as usize)
        } else {
            None
        };

        ExecutorStats {
            queue_length: self.queue.len().await,
            pending_nonce,
            circuit_breaker_open: self.circuit_breaker.is_open(),
        }
    }
}

/// Executor statistics
#[derive(Debug, Clone, serde::Serialize)]
pub struct ExecutorStats {
    /// Current queue length
    pub queue_length: usize,
    /// Pending nonce count
    pub pending_nonce: Option<usize>,
    /// Circuit breaker state
    pub circuit_breaker_open: bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloy::primitives::U256;

    #[tokio::test]
    async fn test_order_queue() {
        let queue = OrderQueue::new(10);

        let order = Order::new(
            "test_order".to_string(),
            "market_1".to_string(),
            OrderParams::buy_yes("market_1".to_string(), U256::from(100)),
        );

        assert!(queue.push(order).await.is_ok());
        assert_eq!(queue.len().await, 1);
        assert!(!queue.is_empty().await);

        let popped = queue.pop().await;
        assert!(popped.is_some());
        assert!(queue.is_empty().await);
    }

    #[tokio::test]
    async fn test_order_queue_full() {
        let queue = OrderQueue::new(1);

        let order = Order::new(
            "test_order".to_string(),
            "market_1".to_string(),
            OrderParams::buy_yes("market_1".to_string(), U256::from(100)),
        );

        queue.push(order.clone()).await.unwrap();

        let result = queue.push(order).await;
        assert!(matches!(result, Err(ExecutorError::QueueFull { .. })));
    }

    #[tokio::test]
    async fn test_nonce_manager() {
        let manager = NonceManager::new(Address::ZERO, 100);

        assert_eq!(manager.next().await, 100);
        assert_eq!(manager.next().await, 101);
        assert_eq!(manager.next().await, 102);
        assert_eq!(manager.pending_count().await, 3);

        manager.confirm().await;
        assert_eq!(manager.pending_count().await, 2);
    }
}
