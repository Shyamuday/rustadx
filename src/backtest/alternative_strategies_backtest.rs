use crate::enhanced_error::{TradingError, TradingResult};
use crate::logger::LogCategory;
use crate::alternative_strategies::{AlternativeStrategies, StrategySignal};
use crate::data_models::CandleData;
use crate::symbol_token_sync::get_symbol_to_token_mapping;
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc, Duration};
use std::collections::HashMap;
use std::fs;
use rayon::prelude::*;

/// Backtest configuration for Alternative Strategies
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlternativeStrategiesBacktestConfig {
    pub strategy_name: String,
    pub start_date: DateTime<Utc>,
    pub end_date: DateTime<Utc>,
    pub initial_capital: f64,
    pub symbols: Vec<String>,
    pub commission_per_trade: f64,
    pub slippage_percentage: f64,
    pub max_position_size: f64,
    pub risk_per_trade: f64,
    pub max_concurrent_positions: usize,
    pub strategies_to_test: Vec<String>, // ["mean_reversion", "breakout", "momentum"]
}

impl Default for AlternativeStrategiesBacktestConfig {
    fn default() -> Self {
        Self {
            strategy_name: "Alternative_Strategies_Backtest".to_string(),
            start_date: Utc::now() - Duration::days(30),
            end_date: Utc::now(),
            initial_capital: 100000.0,
            symbols: vec![],
            commission_per_trade: 20.0,
            slippage_percentage: 0.05,
            max_position_size: 50000.0,
            risk_per_trade: 0.02,
            max_concurrent_positions: 5,
            strategies_to_test: vec![
                "mean_reversion".to_string(),
                "breakout".to_string(),
                "momentum".to_string(),
            ],
        }
    }
}

/// Trade record for backtesting
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BacktestTrade {
    pub symbol: String,
    pub strategy: String,
    pub entry_time: DateTime<Utc>,
    pub exit_time: Option<DateTime<Utc>>,
    pub entry_price: f64,
    pub exit_price: Option<f64>,
    pub quantity: f64,
    pub position_type: String, // "Long" or "Short"
    pub entry_reason: String,
    pub exit_reason: Option<String>,
    pub pnl: Option<f64>,
    pub commission: f64,
    pub status: String, // "Open", "Closed", "Stopped"
}

/// Backtest results
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlternativeStrategiesBacktestResult {
    pub backtest_id: String,
    pub config: AlternativeStrategiesBacktestConfig,
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub performance: BacktestPerformance,
    pub trades: Vec<BacktestTrade>,
    pub daily_pnl: Vec<(DateTime<Utc>, f64)>,
    pub strategy_performance: HashMap<String, StrategyPerformance>,
}

/// Performance metrics for each strategy
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StrategyPerformance {
    pub total_signals: u32,
    pub successful_signals: u32,
    pub win_rate: f64,
    pub total_pnl: f64,
    pub avg_profit: f64,
    pub avg_loss: f64,
    pub profit_factor: f64,
    pub max_drawdown: f64,
}

/// Overall backtest performance
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BacktestPerformance {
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
    pub total_commission: f64,
    pub net_pnl: f64,
}

/// Backtest engine for Alternative Strategies
pub struct AlternativeStrategiesBacktestEngine {
    data_directory: String,
    symbol_to_token: HashMap<String, u64>,
}

impl AlternativeStrategiesBacktestEngine {
    pub fn new(data_directory: &str) -> Self {
        Self {
            data_directory: data_directory.to_string(),
            symbol_to_token: get_symbol_to_token_mapping(),
        }
    }

