 use crate::enhanced_error::{TradingError, TradingResult};
use crate::logger::LogCategory;
use super::models::*;
use super::data_loader::DataLoader;
use super::strategy::{BacktestStrategy, SimpleADXBacktestStrategy};
use super::alternative_strategies_backtest::{BacktestTrade, BacktestPerformance};
use chrono::{DateTime, Utc, Duration};
use std::collections::HashMap;

/// Main backtest engine
pub struct BacktestEngine {
    data_loader: DataLoader,
}

impl BacktestEngine {
    pub fn new(data_directory: &str) -> Self {
        Self {
            data_loader: DataLoader::new(data_directory),
        }
    }

    /// Run comprehensive backtest
    pub async fn run_backtest(&self, config: BacktestConfig) -> TradingResult<BacktestResults> {
        crate::trading_info!(LogCategory::Backtest, "🚀 Starting Backtest: {}", config.strategy_name);

        // Load data
        let mut data_loader = self.data_loader.clone();
        let data = data_loader.load_data(&config)?;

        // Initialize strategy
        let mut strategy = SimpleADXBacktestStrategy::new();
        strategy.initialize(&config)?;

        // Run backtest
        let mut trades = Vec::new();
        let mut capital = config.initial_capital;
        let daily_pnl = Vec::<DailyPnL>::new();

        for (symbol, candles) in &data {
            crate::trading_info!(LogCategory::Backtest, "📊 Processing {} candles for {}", candles.len(), symbol);

            // Process each candle
            for candle in candles {
                // Convert candle to market data
                let market_data = crate::simple_adx_strategy::MarketData {
                    timestamp: candle.timestamp.timestamp() as u64 * 1000,
                    high: candle.high,
                    low: candle.low,
                    close: candle.close,
                    volume: candle.volume as f64,
                };

                // Generate signals
                let signals = strategy.process_market_data(symbol, &market_data)?;

                for trade in signals {
                    // Execute trade
                    capital += trade.pnl;
                    trades.push(trade);
                }
            }
        }

        // Calculate performance
        let performance = self.calculate_performance(&trades, config.initial_capital);

        let result = BacktestResults {
            backtest_id: uuid::Uuid::new_v4().to_string(),
            strategy_name: config.strategy_name.clone(),
            start_time: Utc::now(),
            end_time: Utc::now(),
            config,
            performance: PerformanceMetrics {
                total_return: performance.total_return,
                annualized_return: performance.annualized_return,
                sharpe_ratio: performance.sharpe_ratio,
                sortino_ratio: performance.sortino_ratio,
                max_drawdown: performance.max_drawdown,
                max_drawdown_duration_days: performance.max_drawdown_duration_days,
                win_rate: performance.win_rate,
                profit_factor: performance.profit_factor,
                total_trades: performance.total_trades,
                winning_trades: performance.winning_trades,
                losing_trades: performance.losing_trades,
                average_win: performance.average_win,
                average_loss: performance.average_loss,
                largest_win: performance.largest_win,
                largest_loss: performance.largest_loss,
                average_trade_duration_hours: 0.0,
                total_commission: performance.total_commission,
                net_pnl: performance.net_pnl,
                gross_pnl: performance.net_pnl,
            },
            trades,
            daily_pnl: vec![], // Need to convert
            symbol_performance: HashMap::new(),
        };

        crate::trading_info!(LogCategory::Backtest, "✅ Backtest completed: {:.2}% return",
                           result.performance.total_return * 100.0);

        Ok(result)
    }


    fn calculate_performance(&self, trades: &[Trade], initial_capital: f64) -> PerformanceMetrics {
        let total_trades = trades.len() as u32;
        let winning_trades = trades.iter().filter(|t| t.pnl > 0.0).count() as u32;
        let win_rate = if total_trades > 0 { winning_trades as f64 / total_trades as f64 } else { 0.0 };
        let total_pnl = trades.iter().map(|t| t.pnl).sum::<f64>();
        let total_return = total_pnl / initial_capital;

        PerformanceMetrics {
            total_return,
            annualized_return: total_return * 12.0,
            sharpe_ratio: 0.0,
            sortino_ratio: 0.0,
            max_drawdown: 0.0,
            max_drawdown_duration_days: 0,
            win_rate,
            profit_factor: 1.0,
            total_trades,
            winning_trades,
            losing_trades: total_trades - winning_trades,
            average_win: 0.0,
            average_loss: 0.0,
            largest_win: 0.0,
            largest_loss: 0.0,
            average_trade_duration_hours: 0.0,
            total_commission: trades.iter().map(|t| t.commission).sum(),
            net_pnl: total_pnl,
            gross_pnl: total_pnl,
        }
    }
}

/// Convenience function to run a backtest
pub async fn run_backtest(config: BacktestConfig, data_directory: &str) -> TradingResult<BacktestResults> {
    let engine = BacktestEngine::new(data_directory);
    engine.run_backtest(config).await
}
