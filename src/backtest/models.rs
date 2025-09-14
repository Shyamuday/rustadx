use serde::{Serialize, Deserialize};
use chrono::{DateTime, Utc};
use crate::data_models::CandleData;
use std::collections::HashMap;

/// Core backtest data models

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BacktestResults {
    pub backtest_id: String,
    pub strategy_name: String,
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub config: BacktestConfig,
    pub performance: PerformanceMetrics,
    pub trades: Vec<Trade>,
    pub daily_pnl: Vec<DailyPnL>,
    pub symbol_performance: HashMap<String, SymbolPerformance>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BacktestConfig {
    pub strategy_name: String,
    pub start_date: DateTime<Utc>,
    pub end_date: DateTime<Utc>,
    pub initial_capital: f64,
    pub symbols: Vec<String>,
    pub timeframe: String,
    pub commission_per_trade: f64,
    pub slippage_percentage: f64,
    pub max_position_size: f64,
    pub risk_per_trade: f64,
    pub max_concurrent_trades: u32,
    pub strategy_parameters: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceMetrics {
    pub total_return: f64,
    pub annualized_return: f64,
    pub sharpe_ratio: f64,
    pub sortino_ratio: f64,
    pub max_drawdown: f64,
    pub max_drawdown_duration_days: i64,
    pub win_rate: f64,
    pub profit_factor: f64,
    pub total_trades: u32,
    pub winning_trades: u32,
    pub losing_trades: u32,
    pub average_win: f64,
    pub average_loss: f64,
    pub largest_win: f64,
    pub largest_loss: f64,
    pub average_trade_duration_hours: f64,
    pub total_commission: f64,
    pub net_pnl: f64,
    pub gross_pnl: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trade {
    pub id: String,
    pub symbol: String,
    pub side: TradeSide,
    pub entry_time: DateTime<Utc>,
    pub exit_time: Option<DateTime<Utc>>,
    pub entry_price: f64,
    pub exit_price: Option<f64>,
    pub quantity: f64,
    pub commission: f64,
    pub slippage: f64,
    pub pnl: f64,
    pub pnl_percentage: f64,
    pub status: TradeStatus,
    pub exit_reason: Option<String>,
    pub strategy_signals: Vec<String>,
    
    // Enhanced parameters based on trend strength
    pub profit_target: f64,
    pub stop_loss: f64,
    pub max_duration_hours: u32,
    pub position_size: f64,
    pub trend_strength: String,
    pub adx_value: f64,
    pub plus_di: f64,
    pub minus_di: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TradeSide {
    Long,
    Short,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum TradeStatus {
    Open,
    Closed,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DailyPnL {
    pub date: DateTime<Utc>,
    pub daily_pnl: f64,
    pub cumulative_pnl: f64,
    pub portfolio_value: f64,
    pub drawdown: f64,
    pub trades_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SymbolPerformance {
    pub symbol: String,
    pub total_trades: u32,
    pub winning_trades: u32,
    pub total_pnl: f64,
    pub win_rate: f64,
    pub average_trade_duration_hours: f64,
    pub largest_win: f64,
    pub largest_loss: f64,
}

#[derive(Debug, Clone)]
pub struct BacktestContext {
    pub current_time: DateTime<Utc>,
    pub portfolio_value: f64,
    pub cash: f64,
    pub positions: HashMap<String, Position>,
    pub open_trades: Vec<Trade>,
    pub candle_data: HashMap<String, Vec<CandleData>>,
    pub candle_indices: HashMap<String, usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Position {
    pub symbol: String,
    pub quantity: f64,
    pub average_price: f64,
    pub market_value: f64,
    pub unrealized_pnl: f64,
    pub side: TradeSide,
}

// MarketData is now defined in simple_adx_strategy.rs
// This avoids conflicts between different MarketData definitions

#[derive(Debug, Clone)]
pub enum Signal {
    Buy {
        symbol: String,
        price: Option<f64>,
        quantity: f64,
        reason: String,
    },
    Sell {
        symbol: String,
        price: Option<f64>,
        quantity: f64,
        reason: String,
    },
    Hold {
        symbol: String,
        reason: String,
    },
}

impl Default for BacktestConfig {
    fn default() -> Self {
        Self {
            strategy_name: "default_strategy".to_string(),
            start_date: Utc::now() - chrono::Duration::days(30),
            end_date: Utc::now(),
            initial_capital: 100000.0,
            symbols: Vec::new(),
            timeframe: "1H".to_string(),
            commission_per_trade: 20.0,
            slippage_percentage: 0.1,
            max_position_size: 10000.0,
            risk_per_trade: 0.02,
            max_concurrent_trades: 5,
            strategy_parameters: HashMap::new(),
        }
    }
}
