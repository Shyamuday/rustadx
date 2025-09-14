# Backtest System Quick Start Guide

Get up and running with the dynamic backtest system in minutes!

## 🚀 Quick Start

### 1. Run a Simple Backtest

```bash
# Run with default parameters (30 days, first 5 symbols)
cargo run --bin backtest_runner
```

### 2. Run a Custom Backtest

```bash
# Custom backtest with specific parameters
cargo run --bin backtest_cli run \
  --strategy simple_adx_1h \
  --start-date 2024-01-01 \
  --end-date 2024-01-31 \
  --capital 100000 \
  --symbols "INFY,RELIANCE,TCS" \
  --commission 20 \
  --risk-per-trade 0.02
```

### 3. Run the Example

```bash
# Run comprehensive examples
cargo run --example backtest_example
```

## 📊 What You'll Get

### Detailed Trade Data

- **Entry Price & Time**: When and at what price you entered
- **Exit Price & Time**: When and at what price you exited
- **PnL**: Profit/Loss for each trade
- **Duration**: How long each trade lasted
- **Strategy Data**: Which strategy generated the signal
- **Market Conditions**: Volatility, volume, trend at trade time
- **Technical Indicators**: ADX, RSI, SMA values at trade time

### Comprehensive Results

- **50+ Performance Metrics**: Sharpe ratio, Sortino ratio, Calmar ratio, etc.
- **Risk Analysis**: Maximum drawdown, VaR, CVaR
- **Trade Analysis**: Best/worst hours, days, symbols
- **Portfolio Tracking**: Real-time portfolio value and history

### JSON Output

All results saved in detailed JSON format for further analysis:

```json
{
  "config": {
    /* Your backtest configuration */
  },
  "results": {
    /* 50+ performance metrics */
  },
  "trades": [
    /* Every trade with full details */
  ],
  "portfolio_history": [
    /* Portfolio state over time */
  ]
}
```

## 🎯 Example Output

```
📊 DETAILED BACKTEST RESULTS
==================================================
📈 Strategy: simple_adx_1h
📅 Period: 2024-01-01 09:15:00 to 2024-01-31 15:30:00
💰 Initial Capital: 100000.00
📊 Symbols Traded: ["INFY", "RELIANCE", "TCS", "HDFC", "ICICIBANK"]

------------------------------
📊 TRADE STATISTICS
   Total Trades: 45
   Winning Trades: 28
   Losing Trades: 17
   Win Rate: 62.22%
   Trades per Day: 1.45

------------------------------
💰 PnL ANALYSIS
   Total PnL: 12500.00
   Net PnL: 12100.00
   Commission: 400.00
   Gross Profit: 18500.00
   Gross Loss: -6000.00
   Profit Factor: 3.08

------------------------------
⚠️ RISK METRICS
   Max Drawdown: 5.25%
   Largest Win: 1250.00
   Largest Loss: -450.00
   Average Win: 660.71
   Average Loss: -352.94
   Risk-Reward Ratio: 1.87

🏆 OVERALL PERFORMANCE: EXCELLENT
✅ Strategy is PROFITABLE with 12.10% return
```

## 🔧 Configuration Options

### Basic Parameters

- `--strategy`: Strategy name (default: simple_adx_1h)
- `--start-date`: Start date (YYYY-MM-DD)
- `--end-date`: End date (YYYY-MM-DD)
- `--capital`: Initial capital amount
- `--symbols`: Comma-separated list of symbols

### Risk Management

- `--risk-per-trade`: Risk per trade (0.02 = 2%)
- `--stop-loss`: Stop loss percentage (0.02 = 2%)
- `--take-profit`: Take profit percentage (0.04 = 4%)
- `--max-trades`: Maximum concurrent trades

### Trading Costs

- `--commission`: Commission per trade
- `--slippage`: Slippage per trade (0.001 = 0.1%)

## 📈 Understanding the Results

### Key Metrics to Watch

1. **Win Rate**: Should be > 50% for profitable strategies
2. **Profit Factor**: Should be > 1.0 (gross profit > gross loss)
3. **Max Drawdown**: Should be < 20% for conservative strategies
4. **Sharpe Ratio**: Should be > 1.0 for good risk-adjusted returns
5. **Net PnL**: Your actual profit/loss after costs

### Performance Grades

- **EXCELLENT**: Win rate > 60%, Profit factor > 1.5, Max DD < 10%
- **GOOD**: Win rate > 50%, Profit factor > 1.2, Max DD < 15%
- **FAIR**: Win rate > 40%, Profit factor > 1.0, Max DD < 20%
- **POOR**: Below fair thresholds

## 🛠️ Advanced Usage

### Compare Multiple Strategies

```bash
# Run multiple backtests and compare
cargo run --bin backtest_cli run --strategy strategy1 --start-date 2024-01-01 --end-date 2024-01-31
cargo run --bin backtest_cli run --strategy strategy2 --start-date 2024-01-01 --end-date 2024-01-31

# Compare results
cargo run --bin backtest_cli compare --files "file1.json,file2.json"
```

### Programmatic Usage

```rust
use zerodha_kite_rust::backtest_engine::BacktestEngine;
use zerodha_kite_rust::backtest_models::*;

let config = BacktestConfig {
    strategy_name: "my_strategy".to_string(),
    start_date: Utc::now() - Duration::days(30),
    end_date: Utc::now(),
    initial_capital: 100000.0,
    // ... other parameters
};

let mut engine = BacktestEngine::new(config);
let results = engine.run_backtest().await?;
```

## 📁 File Outputs

### Generated Files

- `backtest_results_{strategy}_{id}.json`: Complete backtest data
- `trading_data.json`: Historical market data (if not exists)
- `api_usage.json`: API usage tracking

### File Locations

- Results: Current directory
- Data: Current directory
- Logs: Console output

## 🔍 Troubleshooting

### Common Issues

1. **No data found**: Run the main trading system first to download data
2. **Memory issues**: Reduce symbols or time period
3. **Slow performance**: Increase warmup periods
4. **Invalid dates**: Use YYYY-MM-DD format

### Debug Mode

```bash
RUST_LOG=debug cargo run --bin backtest_runner
```

## 📚 Next Steps

1. **Analyze Results**: Review the detailed JSON output
2. **Optimize Parameters**: Try different risk/reward ratios
3. **Test Different Periods**: Run backtests on various time periods
4. **Compare Strategies**: Test multiple strategies side by side
5. **Paper Trading**: Use results to guide live trading decisions

## 🆘 Need Help?

- Check the full documentation: `BACKTEST_SYSTEM.md`
- Run examples: `cargo run --example backtest_example`
- Enable debug logging: `RUST_LOG=debug`
- Review the source code in `src/backtest_*`

## 🎉 You're Ready!

You now have a fully dynamic backtest system that captures every detail of your trades and provides comprehensive analysis. Start with simple backtests and gradually explore more advanced features!


