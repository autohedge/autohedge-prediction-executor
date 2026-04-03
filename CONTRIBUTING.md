# Contributing to AutoHedge Prediction Executor

Thank you for your interest in contributing!

## Development Setup

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Clone repository
git clone https://github.com/autohedge/autohedge-prediction-executor.git
cd autohedge-prediction-executor

# Install pre-commit hooks
cargo install git-hook-scripts
```

## Code Style

- Use `cargo fmt` for formatting
- Run `cargo clippy` before committing
- Write tests for new features
- Update documentation

## Testing

```bash
# Unit tests
cargo test

# Integration tests (requires RPC)
cargo test --test '*'

# With coverage
cargo install cargo-tarpaulin
cargo tarpaulin --out Html
```

## Submitting Changes

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Add tests
5. Submit a pull request

## Links

- **Website**: [useautohedge.com](https://useautohedge.com)
- **GitHub**: [github.com/autohedge/autohedge-prediction-executor](https://github.com/autohedge/autohedge-prediction-executor)
- **X/Twitter**: [@useautohedge](https://x.com/useautohedge)
