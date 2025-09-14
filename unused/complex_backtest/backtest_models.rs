use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use std::collections::HashMap;

/// Represents a single trade entry with all possible values
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeEntry {
    pub trade_id: String,
    pub symbol: String,
    pub instrument_token: u64,
    pub action: String, // "BUY" or "SELL"
    pub entry_price: f64,
    pub entry_time: DateTime<Utc>,
    pub quantity: u64,
    pub strategy_name: String,
    pub signal_confidence: f64,
    pub signal_reason: String,
    pub signal_metadata: HashMap<String, serde_json::Value>,
    pub market_conditions: MarketConditions,
    pub technical_indicators: TechnicalIndicators,
}

/// Represents a trade exit with all possible values
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeExit {
    pub trade_id: String,
    pub exit_price: f64,
    pub exit_time: DateTime<Utc>,
    pub exit_reason: String, // "TAKE_PROFIT", "STOP_LOSS", "SIGNAL_EXIT", "MANUAL"
    pub exit_metadata: HashMap<String, serde_json::Value>,
    pub market_conditions: MarketConditions,
    pub technical_indicators: TechnicalIndicators,
}

/// Represents a complete trade with entry and exit
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompleteTrade {
    pub trade_id: String,
    pub symbol: String,
    pub instrument_token: u64,
    pub entry: Option<TradeEntry>,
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
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    
    // Dynamic risk management fields
    pub dynamic_stop_loss: Option<f64>,
    pub dynamic_take_profit: Option<f64>,
    pub atr_at_entry: Option<f64>,
    pub volatility_at_entry: Option<f64>,
    pub trend_strength_at_entry: Option<f64>,
    pub support_level_at_entry: Option<f64>,
    pub resistance_level_at_entry: Option<f64>,
}

/// Trade status enumeration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TradeStatus {
    Open,
    Closed,
    Cancelled,
    Expired,
}

/// Market conditions at the time of trade
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketConditions {
    pub market_hour: u8, // 0-23
    pub market_minute: u8, // 0-59
    pub is_market_open: bool,
    pub volatility: f64, // Calculated volatility
    pub volume_ratio: f64, // Current volume / average volume
    pub trend_direction: String, // "UP", "DOWN", "SIDEWAYS"
    pub market_sentiment: String, // "BULLISH", "BEARISH", "NEUTRAL"
}

/// Technical indicators at the time of trade
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TechnicalIndicators {
    pub adx: Option<f64>,
    pub rsi: Option<f64>,
    pub sma_20: Option<f64>,
    pub sma_50: Option<f64>,
    pub ema_12: Option<f64>,
    pub ema_26: Option<f64>,
    pub macd: Option<f64>,
    pub macd_signal: Option<f64>,
    pub macd_histogram: Option<f64>,
    pub bollinger_upper: Option<f64>,
    pub bollinger_middle: Option<f64>,
    pub bollinger_lower: Option<f64>,
    pub stochastic_k: Option<f64>,
    pub stochastic_d: Option<f64>,
    pub williams_r: Option<f64>,
    pub atr: Option<f64>,
    pub vwap: Option<f64>,
    pub obv: Option<f64>,
    pub custom_indicators: HashMap<String, f64>,
}

/// Overall backtest results and statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BacktestResults {
    pub backtest_id: String,
    pub strategy_name: String,
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub total_trades: u32,
    pub winning_trades: u32,
    pub losing_trades: u32,
    pub win_rate: f64,
    pub total_pnl: f64,
    pub total_commission: f64,
    pub net_pnl: f64,
    pub gross_profit: f64,
    pub gross_loss: f64,
    pub profit_factor: f64,
    pub average_win: f64,
    pub average_loss: f64,
    pub largest_win: f64,
    pub largest_loss: f64,
    pub max_drawdown: f64,
    pub max_drawdown_percentage: f64,
    pub max_consecutive_wins: u32,
    pub max_consecutive_losses: u32,
    pub average_trade_duration_minutes: f64,
    pub sharpe_ratio: f64,
    pub sortino_ratio: f64,
    pub calmar_ratio: f64,
    pub risk_reward_ratio: f64,
    pub expectancy: f64,
    pub recovery_factor: f64,
    pub trades_per_day: f64,
    pub symbols_traded: Vec<String>,
    pub monthly_returns: HashMap<String, f64>, // "2024-01" -> return
    pub daily_returns: Vec<DailyReturn>,
    pub trade_analysis: TradeAnalysis,
    pub performance_metrics: PerformanceMetrics,
    pub created_at: DateTime<Utc>,
}

