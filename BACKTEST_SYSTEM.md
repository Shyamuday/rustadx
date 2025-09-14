# Dynamic Backtest System

A comprehensive, fully dynamic backtest system for trading strategies that captures detailed trade data and saves results in JSON format.

## 🚀 Features

### Core Capabilities

- **Dynamic Strategy Support**: Works with any strategy that implements the required interface
- **Detailed Trade Tracking**: Captures entry price, exit price, entry time, exit time, and all possible trade values
- **Comprehensive Analytics**: 50+ performance metrics including Sharpe ratio, Sortino ratio, Calmar ratio, etc.
- **Risk Management**: Built-in position sizing, stop-loss, take-profit, and risk controls
- **Real-time Monitoring**: Live progress tracking and status updates
- **JSON Data Persistence**: All results saved in detailed JSON format for analysis

### Trade Data Capture

- **Entry Details**: Price, time, quantity, strategy, confidence, reason, metadata
- **Exit Details**: Price, time, reason, market conditions, technical indicators
- **Market Conditions**: Hour, minute, volatility, volume ratio, trend direction
- **Technical Indicators**: ADX, RSI, SMA, EMA, MACD, Bollinger Bands, etc.
- **Performance Metrics**: PnL, drawdown, risk-reward ratio, duration

### Analytics & Reporting

- **Performance Metrics**: 20+ financial performance indicators
- **Risk Analysis**: VaR, CVaR, maximum drawdown, correlation risk
- **Trade Analysis**: Best/worst hours, days, symbols, signal accuracy
- **Portfolio Tracking**: Real-time portfolio state and history
- **Comparative Analysis**: Compare multiple backtest results

## 📁 File Structure

```
src/
├── backtest_models.rs          # Data models for trades, results, and configuration
├── backtest_engine.rs          # Core backtest engine implementation
├── bin/
│   ├── backtest_cli.rs         # Command-line interface for backtests
│   └── backtest_runner.rs      # Simple backtest runner with existing system
└── main.rs                     # Updated with backtest modules
```

## 🛠️ Usage

### 1. Simple Backtest Runner

Run a backtest with default parameters using the existing trading system:

```bash
cargo run --bin backtest_runner
```

This will:

- Load your trading credentials and tokens
- Run a 30-day backtest on the first 5 symbols
- Display detailed results
- Save results to JSON file

### 2. Advanced CLI Backtest

Use the command-line interface for custom backtests:

```bash
# Run a custom backtest
cargo run --bin backtest_cli run \
  --strategy simple_adx_1h \
  --start-date 2024-01-01 \
  --end-date 2024-01-31 \
  --capital 100000 \
  --symbols "INFY,RELIANCE,TCS,HDFC,ICICIBANK" \
  --commission 20 \
  --risk-per-trade 0.02 \
  --stop-loss 0.02 \
  --take-profit 0.04 \
  --max-trades 5

# List available strategies
cargo run --bin backtest_cli list-strategies

# Show results from file
cargo run --bin backtest_cli show --file backtest_results_simple_adx_1h_<id>.json

# Compare multiple results
cargo run --bin backtest_cli compare --files "file1.json,file2.json,file3.json"
```

### 3. Programmatic Usage

```rust
use zerodha_kite_rust::backtest_engine::BacktestEngine;
use zerodha_kite_rust::backtest_models::*;
use chrono::{Utc, Duration};
use std::collections::HashMap;

#[tokio::main]
async fn main() -> Result<()> {
    // Create backtest configuration
    let config = BacktestConfig {
        strategy_name: "my_strategy".to_string(),
        start_date: Utc::now() - Duration::days(30),
        end_date: Utc::now(),
        initial_capital: 100000.0,
        commission_per_trade: 20.0,
        slippage_per_trade: 0.0,
        max_position_size: 10000.0,
        risk_per_trade: 0.02,
        stop_loss_percentage: 0.02,
        take_profit_percentage: 0.04,
        symbols: vec!["INFY".to_string(), "RELIANCE".to_string()],
        timeframe: "1H".to_string(),
        warmup_periods: 50,
        max_open_trades: 5,
        enable_paper_trading: true,
        custom_parameters: HashMap::new(),
    };

    // Create and run backtest
    let mut engine = BacktestEngine::new(config);
    let results = engine.run_backtest().await?;

    // Access results
    println!("Total trades: {}", results.total_trades);
    println!("Net PnL: {:.2}", results.net_pnl);
    println!("Win rate: {:.2}%", results.win_rate);

    Ok(())
}
```