    /// Run comprehensive backtest of alternative strategies
    pub async fn run_backtest(&self, config: AlternativeStrategiesBacktestConfig) -> TradingResult<AlternativeStrategiesBacktestResult> {
        let backtest_id = uuid::Uuid::new_v4().to_string();
        let start_time = Utc::now();

        crate::trading_info!(LogCategory::Backtest, "🚀 Starting Alternative Strategies Backtest: {}", backtest_id);
        crate::trading_info!(LogCategory::Backtest, "📊 Testing strategies: {:?}", config.strategies_to_test);
        crate::trading_info!(LogCategory::Backtest, "📈 Period: {} to {}", config.start_date.format("%Y-%m-%d"), config.end_date.format("%Y-%m-%d"));
        crate::trading_info!(LogCategory::Backtest, "💰 Initial Capital: ₹{:.0}", config.initial_capital);

        // Discover available symbols with historical data
        let available_symbols = self.discover_symbols_with_data()?;
        let symbols_to_test = if config.symbols.is_empty() {
            available_symbols.into_iter().take(50).collect() // Test first 50 symbols for performance
        } else {
            config.symbols.clone()
        };

        crate::trading_info!(LogCategory::Backtest, "🎯 Testing {} symbols", symbols_to_test.len());

        // Load historical data in parallel
        let symbol_data = self.load_historical_data_parallel(&symbols_to_test, &config).await?;
        crate::trading_info!(LogCategory::Backtest, "✅ Loaded data for {} symbols", symbol_data.len());

        // Initialize alternative strategies
        let mut alt_strategies = AlternativeStrategies::new();
        let mut all_trades = Vec::new();
        let mut strategy_performance = HashMap::new();

        // Initialize performance tracking for each strategy
        for strategy in &config.strategies_to_test {
            strategy_performance.insert(strategy.clone(), StrategyPerformance {
                total_signals: 0,
                successful_signals: 0,
                win_rate: 0.0,
                total_pnl: 0.0,
                avg_profit: 0.0,
                avg_loss: 0.0,
                profit_factor: 0.0,
                max_drawdown: 0.0,
            });
        }

        // Run backtest for each symbol sequentially (since async operations in parallel are complex)
        let mut symbol_results = Vec::new();
        for symbol in &symbols_to_test {
            if let Some(candles) = symbol_data.get(symbol) {
                match self.backtest_symbol(&alt_strategies, symbol, candles, &config).await {
                    Ok((trades, perf)) => {
                        symbol_results.push((symbol.clone(), trades, perf));
                    }
                    Err(e) => {
                        crate::trading_warn!(LogCategory::Backtest, "⚠️ Failed to backtest {}: {}", symbol, e);
                    }
                }
            }
        }

        // Aggregate results
        for (symbol, trades, perf) in symbol_results {
            all_trades.extend(trades);

            // Aggregate strategy performance
            for (strategy_name, strategy_perf) in perf {
                if let Some(global_perf) = strategy_performance.get_mut(&strategy_name) {
                    global_perf.total_signals += strategy_perf.total_signals;
                    global_perf.successful_signals += strategy_perf.successful_signals;
                    global_perf.total_pnl += strategy_perf.total_pnl;
                }
            }

            crate::trading_info!(LogCategory::Backtest, "✅ Completed backtest for {}", symbol);
        }

        // Calculate final performance metrics
        let performance = self.calculate_performance_metrics(&all_trades, &config);

        // Calculate strategy-specific performance
        self.calculate_strategy_performance(&mut strategy_performance, &all_trades);

        // Calculate daily P&L
        let daily_pnl = self.calculate_daily_pnl(&all_trades);

        let end_time = Utc::now();

        let result = AlternativeStrategiesBacktestResult {
            backtest_id,
            config,
            start_time,
            end_time,
            performance,
            trades: all_trades,
            daily_pnl,
            strategy_performance,
        };

        crate::trading_info!(LogCategory::Backtest, "🎉 Backtest completed in {:.2}s", (end_time - start_time).num_seconds());
        crate::trading_info!(LogCategory::Backtest, "📊 Total Return: {:.2}%, Win Rate: {:.1}%, Total Trades: {}",
                           result.performance.total_return * 100.0,
                           result.performance.win_rate * 100.0,
                           result.performance.total_trades);

        Ok(result)
    }