/// Daily return data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DailyReturn {
    pub date: String, // YYYY-MM-DD
    pub pnl: f64,
    pub trades: u32,
    pub win_rate: f64,
    pub cumulative_pnl: f64,
}

/// Detailed trade analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeAnalysis {
    pub best_trading_hour: u8,
    pub worst_trading_hour: u8,
    pub best_trading_day: String, // "MONDAY", "TUESDAY", etc.
    pub worst_trading_day: String,
    pub most_profitable_symbol: String,
    pub least_profitable_symbol: String,
    pub average_winning_trade_duration: f64,
    pub average_losing_trade_duration: f64,
    pub signal_accuracy: HashMap<String, f64>, // signal_reason -> accuracy
    pub exit_reason_analysis: HashMap<String, ExitReasonStats>,
    pub volatility_analysis: VolatilityAnalysis,
    pub volume_analysis: VolumeAnalysis,
}

/// Exit reason statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExitReasonStats {
    pub count: u32,
    pub win_rate: f64,
    pub average_pnl: f64,
    pub total_pnl: f64,
}

/// Volatility analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VolatilityAnalysis {
    pub low_volatility_trades: TradeStats,
    pub medium_volatility_trades: TradeStats,
    pub high_volatility_trades: TradeStats,
}

/// Volume analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VolumeAnalysis {
    pub low_volume_trades: TradeStats,
    pub medium_volume_trades: TradeStats,
    pub high_volume_trades: TradeStats,
}

/// Trade statistics for analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeStats {
    pub count: u32,
    pub win_rate: f64,
    pub average_pnl: f64,
    pub total_pnl: f64,
    pub average_duration: f64,
}

/// Performance metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceMetrics {
    pub total_return: f64,
    pub annualized_return: f64,
    pub volatility: f64,
    pub sharpe_ratio: f64,
    pub sortino_ratio: f64,
    pub calmar_ratio: f64,
    pub max_drawdown: f64,
    pub max_drawdown_duration_days: u32,
    pub var_95: f64, // Value at Risk 95%
    pub var_99: f64, // Value at Risk 99%
    pub cvar_95: f64, // Conditional Value at Risk 95%
    pub cvar_99: f64, // Conditional Value at Risk 99%
    pub skewness: f64,
    pub kurtosis: f64,
    pub information_ratio: f64,
    pub treynor_ratio: f64,
    pub jensen_alpha: f64,
    pub beta: f64,
}

/// Backtest configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BacktestConfig {
    pub strategy_name: String,
    pub start_date: DateTime<Utc>,
    pub end_date: DateTime<Utc>,
    pub initial_capital: f64,
    pub commission_per_trade: f64,
    pub slippage_per_trade: f64,
    pub max_position_size: f64,
    pub risk_per_trade: f64,
    pub stop_loss_percentage: f64,
    pub take_profit_percentage: f64,
    pub symbols: Vec<String>,
    pub timeframe: String, // "1H", "1D", etc.
    pub warmup_periods: u32,
    pub max_open_trades: u32,
    pub enable_paper_trading: bool,
    pub custom_parameters: HashMap<String, serde_json::Value>,
}

/// Real-time backtest status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BacktestStatus {
    pub backtest_id: String,
    pub status: BacktestStatusType,
    pub progress_percentage: f64,
    pub current_date: DateTime<Utc>,
    pub processed_trades: u32,
    pub current_pnl: f64,
    pub current_drawdown: f64,
    pub estimated_completion: Option<DateTime<Utc>>,
    pub last_update: DateTime<Utc>,
}

/// Backtest status types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum BacktestStatusType {
    NotStarted,
    InProgress,
    Paused,
    Completed,
    Failed,
    Cancelled,
}

/// Portfolio state during backtest
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortfolioState {
    pub timestamp: DateTime<Utc>,
    pub cash: f64,
    pub total_value: f64,
    pub open_positions: Vec<CompleteTrade>,
    pub daily_pnl: f64,
    pub cumulative_pnl: f64,
    pub drawdown: f64,
    pub drawdown_percentage: f64,
    pub margin_used: f64,
    pub available_margin: f64,
    pub risk_metrics: RiskMetrics,
}

/// Risk metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskMetrics {
    pub var_95: f64,
    pub var_99: f64,
    pub expected_shortfall: f64,
    pub maximum_leverage: f64,
    pub current_leverage: f64,
    pub portfolio_beta: f64,
    pub portfolio_volatility: f64,
    pub correlation_risk: f64,
}