## 📊 Data Models

### CompleteTrade

Represents a complete trade with entry and exit:

```rust
pub struct CompleteTrade {
    pub trade_id: String,
    pub symbol: String,
    pub instrument_token: u64,
    pub entry: TradeEntry,
    pub exit: Option<TradeExit>,
    pub status: TradeStatus,
    pub duration_minutes: Option<u64>,
    pub pnl: Option<f64>,
    pub pnl_percentage: Option<f64>,
    pub max_profit: Option<f64>,
    pub max_loss: Option<f64>,
    pub max_drawdown: Option<f64>,
    pub max_drawdown_percentage: Option<f64>,
    pub risk_reward_ratio: Option<f64>,
    pub commission: f64,
    pub net_pnl: Option<f64>,
    // ... more fields
}
```

### BacktestResults

Comprehensive results with 50+ metrics:

```rust
pub struct BacktestResults {
    pub backtest_id: String,
    pub strategy_name: String,
    pub total_trades: u32,
    pub winning_trades: u32,
    pub losing_trades: u32,
    pub win_rate: f64,
    pub total_pnl: f64,
    pub net_pnl: f64,
    pub max_drawdown: f64,
    pub sharpe_ratio: f64,
    pub sortino_ratio: f64,
    pub calmar_ratio: f64,
    // ... 40+ more metrics
}
```

## 🔧 Configuration

### BacktestConfig

Configure your backtest parameters:

```rust
pub struct BacktestConfig {
    pub strategy_name: String,           // Strategy identifier
    pub start_date: DateTime<Utc>,       // Backtest start
    pub end_date: DateTime<Utc>,         // Backtest end
    pub initial_capital: f64,            // Starting capital
    pub commission_per_trade: f64,       // Commission per trade
    pub slippage_per_trade: f64,         // Slippage per trade
    pub max_position_size: f64,          // Max position value
    pub risk_per_trade: f64,             // Risk per trade (0.02 = 2%)
    pub stop_loss_percentage: f64,       // Stop loss (0.02 = 2%)
    pub take_profit_percentage: f64,     // Take profit (0.04 = 4%)
    pub symbols: Vec<String>,            // Symbols to trade
    pub timeframe: String,               // Data timeframe
    pub warmup_periods: u32,             // Warmup periods for indicators
    pub max_open_trades: u32,            // Max concurrent trades
    pub enable_paper_trading: bool,      // Paper trading mode
    pub custom_parameters: HashMap<String, serde_json::Value>,
}
```

## 📈 Performance Metrics

### Basic Metrics

- **Total Trades**: Number of completed trades
- **Win Rate**: Percentage of profitable trades
- **Net PnL**: Total profit/loss after commissions
- **Gross Profit/Loss**: Profit/loss before commissions
- **Profit Factor**: Gross profit / gross loss

### Risk Metrics

- **Maximum Drawdown**: Largest peak-to-trough decline
- **Sharpe Ratio**: Risk-adjusted return measure
- **Sortino Ratio**: Downside risk-adjusted return
- **Calmar Ratio**: Annual return / max drawdown
- **VaR 95/99**: Value at Risk at 95%/99% confidence
- **CVaR 95/99**: Conditional Value at Risk

### Advanced Metrics

- **Expectancy**: Average expected return per trade
- **Recovery Factor**: Net profit / max drawdown
- **Risk-Reward Ratio**: Average win / average loss
- **Information Ratio**: Excess return / tracking error
- **Treynor Ratio**: Excess return / beta
- **Jensen's Alpha**: Risk-adjusted excess return

## 📊 Trade Analysis

### Market Conditions

- **Trading Hours**: Best/worst trading hours
- **Trading Days**: Best/worst trading days
- **Symbols**: Most/least profitable symbols
- **Volatility**: Performance in different volatility regimes
- **Volume**: Performance with different volume levels

### Signal Analysis

- **Signal Accuracy**: Accuracy by signal type
- **Exit Reasons**: Performance by exit reason
- **Duration Analysis**: Win/loss duration patterns
- **Confidence Levels**: Performance by signal confidence

## 💾 Data Persistence

### JSON Output Format

All backtest results are saved in detailed JSON format:

