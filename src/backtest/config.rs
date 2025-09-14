use super::models::BacktestConfig;
use chrono::{DateTime, Utc, Duration};
use std::collections::HashMap;
use serde_json::Value;

/// Configuration builder for backtests
pub struct BacktestConfigBuilder {
    config: BacktestConfig,
}

impl BacktestConfigBuilder {
    pub fn new(strategy_name: &str) -> Self {
        Self {
            config: BacktestConfig {
                strategy_name: strategy_name.to_string(),
                ..Default::default()
            }
        }
    }

    pub fn date_range(mut self, start: DateTime<Utc>, end: DateTime<Utc>) -> Self {
        self.config.start_date = start;
        self.config.end_date = end;
        self
    }

    pub fn last_days(mut self, days: i64) -> Self {
        self.config.end_date = Utc::now();
        self.config.start_date = Utc::now() - Duration::days(days);
        self
    }

    pub fn capital(mut self, initial_capital: f64) -> Self {
        self.config.initial_capital = initial_capital;
        self
    }

    pub fn symbols(mut self, symbols: Vec<String>) -> Self {
        self.config.symbols = symbols;
        self
    }

    pub fn timeframe(mut self, timeframe: &str) -> Self {
        self.config.timeframe = timeframe.to_string();
        self
    }

    pub fn commission(mut self, commission_per_trade: f64) -> Self {
        self.config.commission_per_trade = commission_per_trade;
        self
    }

    pub fn slippage(mut self, slippage_percentage: f64) -> Self {
        self.config.slippage_percentage = slippage_percentage;
        self
    }

    pub fn risk_per_trade(mut self, risk_percentage: f64) -> Self {
        self.config.risk_per_trade = risk_percentage;
        self
    }

    pub fn max_position_size(mut self, max_size: f64) -> Self {
        self.config.max_position_size = max_size;
        self
    }

    pub fn max_concurrent_trades(mut self, max_trades: u32) -> Self {
        self.config.max_concurrent_trades = max_trades;
        self
    }

    pub fn parameter<T: Into<Value>>(mut self, key: &str, value: T) -> Self {
        self.config.strategy_parameters.insert(key.to_string(), value.into());
        self
    }

    pub fn parameters(mut self, params: HashMap<String, Value>) -> Self {
        self.config.strategy_parameters = params;
        self
    }

    pub fn build(self) -> BacktestConfig {
        self.config
    }
}

/// Pre-defined configuration templates
pub struct ConfigTemplates;

impl ConfigTemplates {
    /// Quick day trading configuration
    pub fn day_trading(strategy_name: &str) -> BacktestConfigBuilder {
        BacktestConfigBuilder::new(strategy_name)
            .last_days(7)
            .capital(50000.0)
            .commission(15.0)
            .slippage(0.05)
            .risk_per_trade(0.01)
            .max_concurrent_trades(3)
            .timeframe("1H")
    }

    /// Swing trading configuration
    pub fn swing_trading(strategy_name: &str) -> BacktestConfigBuilder {
        BacktestConfigBuilder::new(strategy_name)
            .last_days(30)
            .capital(100000.0)
            .commission(20.0)
            .slippage(0.1)
            .risk_per_trade(0.02)
            .max_concurrent_trades(5)
            .timeframe("1H")
    }

    /// Conservative long-term configuration
    pub fn conservative(strategy_name: &str) -> BacktestConfigBuilder {
        BacktestConfigBuilder::new(strategy_name)
            .last_days(90)
            .capital(200000.0)
            .commission(25.0)
            .slippage(0.15)
            .risk_per_trade(0.015)
            .max_concurrent_trades(10)
            .timeframe("1H")
    }

    /// Quick test configuration (limited symbols and time)
    pub fn quick_test(strategy_name: &str) -> BacktestConfigBuilder {
        BacktestConfigBuilder::new(strategy_name)
            .last_days(3)
            .capital(25000.0)
            .commission(10.0)
            .slippage(0.05)
            .risk_per_trade(0.02)
            .max_concurrent_trades(2)
            .timeframe("1H")
    }

    /// Full historical data configuration - uses all available data
    pub fn full_historical(strategy_name: &str) -> BacktestConfigBuilder {
        BacktestConfigBuilder::new(strategy_name)
            .date_range(
                DateTime::parse_from_rfc3339("2025-08-01T00:00:00Z").unwrap().with_timezone(&Utc),
                Utc::now()
            )
            .capital(100000.0)
            .commission(20.0)
            .slippage(0.1)
            .risk_per_trade(0.02)
            .max_concurrent_trades(5)
            .timeframe("1H")
    }
}