/// Backtest data storage structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BacktestData {
    pub config: BacktestConfig,
    pub results: BacktestResults,
    pub trades: Vec<CompleteTrade>,
    pub portfolio_history: Vec<PortfolioState>,
    pub status: BacktestStatus,
    pub metadata: BacktestMetadata,
}

/// Backtest metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BacktestMetadata {
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: String,
    pub data_source: String,
    pub strategy_version: String,
    pub notes: Option<String>,
    pub tags: Vec<String>,
}

impl Default for TechnicalIndicators {
    fn default() -> Self {
        Self {
            adx: None,
            rsi: None,
            sma_20: None,
            sma_50: None,
            ema_12: None,
            ema_26: None,
            macd: None,
            macd_signal: None,
            macd_histogram: None,
            bollinger_upper: None,
            bollinger_middle: None,
            bollinger_lower: None,
            stochastic_k: None,
            stochastic_d: None,
            williams_r: None,
            atr: None,
            vwap: None,
            obv: None,
            custom_indicators: HashMap::new(),
        }
    }
}

impl Default for MarketConditions {
    fn default() -> Self {
        Self {
            market_hour: 0,
            market_minute: 0,
            is_market_open: false,
            volatility: 0.0,
            volume_ratio: 1.0,
            trend_direction: "UNKNOWN".to_string(),
            market_sentiment: "NEUTRAL".to_string(),
        }
    }
}

impl CompleteTrade {
    pub fn new(trade_id: String, symbol: String, instrument_token: u64, entry: TradeEntry) -> Self {
        Self {
            trade_id,
            symbol,
            instrument_token,
            entry: Some(entry),
            exit: None,
            status: TradeStatus::Open,
            duration_minutes: None,
            pnl: None,
            pnl_percentage: None,
            max_profit: None,
            max_loss: None,
            max_drawdown: None,
            max_drawdown_percentage: None,
            risk_reward_ratio: None,
            commission: 0.0,
            net_pnl: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            
            // Dynamic risk management fields
            dynamic_stop_loss: None,
            dynamic_take_profit: None,
            atr_at_entry: None,
            volatility_at_entry: None,
            trend_strength_at_entry: None,
            support_level_at_entry: None,
            resistance_level_at_entry: None,
        }
    }

    pub fn close_trade(&mut self, exit: TradeExit) {
        self.exit = Some(exit);
        self.status = TradeStatus::Closed;
        self.updated_at = Utc::now();
        
        if let Some(entry) = &self.entry {
            if let Some(exit) = &self.exit {
                // Calculate duration
                self.duration_minutes = Some(
                    exit.exit_time.signed_duration_since(entry.entry_time).num_minutes() as u64
                );
                
                // Calculate PnL
                let price_diff = if entry.action == "BUY" {
                    exit.exit_price - entry.entry_price
                } else {
                    entry.entry_price - exit.exit_price
                };
                
                self.pnl = Some(price_diff * entry.quantity as f64);
                self.pnl_percentage = Some((price_diff / entry.entry_price) * 100.0);
                self.net_pnl = Some(self.pnl.unwrap() - self.commission);
            }
        }
    }

    pub fn update_max_profit_loss(&mut self, current_price: f64) {
        if let Some(entry) = &self.entry {
            let price_diff = if entry.action == "BUY" {
                current_price - entry.entry_price
            } else {
                entry.entry_price - current_price
            };
            
            let current_pnl = price_diff * entry.quantity as f64;
            
            // Update max profit
            if let Some(max_profit) = self.max_profit {
                if current_pnl > max_profit {
                    self.max_profit = Some(current_pnl);
                }
            } else {
                self.max_profit = Some(current_pnl);
            }
            
            // Update max loss
            if let Some(max_loss) = self.max_loss {
                if current_pnl < max_loss {
                    self.max_loss = Some(current_pnl);
                }
            } else {
                self.max_loss = Some(current_pnl);
            }
            
            // Update max drawdown
            if let Some(max_profit) = self.max_profit {
                let drawdown = max_profit - current_pnl;
                if let Some(max_drawdown) = self.max_drawdown {
                    if drawdown > max_drawdown {
                        self.max_drawdown = Some(drawdown);
                        self.max_drawdown_percentage = Some((drawdown / max_profit) * 100.0);
                    }
                } else {
                    self.max_drawdown = Some(drawdown);
                    self.max_drawdown_percentage = Some((drawdown / max_profit) * 100.0);
                }
            }
        }
    }
}