```json
{
  "config": {
    /* Backtest configuration */
  },
  "results": {
    /* Comprehensive results */
  },
  "trades": [
    /* Array of all trades */
  ],
  "portfolio_history": [
    /* Portfolio state over time */
  ],
  "status": {
    /* Backtest status */
  },
  "metadata": {
    /* Additional metadata */
  }
}
```

### File Naming

- Format: `backtest_results_{strategy_name}_{backtest_id}.json`
- Example: `backtest_results_simple_adx_1h_550e8400-e29b-41d4-a716-446655440000.json`

## 🔄 Integration with Existing System

The backtest system integrates seamlessly with your existing trading system:

1. **Uses existing data manager** for historical data
2. **Leverages existing strategies** (SimpleADXStrategy)
3. **Loads from token loader** for symbol management
4. **Follows same authentication** flow
5. **Maintains same data formats**

## 🚀 Advanced Features

### Real-time Monitoring

- Live progress tracking
- Current PnL updates
- Drawdown monitoring
- Trade count updates

### Portfolio Tracking

- Real-time portfolio value
- Open positions tracking
- Margin usage monitoring
- Risk metrics calculation

### Comparative Analysis

- Compare multiple strategies
- Side-by-side performance metrics
- Statistical significance testing
- Performance ranking

## 📝 Example Output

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

------------------------------
📈 PERFORMANCE METRICS
   Sharpe Ratio: 1.85
   Sortino Ratio: 2.34
   Calmar Ratio: 2.38
   Expectancy: 268.89
   Recovery Factor: 2.31

🏆 OVERALL PERFORMANCE: EXCELLENT
✅ Strategy is PROFITABLE with 12.10% return
```

## 🛡️ Risk Management

### Built-in Controls

- **Position Sizing**: Based on risk per trade
- **Stop Loss**: Automatic stop loss execution
- **Take Profit**: Automatic profit taking
- **Max Trades**: Limit concurrent positions
- **Max Position Size**: Limit individual position size

### Risk Monitoring

- **Real-time Drawdown**: Current drawdown tracking
- **VaR Calculation**: Value at Risk monitoring
- **Correlation Risk**: Portfolio correlation analysis
- **Leverage Monitoring**: Current leverage tracking

## 🔧 Customization

### Adding New Strategies

1. Implement the strategy interface
2. Add to strategy factory
3. Configure parameters
4. Run backtest

### Custom Metrics

- Add new performance metrics
- Implement custom risk measures
- Create specialized analysis
- Extend reporting

### Data Sources

- Support multiple data sources
- Custom data loaders
- Real-time data integration
- Historical data management

## 📚 API Reference

### BacktestEngine

- `new(config)` - Create new engine
- `run_backtest()` - Run complete backtest
- `get_status()` - Get current status
- `stop()` - Stop running backtest

### BacktestConfig

- Configure all backtest parameters
- Set risk management rules
- Define strategy parameters
- Control data sources

### BacktestResults

- Access all performance metrics
- Get trade details
- Analyze portfolio history
- Export data

## 🐛 Troubleshooting

### Common Issues

1. **No historical data**: Ensure data is downloaded first
2. **Memory issues**: Reduce symbols or time period
3. **Slow performance**: Increase warmup periods
4. **Invalid configuration**: Check parameter ranges

### Debug Mode

Enable debug logging for detailed information:

```bash
RUST_LOG=debug cargo run --bin backtest_runner
```

## 📈 Future Enhancements

### Planned Features

- **Machine Learning Integration**: ML-based strategy optimization
- **Real-time Backtesting**: Live strategy testing
- **Multi-timeframe Analysis**: Multiple timeframe strategies
- **Advanced Risk Models**: Sophisticated risk management
- **Web Interface**: Browser-based backtest management
- **Cloud Integration**: Cloud-based backtesting
- **API Endpoints**: REST API for backtest management

### Performance Improvements

- **Parallel Processing**: Multi-threaded backtesting
- **Memory Optimization**: Efficient data structures
- **Caching**: Intelligent data caching
- **Compression**: Data compression for storage

## 🤝 Contributing

1. Fork the repository
2. Create feature branch
3. Implement changes
4. Add tests
5. Submit pull request

## 📄 License

This project is licensed under the MIT License - see the LICENSE file for details.

## 🙏 Acknowledgments

- Built on top of the existing Zerodha Kite Rust trading system
- Uses chrono for date/time handling
- Leverages serde for JSON serialization
- Integrates with existing data management system