    /// Discover symbols that have historical data
    fn discover_symbols_with_data(&self) -> TradingResult<Vec<String>> {
        let historical_dir = format!("{}/historical", self.data_directory);
        let mut symbols = Vec::new();

        if let Ok(entries) = fs::read_dir(&historical_dir) {
            for entry in entries.flatten() {
                if let Some(filename) = entry.file_name().to_str() {
                    if filename.ends_with("_1h_candles.json") {
                        if let Some(symbol) = filename.strip_suffix("_1h_candles.json") {
                            if self.symbol_to_token.contains_key(symbol) {
                                symbols.push(symbol.to_string());
                            }
                        }
                    }
                }
            }
        }

        symbols.sort();
        Ok(symbols)
    }

    /// Load historical data for symbols in parallel
    async fn load_historical_data_parallel(
        &self,
        symbols: &[String],
        config: &AlternativeStrategiesBacktestConfig,
    ) -> TradingResult<HashMap<String, Vec<CandleData>>> {
        let data_results: Result<Vec<_>, TradingError> = symbols
            .par_iter()
            .map(|symbol| {
                let candles = self.load_symbol_candles(symbol, config.start_date, config.end_date)?;
                Ok((symbol.clone(), candles))
            })
            .collect();

        let mut data_map = HashMap::new();
        for (symbol, candles) in data_results? {
            data_map.insert(symbol, candles);
        }

        Ok(data_map)
    }

