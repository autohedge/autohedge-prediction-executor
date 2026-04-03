# AutoHedge Prediction Executor

> **[useautohedge.com](https://useautohedge.com)** | **[X/Twitter](https://x.com/useautohedge)** | **[GitHub](https://github.com/autohedge/autohedge-prediction-executor)**

> Execution library for prediction markets (Polymarket, Zeitgeist, Azuro) written in Rust

[![Build Status](https://img.shields.io/github/actions/workflow/status/autohedge/autohedge-prediction-executor/ci.yml)](https://github.com/autohedge/autohedge-prediction-executor/actions)
[![Crates.io](https://img.shields.io/crates/v/autohedge-prediction-executor)](https://crates.io/crates/autohedge-prediction-executor)
[![docs.rs](https://img.shields.io/docsrs/autohedge-prediction-executor)](https://docs.rs/autohedge-prediction-executor)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

## ⚠️ Security Notice

**THIS SOFTWARE IS PROVIDED AS-IS FOR EDUCATIONAL AND DEVELOPMENT PURPOSES ONLY.**

> **NOT AUDITED** • **NOT PRODUCTION-READY** • **USE AT YOUR OWN RISK**

### Important Warnings:
- ❌ **No security audit has been performed**
- ❌ **Not intended for mainnet use with real funds**
- ❌ **No guarantee of fund safety or transaction finality**
- ✅ **Suitable for testnet, development, and research purposes**

### Before Using with Real Funds:
1. Wait for a professional security audit
2. Review the code yourself or hire a security firm
3. Start with testnet only
4. Use small amounts for initial testing
5. Understand the smart contract risks of each platform

### Bug Bounty & Security Disclosures
If you discover a security vulnerability, please disclose it privately:
- Email: security@useautohedge.com
- GitHub Security Advisories (private disclosure)

We do **NOT** recommend using this software with significant funds until a professional audit is completed.

---

## Overview

`autohedge-prediction-executor` provides a unified Rust interface for executing trades across multiple prediction market platforms:

- **Polymarket** - CTF on Ethereum/Polygon
- **Zeitgeist** - Polkadot/Substrate markets
- **Azuro** - EVM on Polygon/Arbitrum

## 🛡️ EVM-Only Focus

**AutoHedge is built exclusively for the Ethereum ecosystem.**

This project focuses on EVM-compatible chains only:
- ✅ Ethereum Mainnet
- ✅ Polygon
- ✅ Arbitrum
- ✅ Base
- ✅ Optimism

**We do NOT support non-EVM chains** (Solana, Sui, Aptos, etc.) — our mission is to provide the best possible hedging experience within the Ethereum ecosystem.

## Features

- Market discovery with flexible filtering
- Order placement and management
- Position tracking
- Payout claiming
- Gas optimization
- Order queue with retry logic
- Circuit breaker for failure resilience
- TypeScript/JavaScript bindings (via NAPI)
- WASM support for browser environments

## Installation

```toml
[dependencies]
autohedge-prediction-executor = "0.1"
```

## Quick Start

### Discover Markets

```rust
use autohedge_prediction_executor::{PolymarketClient, MarketFilter};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = PolymarketClient::new("https://eth.llamarpc.com")?;

    let markets = client.discover_markets(MarketFilter::active()).await?;

    for market in markets {
        println!("{} - YES: {:.2}%", market.title, market.yes_price * 100.0);
    }

    Ok(())
}
```

### Execute Trade

```rust
use autohedge_prediction_executor::PolymarketClient;
use alloy::primitives::U256;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = PolymarketClient::with_signer(
        "https://eth.llamarpc.com",
        "0x..."
    )?;

    // Buy 100 USDC worth of YES shares
    let amount = U256::from(100_000_000u128);
    let tx_hash = client.buy_yes_shares("market_id", amount, None).await?;

    println!("Transaction: {:#x}", tx_hash);
    Ok(())
}
```

### Strategy Executor

```rust
use autohedge_prediction_executor::{
    StrategyExecutor, ExecutorConfig, OrderParams
};
use alloy::primitives::U256;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = ExecutorConfig::default();
    let executor = StrategyExecutor::new(config)
        .with_polymarket(client);

    executor.start().await?;

    let order = OrderParams::buy_yes("market_id".to_string(), U256::from(100));
    let order_id = executor.submit_order(order).await?;

    println!("Order queued: {}", order_id);

    executor.stop().await;
    Ok(())
}
```

## Platform Support

| Platform | Read | Trade | Status |
|----------|------|-------|--------|
| Polymarket | ✅ | ✅ | Stable |
| Zeitgeist | 🔄 | 🔄 | In Progress |
| Azuro | 🔄 | 🔄 | In Progress |

## Configuration

Environment variables:

```bash
# RPC endpoints
POLYMARKET_RPC_URL=https://eth.llamarpc.com
ZEITGEIST_RPC_URL=wss://rpc.zeitgeist.pm

# Credentials
PRIVATE_KEY=0x...

# Execution
MAX_RETRIES=3
CIRCUIT_BREAKER_THRESHOLD=5
```

## Development

```bash
# Install pre-commit hooks (optional)
./.install-hooks.sh
# or manually: pip install pre-commit && pre-commit install

# Run tests
cargo test

# Format code
cargo fmt

# Run linter
cargo clippy --all-targets

# Run with logs
RUST_LOG=debug cargo run --example discover_markets

# Build release
cargo build --release

# Build NAPI bindings
cargo build --features js

# Build WASM
cargo build --features wasm
```

## Documentation

- [Security Policy](./SECURITY.md) ⚠️ **READ BEFORE USE**
- [API Documentation](https://docs.rs/autohedge-prediction-executor)
- [Examples](./examples/)
- [Contributing](./CONTRIBUTING.md)

## License

MIT License - see [LICENSE](./LICENSE) for details.

## Links

- **Website**: [useautohedge.com](https://useautohedge.com)
- **GitHub**: [github.com/autohedge/autohedge-prediction-executor](https://github.com/autohedge/autohedge-prediction-executor)
- **X/Twitter**: [@useautohedge](https://x.com/useautohedge)
