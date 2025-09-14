# Zerodha Kite Automated Trading System

A fully automated, event-driven trading system built in Rust that integrates with Zerodha Kite API for real-time market data and automated trading decisions.

## Features

- **Event-Driven Architecture**: Real-time event processing for market data, order updates, and system events
- **Automated Trading**: Multiple trading strategies with automatic execution
- **Risk Management**: Built-in risk controls and position monitoring
- **Real-time Data**: WebSocket integration for live market data
- **Paper Trading**: Safe testing mode before live trading
- **Multiple Strategies**: Moving Average Crossover, RSI, and easily extensible strategy framework

## Architecture

The system is built with a modular, event-driven architecture:

```
┌─────────────────┐    ┌─────────────────┐    ┌─────────────────┐
│   WebSocket     │───▶│   Event Bus     │───▶│ Trading Engine  │
│  (Live Data)    │    │ (Event Router)  │    │ (Decision Core) │
└─────────────────┘    └─────────────────┘    └─────────────────┘
                                │                        │
                                ▼                        ▼
                       ┌─────────────────┐    ┌─────────────────┐
                       │  Risk Manager   │    │ Strategy Manager│
                       │ (Risk Controls) │    │ (Trading Logic) │
                       └─────────────────┘    └─────────────────┘
```

## Components

### 1. Event System (`events.rs`)

- Centralized event bus for all system communications
- Handles market events, trading signals, and system events
- Asynchronous event processing

### 2. Trading Engine (`trading_engine.rs`)

- Main orchestrator of the trading system
- Coordinates between all components
- Manages the automated trading loop

### 3. API Integration (`api.rs`)

- Complete Zerodha Kite API integration
- Handles authentication, orders, positions, quotes
- Error handling and retry logic

### 4. WebSocket (`websocket.rs`)

- Real-time market data streaming
- Automatic reconnection handling
- Live quote updates

### 5. Trading Strategies (`strategies.rs`)

- **Moving Average Crossover**: Golden/Death cross detection
- **RSI Strategy**: Overbought/Oversold signals
- Extensible strategy framework for easy addition of new strategies

### 6. Risk Management (`risk_manager.rs`)

- Position size calculation
- Daily trade limits
- Loss limits and stop-loss management
- Real-time risk monitoring

## Configuration

The system uses your real Zerodha credentials:

```rust
api_key: "1urf6ofjq7ahd52t"
api_secret: "13kjztc6zx9zjx5ch2cxl6v77lz5uprm"
base_url: "https://api.kite.trade"
websocket_url: "wss://ws.kite.trade/websocket"
```

## Trading Configuration

Default risk parameters (configurable in `TradingConfig`):

- **Max Position Size**: ₹1,00,000
- **Max Daily Loss**: ₹5,000
- **Max Daily Trades**: 50
- **Risk Per Trade**: 2%
- **Stop Loss**: 2%
- **Take Profit**: 4%
- **Paper Trading**: Enabled by default

## Setup and Usage

### Prerequisites

1. Rust 1.70+ installed
2. Valid Zerodha Kite API credentials
3. Access token (obtained through OAuth flow)

### Installation

```bash
# Clone the repository
git clone <repository-url>
cd zerodha-kite-rust

# Build the project
cargo build --release

# Run the system
cargo run
```

### Authentication

1. The system will display a login URL
2. Visit the URL and complete OAuth authentication
3. Copy the request token from the callback URL
4. Update the `access_token` in `credentials.rs`

### Running the System

```bash
# Start the automated trading system
cargo run

# The system will:
# 1. Authenticate with Zerodha
# 2. Subscribe to live market data
# 3. Start running trading strategies
# 4. Execute trades automatically (in paper mode by default)
```

## Event-Driven Features

### Market Events

- Real-time quote updates
- Order status changes
- Position updates
- Market open/close notifications

### Trading Signals

- Buy/Sell/Hold signals from strategies
- Automatic signal validation
- Risk-adjusted position sizing

### System Events

- Risk limit breaches
- Strategy triggers
- Order executions
- Error notifications

## Safety Features

1. **Paper Trading Mode**: Default mode for safe testing
2. **Risk Limits**: Multiple layers of risk protection
3. **Position Monitoring**: Real-time position tracking
4. **Error Handling**: Comprehensive error management
5. **Logging**: Detailed logging for monitoring and debugging

## Strategy Development

To add a new trading strategy:

```rust
#[async_trait]
impl TradingStrategy for YourStrategy {
    async fn analyze(&mut self, quote: &Quote, historical_data: &[f64]) -> Result<Option<TradingSignal>> {
        // Your strategy logic here
        // Return Some(signal) or None
    }

    fn name(&self) -> &str { "Your Strategy Name" }
    fn is_enabled(&self) -> bool { self.enabled }
    fn set_enabled(&mut self, enabled: bool) { self.enabled = enabled; }
}
```

## Monitoring

The system provides comprehensive logging and monitoring:

- Real-time status updates
- Risk metrics tracking
- Strategy performance monitoring
- Order execution logs
- Error tracking and alerts

## Important Notes

⚠️ **This system uses real trading credentials and can execute real trades. Always test thoroughly in paper trading mode before enabling live trading.**

⚠️ **Trading involves risk. The system includes risk management features, but you should understand the risks before using it with real money.**

⚠️ **Keep your API credentials secure and never share them.**

## License

This project is for educational and personal use. Please ensure compliance with Zerodha's terms of service and applicable regulations.

## Support

For issues or questions, please check the logs and ensure all dependencies are properly installed. The system is designed to be self-monitoring and will log any issues it encounters.