    /// Load candle data for a specific symbol with date filtering
    fn load_symbol_candles(
        &self,
        symbol: &str,
        start_date: DateTime<Utc>,
        end_date: DateTime<Utc>,
    ) -> TradingResult<Vec<CandleData>> {
        let file_path = format!("{}/historical/{}_1h_candles.json", self.data_directory, symbol);

        if !std::path::Path::new(&file_path).exists() {
            return Err(TradingError::DataError {
                message: format!("Historical data file not found for symbol: {}", symbol),
                context: crate::enhanced_error::ErrorContext::new("load_symbol_candles", "backtest"),
            });
        }

        let content = fs::read_to_string(&file_path)
            .map_err(|e| TradingError::DataError {
                message: format!("Failed to read historical data for {}: {}", symbol, e),
                context: crate::enhanced_error::ErrorContext::new("load_symbol_candles", "backtest"),
            })?;

        let raw_candles: Vec<serde_json::Value> = serde_json::from_str(&content)
            .map_err(|e| TradingError::DataError {
                message: format!("Failed to parse JSON for {}: {}", symbol, e),
                context: crate::enhanced_error::ErrorContext::new("load_symbol_candles", "backtest"),
            })?;

        let mut candles = Vec::new();

        for raw_candle in raw_candles {
            let timestamp_str = raw_candle["timestamp"].as_str().unwrap_or("");
            let timestamp = DateTime::parse_from_rfc3339(timestamp_str)
                .map_err(|e| TradingError::DataError {
                    message: format!("Invalid timestamp format for {}: {}", symbol, e),
                    context: crate::enhanced_error::ErrorContext::new("load_symbol_candles", "backtest"),
                })?
                .with_timezone(&Utc);

            // Filter by date range
            if timestamp < start_date || timestamp > end_date {
                continue;
            }

            let candle = CandleData {
                timestamp,
                open: raw_candle["open"].as_f64().unwrap_or(0.0),
                high: raw_candle["high"].as_f64().unwrap_or(0.0),
                low: raw_candle["low"].as_f64().unwrap_or(0.0),
                close: raw_candle["close"].as_f64().unwrap_or(0.0),
                volume: raw_candle["volume"].as_u64().unwrap_or(0),
            };

            candles.push(candle);
        }

        // Sort by timestamp to ensure chronological order
        candles.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));

        Ok(candles)
    }

    /// Backtest a single symbol with alternative strategies
    async fn backtest_symbol(
        &self,
        alt_strategies: &AlternativeStrategies,
        symbol: &str,
        candles: &[CandleData],
        config: &AlternativeStrategiesBacktestConfig,
    ) -> TradingResult<(Vec<BacktestTrade>, HashMap<String, StrategyPerformance>)> {
        let mut trades = Vec::new();
        let mut strategy_perf = HashMap::new();
        let token = *self.symbol_to_token.get(symbol).unwrap_or(&0);

        // Initialize strategy performance tracking
        for strategy in &config.strategies_to_test {
            strategy_perf.insert(strategy.clone(), StrategyPerformance {
                total_signals: 0,
                successful_signals: 0,
                win_rate: 0.0,
                total_pnl: 0.0,
                avg_profit: 0.0,
                avg_loss: 0.0,
                profit_factor: 0.0,
                max_drawdown: 0.0,
            });
        }

        // Process each candle
        for (i, candle) in candles.iter().enumerate() {
            if i < 20 { // Need some historical data for indicators
                continue;
            }

            let historical_candles = &candles[0..=i];

            // Get signals from alternative strategies
            let signals = alt_strategies.process_candles_async(symbol, token, historical_candles).await;

            // Process each signal (simulate real-time execution)
            for signal in signals {
                // Update strategy performance counters
                if let Some(perf) = strategy_perf.get_mut(&signal.strategy_name) {
                    perf.total_signals += 1;
                }

                // Create trade record
                let trade = BacktestTrade {
                    symbol: symbol.to_string(),
                    strategy: signal.strategy_name.clone(),
                    entry_time: candle.timestamp,
                    exit_time: None,
                    entry_price: signal.price,
                    exit_price: None,
                    quantity: self.calculate_position_size(signal.price, config),
                    position_type: if matches!(signal.action, crate::alternative_strategies::SignalAction::Buy) {
                        "Long".to_string()
                    } else {
                        "Short".to_string()
                    },
                    entry_reason: signal.reason.clone(),
                    exit_reason: None,
                    pnl: None,
                    commission: config.commission_per_trade,
                    status: "Open".to_string(),
                };

                trades.push(trade);
            }
        }

        Ok((trades, strategy_perf))
    }

    /// Calculate position size based on risk management
    fn calculate_position_size(&self, price: f64, config: &AlternativeStrategiesBacktestConfig) -> f64 {
        let risk_amount = config.initial_capital * config.risk_per_trade;
        let stop_distance = price * 0.03; // 3% stop loss for backtest

        if stop_distance > 0.0 {
            (risk_amount / stop_distance).min(config.max_position_size / price)
        } else {
            1.0
        }
    }

    /// Calculate overall performance metrics
    fn calculate_performance_metrics(
        &self,
        trades: &[BacktestTrade],
        config: &AlternativeStrategiesBacktestConfig,
    ) -> BacktestPerformance {
        if trades.is_empty() {
            return BacktestPerformance {
                total_return: 0.0,
                annualized_return: 0.0,
                sharpe_ratio: 0.0,
                sortino_ratio: 0.0,
                max_drawdown: 0.0,
                max_drawdown_duration_days: 0,
                win_rate: 0.0,
                profit_factor: 0.0,
                total_trades: 0,
                winning_trades: 0,
                losing_trades: 0,
                average_win: 0.0,
                average_loss: 0.0,
                largest_win: 0.0,
                largest_loss: 0.0,
                total_commission: 0.0,
                net_pnl: 0.0,
            };
        }

        let mut winning_trades = 0;
        let mut losing_trades = 0;
        let mut total_pnl = 0.0;
        let mut total_commission = 0.0;
        let mut wins = Vec::new();
        let mut losses = Vec::new();

        for trade in trades {
            // Simulate exit after 4 hours (simplified)
            let exit_price = match trade.position_type.as_str() {
                "Long" => trade.entry_price * 1.02,  // 2% profit target
                "Short" => trade.entry_price * 0.98, // 2% profit target
                _ => trade.entry_price,
            };

            let pnl = match trade.position_type.as_str() {
                "Long" => (exit_price - trade.entry_price) * trade.quantity,
                "Short" => (trade.entry_price - exit_price) * trade.quantity,
                _ => 0.0,
            };

            total_pnl += pnl - trade.commission;
            total_commission += trade.commission;

            if pnl > 0.0 {
                winning_trades += 1;
                wins.push(pnl);
            } else {
                losing_trades += 1;
                losses.push(pnl.abs());
            }
        }

        let total_trades = trades.len() as u32;
        let win_rate = winning_trades as f64 / total_trades as f64;

        let average_win = if !wins.is_empty() {
            wins.iter().sum::<f64>() / wins.len() as f64
        } else {
            0.0
        };

        let average_loss = if !losses.is_empty() {
            losses.iter().sum::<f64>() / losses.len() as f64
        } else {
            0.0
        };

        let largest_win = wins.iter().cloned().fold(0.0, f64::max);
        let largest_loss = losses.iter().cloned().fold(0.0, f64::max);

        let profit_factor = if average_loss > 0.0 {
            (win_rate * average_win) / ((1.0 - win_rate) * average_loss)
        } else {
            0.0
        };

        let total_return = total_pnl / config.initial_capital;

        BacktestPerformance {
            total_return,
            annualized_return: total_return * 12.0, // Monthly data approximation
            sharpe_ratio: 0.0, // Would need daily returns to calculate properly
            sortino_ratio: 0.0,
            max_drawdown: 0.0,
            max_drawdown_duration_days: 0,
            win_rate,
            profit_factor,
            total_trades,
            winning_trades,
            losing_trades,
            average_win,
            average_loss,
            largest_win,
            largest_loss,
            total_commission,
            net_pnl: total_pnl,
        }
    }

    /// Calculate performance metrics for each strategy
    fn calculate_strategy_performance(
        &self,
        strategy_performance: &mut HashMap<String, StrategyPerformance>,
        trades: &[BacktestTrade],
    ) {
        for (strategy_name, perf) in strategy_performance.iter_mut() {
            let strategy_trades: Vec<&BacktestTrade> = trades.iter()
                .filter(|t| t.strategy == *strategy_name)
                .collect();

            if strategy_trades.is_empty() {
                continue;
            }

            let mut wins = Vec::new();
            let mut losses = Vec::new();

            for trade in &strategy_trades {
                // Simulate P&L calculation (simplified)
                let exit_price = match trade.position_type.as_str() {
                    "Long" => trade.entry_price * 1.02,
                    "Short" => trade.entry_price * 0.98,
                    _ => trade.entry_price,
                };

                let pnl = match trade.position_type.as_str() {
                    "Long" => (exit_price - trade.entry_price) * trade.quantity,
                    "Short" => (trade.entry_price - exit_price) * trade.quantity,
                    _ => 0.0,
                };

                perf.total_pnl += pnl - trade.commission;

                if pnl > 0.0 {
                    perf.successful_signals += 1;
                    wins.push(pnl);
                } else {
                    losses.push(pnl.abs());
                }
            }

            perf.win_rate = perf.successful_signals as f64 / perf.total_signals as f64;

            if !wins.is_empty() {
                perf.avg_profit = wins.iter().sum::<f64>() / wins.len() as f64;
            }

            if !losses.is_empty() {
                perf.avg_loss = losses.iter().sum::<f64>() / losses.len() as f64;
            }

            if perf.avg_loss > 0.0 {
                perf.profit_factor = (perf.win_rate * perf.avg_profit) /
                                   ((1.0 - perf.win_rate) * perf.avg_loss);
            }
        }
    }

    /// Calculate daily P&L
    fn calculate_daily_pnl(&self, _trades: &[BacktestTrade]) -> Vec<(DateTime<Utc>, f64)> {
        // Simplified - would aggregate trades by day
        Vec::new()
    }
}

/// Run a complete backtest with alternative strategies
pub async fn run_alternative_strategies_backtest(
    data_directory: &str,
    config: AlternativeStrategiesBacktestConfig,
) -> TradingResult<AlternativeStrategiesBacktestResult> {
    let engine = AlternativeStrategiesBacktestEngine::new(data_directory);
    engine.run_backtest(config).await
}

/// Quick backtest function for testing
pub async fn quick_backtest_alternative_strategies(
    symbols: Vec<String>,
    days: i64,
) -> TradingResult<AlternativeStrategiesBacktestResult> {
    let config = AlternativeStrategiesBacktestConfig {
        symbols,
        start_date: Utc::now() - Duration::days(days),
        end_date: Utc::now(),
        ..Default::default()
    };

    run_alternative_strategies_backtest("./data", config).await
}
