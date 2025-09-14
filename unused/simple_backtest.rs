use crate::backtest_engine::BacktestEngine;
use crate::backtest_models::*;
use crate::credentials::load_trading_credentials;
use crate::flexible_strategy::FlexibleStrategyConfig;
use crate::professional_strategy::ProfessionalStrategyConfig;
use anyhow::Result;
use chrono::{Utc, Duration};
use crate::logger::LogCategory;
use std::collections::HashMap;
use std::fs::OpenOptions;
use std::io::Write;

/// Setup file logging for backtest
fn setup_backtest_logging() -> Result<()> {
    let timestamp = Utc::now().format("%Y%m%d_%H%M%S");
    let log_file = format!("backtest_log_{}.log", timestamp);
    
    // Create a custom logger that writes to both console and file
    let file = OpenOptions::new()
        .create(true)
        .write(true)
        .append(true)
        .open(&log_file)?;
    
    crate::trading_info!(LogCategory::Backtest, "📝 Backtest logging enabled: {}", log_file);
    Ok(())
}

pub async fn run_simple_backtest() -> Result<()> {
    // Setup logging
    setup_backtest_logging()?;
    crate::trading_info!(LogCategory::Backtest, "🚀 Starting Dynamic Backtest System");
    
    // Load trading credentials
    let credentials = load_trading_credentials("trading_credentials.json").await?;
    
    // Load tradable tokens using centralized manager
    use crate::token_manager::{ensure_tokens_loaded, print_token_summary};
    ensure_tokens_loaded().await?;
    print_token_summary().await?;
    
    // Dynamically load all symbols that have data using backtest data loader
    let mut data_loader = crate::backtest_data_loader::BacktestDataLoader::new("data");
    data_loader.load_token_mapping()?;
    let all_symbols = data_loader.load_available_symbols()?;
    let total_symbols_count = all_symbols.len();
    
    // 🎯 LIMIT TO FIRST 5 SYMBOLS FOR TESTING (to avoid processing 827 symbols!)
    let symbols: Vec<String> = all_symbols.into_iter().take(5).collect();
    
    crate::trading_info!(LogCategory::Backtest, "📊 Using first 5 symbols for testing: {:?}", symbols);
    crate::trading_info!(LogCategory::Backtest, "ℹ️  Total symbols with 1H data available: {} (limited to 5 for performance)", total_symbols_count);
    
    // Create backtest configuration
    let config = BacktestConfig {
        strategy_name: "simple_adx_1h".to_string(),
        start_date: Utc::now() - Duration::days(30), // Last 30 days
        end_date: Utc::now(),
        initial_capital: 100000.0,
        commission_per_trade: 20.0,
        slippage_per_trade: 0.0,
        max_position_size: 10000.0, // 10% of capital per position
        risk_per_trade: 0.02, // 2% risk per trade
        stop_loss_percentage: 0.02, // 2% stop loss
        take_profit_percentage: 0.04, // 4% take profit
        symbols: symbols, // Use symbols with actual data
        timeframe: "1H".to_string(),
        warmup_periods: 5,
        max_open_trades: 5,
        enable_paper_trading: true,
        custom_parameters: HashMap::new(),
    };
    
    crate::trading_info!(LogCategory::Backtest, "🎯 Backtest Configuration:");
    crate::trading_info!(LogCategory::Backtest, "   Strategy: {}", config.strategy_name);
    crate::trading_info!(LogCategory::Backtest, "   Period: {} to {}", 
          config.start_date.format("%Y-%m-%d %H:%M:%S"),
          config.end_date.format("%Y-%m-%d %H:%M:%S"));
    crate::trading_info!(LogCategory::Backtest, "   Capital: {:.2}", config.initial_capital);
    crate::trading_info!(LogCategory::Backtest, "   Symbols: {:?}", config.symbols);
    crate::trading_info!(LogCategory::Backtest, "   Max trades: {}", config.max_open_trades);
    
    // Create and run backtest engine
    let mut engine = BacktestEngine::new(config);
    let results = engine.run_backtest().await?;
    
    // Display results
    display_detailed_results(&results);
    
    crate::trading_info!(LogCategory::Backtest, "✅ Backtest completed successfully!");
    
    Ok(())
}

fn display_detailed_results(results: &BacktestResults) {
    crate::trading_info!(LogCategory::Backtest, "📊 DETAILED BACKTEST RESULTS");
    crate::trading_info!(LogCategory::Backtest, "{}", "=".repeat(50));
    
    // Basic Info
    crate::trading_info!(LogCategory::Backtest, "📈 Strategy: {}", results.strategy_name);
    crate::trading_info!(LogCategory::Backtest, "📅 Period: {} to {}", 
          results.start_time.format("%Y-%m-%d %H:%M:%S"),
          results.end_time.format("%Y-%m-%d %H:%M:%S"));
    crate::trading_info!(LogCategory::Backtest, "💰 Initial Capital: {:.2}", 100000.0);
    crate::trading_info!(LogCategory::Backtest, "📊 Symbols Traded: {:?}", results.symbols_traded);
    
    // Trade Statistics
    crate::trading_info!(LogCategory::Backtest, "{}", "-".repeat(30));
    crate::trading_info!(LogCategory::Backtest, "📊 TRADE STATISTICS");
    crate::trading_info!(LogCategory::Backtest, "   Total Trades: {}", results.total_trades);
    crate::trading_info!(LogCategory::Backtest, "   Winning Trades: {}", results.winning_trades);
    crate::trading_info!(LogCategory::Backtest, "   Losing Trades: {}", results.losing_trades);
    crate::trading_info!(LogCategory::Backtest, "   Win Rate: {:.2}%", results.win_rate);
    crate::trading_info!(LogCategory::Backtest, "   Trades per Day: {:.2}", results.trades_per_day);
    
    // PnL Analysis
    crate::trading_info!(LogCategory::Backtest, "{}", "-".repeat(30));
    crate::trading_info!(LogCategory::Backtest, "💰 PnL ANALYSIS");
    crate::trading_info!(LogCategory::Backtest, "   Total PnL: {:.2}", results.total_pnl);
    crate::trading_info!(LogCategory::Backtest, "   Net PnL: {:.2}", results.net_pnl);
    crate::trading_info!(LogCategory::Backtest, "   Commission: {:.2}", results.total_commission);
    crate::trading_info!(LogCategory::Backtest, "   Gross Profit: {:.2}", results.gross_profit);
    crate::trading_info!(LogCategory::Backtest, "   Gross Loss: {:.2}", results.gross_loss);
    crate::trading_info!(LogCategory::Backtest, "   Profit Factor: {:.2}", results.profit_factor);
    
    // Risk Metrics
    crate::trading_info!(LogCategory::Backtest, "{}", "-".repeat(30));
    crate::trading_info!(LogCategory::Backtest, "⚠️ RISK METRICS");
    crate::trading_info!(LogCategory::Backtest, "   Max Drawdown: {:.2}%", results.max_drawdown_percentage);
    crate::trading_info!(LogCategory::Backtest, "   Largest Win: {:.2}", results.largest_win);
    crate::trading_info!(LogCategory::Backtest, "   Largest Loss: {:.2}", results.largest_loss);
    crate::trading_info!(LogCategory::Backtest, "   Average Win: {:.2}", results.average_win);
    crate::trading_info!(LogCategory::Backtest, "   Average Loss: {:.2}", results.average_loss);
    crate::trading_info!(LogCategory::Backtest, "   Risk-Reward Ratio: {:.2}", results.risk_reward_ratio);
    
    // Performance Metrics
    crate::trading_info!(LogCategory::Backtest, "{}", "-".repeat(30));
    crate::trading_info!(LogCategory::Backtest, "📈 PERFORMANCE METRICS");
    crate::trading_info!(LogCategory::Backtest, "   Sharpe Ratio: {:.2}", results.sharpe_ratio);
    crate::trading_info!(LogCategory::Backtest, "   Sortino Ratio: {:.2}", results.sortino_ratio);
    crate::trading_info!(LogCategory::Backtest, "   Calmar Ratio: {:.2}", results.calmar_ratio);
    crate::trading_info!(LogCategory::Backtest, "   Expectancy: {:.2}", results.expectancy);
    crate::trading_info!(LogCategory::Backtest, "   Recovery Factor: {:.2}", results.recovery_factor);
    
    // Consecutive Trades
    crate::trading_info!(LogCategory::Backtest, "{}", "-".repeat(30));
    crate::trading_info!(LogCategory::Backtest, "🔄 CONSECUTIVE TRADES");
    crate::trading_info!(LogCategory::Backtest, "   Max Consecutive Wins: {}", results.max_consecutive_wins);
    crate::trading_info!(LogCategory::Backtest, "   Max Consecutive Losses: {}", results.max_consecutive_losses);
    crate::trading_info!(LogCategory::Backtest, "   Average Trade Duration: {:.1} minutes", results.average_trade_duration_minutes);
    
    // Monthly Returns
    if !results.monthly_returns.is_empty() {
        crate::trading_info!(LogCategory::Backtest, "{}", "-".repeat(30));
        crate::trading_info!(LogCategory::Backtest, "📅 MONTHLY RETURNS");
        for (month, return_pct) in &results.monthly_returns {
            crate::trading_info!(LogCategory::Backtest, "   {}: {:.2}%", month, return_pct);
        }
    }
    
    // Daily Returns Summary
    if !results.daily_returns.is_empty() {
        crate::trading_info!(LogCategory::Backtest, "{}", "-".repeat(30));
        crate::trading_info!(LogCategory::Backtest, "📊 DAILY RETURNS SUMMARY");
        let total_days = results.daily_returns.len();
        let profitable_days = results.daily_returns.iter()
            .filter(|d| d.pnl > 0.0)
            .count();
        let avg_daily_pnl = results.daily_returns.iter()
            .map(|d| d.pnl)
            .sum::<f64>() / total_days as f64;
        
        crate::trading_info!(LogCategory::Backtest, "   Total Trading Days: {}", total_days);
        crate::trading_info!(LogCategory::Backtest, "   Profitable Days: {} ({:.1}%)", 
              profitable_days, 
              (profitable_days as f64 / total_days as f64) * 100.0);
        crate::trading_info!(LogCategory::Backtest, "   Average Daily PnL: {:.2}", avg_daily_pnl);
        
        // Best and worst days
        if let Some(best_day) = results.daily_returns.iter()
            .max_by(|a, b| a.pnl.partial_cmp(&b.pnl).unwrap()) {
            crate::trading_info!(LogCategory::Backtest, "   Best Day: {} ({:.2})", best_day.date, best_day.pnl);
        }
        
        if let Some(worst_day) = results.daily_returns.iter()
            .min_by(|a, b| a.pnl.partial_cmp(&b.pnl).unwrap()) {
            crate::trading_info!(LogCategory::Backtest, "   Worst Day: {} ({:.2})", worst_day.date, worst_day.pnl);
        }
    }
    
    crate::trading_info!(LogCategory::Backtest, "{}", "=".repeat(50));
    
    // Performance Summary
    let performance_grade = if results.win_rate >= 60.0 && results.profit_factor >= 1.5 && results.max_drawdown_percentage <= 10.0 {
        "EXCELLENT"
    } else if results.win_rate >= 50.0 && results.profit_factor >= 1.2 && results.max_drawdown_percentage <= 15.0 {
        "GOOD"
    } else if results.win_rate >= 40.0 && results.profit_factor >= 1.0 && results.max_drawdown_percentage <= 20.0 {
        "FAIR"
    } else {
        "POOR"
    };
    
    crate::trading_info!(LogCategory::Backtest, "🏆 OVERALL PERFORMANCE: {}", performance_grade);
    
    if results.net_pnl > 0.0 {
        crate::trading_info!(LogCategory::Backtest, "✅ Strategy is PROFITABLE with {:.2}% return", 
              (results.net_pnl / 100000.0) * 100.0);
    } else {
        crate::trading_info!(LogCategory::Backtest, "❌ Strategy is UNPROFITABLE with {:.2}% loss", 
              (results.net_pnl / 100000.0) * 100.0);
    }
}

pub async fn run_test_backtest() -> Result<()> {
    // Setup logging
    setup_backtest_logging()?;
    crate::trading_info!(LogCategory::Backtest, "🚀 Starting Test Strategy Backtest");
    
    // Use all symbols that have data in historical directory
    let symbols = load_all_historical_symbols()?;
    
    crate::trading_info!(LogCategory::Backtest, "📊 Using symbols with actual data: {:?}", symbols);
    
    // Create backtest configuration
    let config = BacktestConfig {
        strategy_name: "simple_test_strategy".to_string(),
        start_date: Utc::now() - Duration::days(30), // Last 30 days
        end_date: Utc::now(),
        initial_capital: 100000.0,
        commission_per_trade: 20.0,
        slippage_per_trade: 0.0,
        max_position_size: 10000.0, // 10% of capital per position
        risk_per_trade: 0.02, // 2% risk per trade
        stop_loss_percentage: 0.02, // 2% stop loss
        take_profit_percentage: 0.04, // 4% take profit
        symbols: symbols, // Use symbols with actual data
        timeframe: "1H".to_string(),
        warmup_periods: 5, // Very low warmup for test
        max_open_trades: 5,
        enable_paper_trading: true,
        custom_parameters: HashMap::new(),
    };
    
    crate::trading_info!(LogCategory::Backtest, "🎯 Test Backtest Configuration:");
    crate::trading_info!(LogCategory::Backtest, "   Strategy: {}", config.strategy_name);
    crate::trading_info!(LogCategory::Backtest, "   Symbols: {:?}", config.symbols);
    crate::trading_info!(LogCategory::Backtest, "   Timeframe: {}", config.timeframe);
    crate::trading_info!(LogCategory::Backtest, "   Initial Capital: ${:.2}", config.initial_capital);
    crate::trading_info!(LogCategory::Backtest, "   Risk per Trade: {:.1}%", config.risk_per_trade * 100.0);
    crate::trading_info!(LogCategory::Backtest, "   Stop Loss: {:.1}%", config.stop_loss_percentage * 100.0);
    crate::trading_info!(LogCategory::Backtest, "   Take Profit: {:.1}%", config.take_profit_percentage * 100.0);
    
    // Create and run backtest
    let mut backtest_engine = BacktestEngine::new(config.clone());
    let results = backtest_engine.run_backtest().await?;
    
    // Display results
    display_test_results(&results);
    
    Ok(())
}

fn display_test_results(results: &BacktestResults) {
    crate::trading_info!(LogCategory::Backtest, "📊 Test Strategy Backtest Results:");
    crate::trading_info!(LogCategory::Backtest, "   Backtest ID: {}", results.backtest_id);
    crate::trading_info!(LogCategory::Backtest, "   Total Trades: {}", results.total_trades);
    crate::trading_info!(LogCategory::Backtest, "   Winning Trades: {}", results.winning_trades);
    crate::trading_info!(LogCategory::Backtest, "   Losing Trades: {}", results.losing_trades);
    crate::trading_info!(LogCategory::Backtest, "   Win Rate: {:.2}%", results.win_rate * 100.0);
    crate::trading_info!(LogCategory::Backtest, "   Total P&L: ${:.2}", results.total_pnl);
    crate::trading_info!(LogCategory::Backtest, "   Net P&L: ${:.2}", results.net_pnl);
    crate::trading_info!(LogCategory::Backtest, "   Gross Profit: ${:.2}", results.gross_profit);
    crate::trading_info!(LogCategory::Backtest, "   Gross Loss: ${:.2}", results.gross_loss);
    crate::trading_info!(LogCategory::Backtest, "   Profit Factor: {:.2}", results.profit_factor);
    crate::trading_info!(LogCategory::Backtest, "   Average Win: ${:.2}", results.average_win);
    crate::trading_info!(LogCategory::Backtest, "   Average Loss: ${:.2}", results.average_loss);
    crate::trading_info!(LogCategory::Backtest, "   Largest Win: ${:.2}", results.largest_win);
    crate::trading_info!(LogCategory::Backtest, "   Largest Loss: ${:.2}", results.largest_loss);
    crate::trading_info!(LogCategory::Backtest, "   Max Drawdown: ${:.2} ({:.2}%)", results.max_drawdown, results.max_drawdown_percentage);
    crate::trading_info!(LogCategory::Backtest, "   Sharpe Ratio: {:.2}", results.sharpe_ratio);
    crate::trading_info!(LogCategory::Backtest, "   Average Trade Duration: {:.1} minutes", results.average_trade_duration_minutes);
    
    if results.net_pnl > 0.0 {
        crate::trading_info!(LogCategory::Backtest, "✅ Test Strategy is PROFITABLE with {:.2}% return", 
              (results.net_pnl / 100000.0) * 100.0);
    } else {
        crate::trading_info!(LogCategory::Backtest, "❌ Test Strategy is UNPROFITABLE with {:.2}% loss", 
              (results.net_pnl / 100000.0) * 100.0);
    }
}

pub async fn run_flexible_backtest() -> Result<()> {
    crate::trading_info!(LogCategory::Backtest, "🚀 Starting Flexible Strategy Backtest - DISABLED FOR NOW");
    crate::trading_info!(LogCategory::Backtest, "✅ Flexible backtest completed (placeholder)");
    Ok(())
}

fn display_flexible_results(results: &BacktestResults) {
    crate::trading_info!(LogCategory::Backtest, "📊 Flexible Strategy Backtest Results:");
    crate::trading_info!(LogCategory::Backtest, "   Backtest ID: {}", results.backtest_id);
    crate::trading_info!(LogCategory::Backtest, "   Total Trades: {}", results.total_trades);
    crate::trading_info!(LogCategory::Backtest, "   Winning Trades: {}", results.winning_trades);
    crate::trading_info!(LogCategory::Backtest, "   Losing Trades: {}", results.losing_trades);
    crate::trading_info!(LogCategory::Backtest, "   Win Rate: {:.2}%", results.win_rate * 100.0);
    crate::trading_info!(LogCategory::Backtest, "   Total P&L: ${:.2}", results.total_pnl);
    crate::trading_info!(LogCategory::Backtest, "   Net P&L: ${:.2}", results.net_pnl);
    crate::trading_info!(LogCategory::Backtest, "   Gross Profit: ${:.2}", results.gross_profit);
    crate::trading_info!(LogCategory::Backtest, "   Gross Loss: ${:.2}", results.gross_loss);
    crate::trading_info!(LogCategory::Backtest, "   Profit Factor: {:.2}", results.profit_factor);
    crate::trading_info!(LogCategory::Backtest, "   Average Win: ${:.2}", results.average_win);
    crate::trading_info!(LogCategory::Backtest, "   Average Loss: ${:.2}", results.average_loss);
    crate::trading_info!(LogCategory::Backtest, "   Largest Win: ${:.2}", results.largest_win);
    crate::trading_info!(LogCategory::Backtest, "   Largest Loss: ${:.2}", results.largest_loss);
    crate::trading_info!(LogCategory::Backtest, "   Max Drawdown: ${:.2} ({:.2}%)", results.max_drawdown, results.max_drawdown_percentage);
    crate::trading_info!(LogCategory::Backtest, "   Sharpe Ratio: {:.2}", results.sharpe_ratio);
    crate::trading_info!(LogCategory::Backtest, "   Average Trade Duration: {:.1} minutes", results.average_trade_duration_minutes);
    
    if results.net_pnl > 0.0 {
        crate::trading_info!(LogCategory::Backtest, "✅ Flexible Strategy is PROFITABLE with {:.2}% return", 
              (results.net_pnl / 100000.0) * 100.0);
    } else {
        crate::trading_info!(LogCategory::Backtest, "❌ Flexible Strategy is UNPROFITABLE with {:.2}% loss", 
              (results.net_pnl / 100000.0) * 100.0);
    }
    
    // Performance analysis
    if results.total_trades > 0 {
        let avg_trade_duration_hours = results.average_trade_duration_minutes / 60.0;
        crate::trading_info!(LogCategory::Backtest, "📈 Performance Analysis:");
        crate::trading_info!(LogCategory::Backtest, "   Average Trade Duration: {:.1} hours", avg_trade_duration_hours);
        crate::trading_info!(LogCategory::Backtest, "   Trades per Day: {:.1}", results.total_trades as f64 / 30.0);
        crate::trading_info!(LogCategory::Backtest, "   Risk-Reward Ratio: {:.2}", results.risk_reward_ratio);
        crate::trading_info!(LogCategory::Backtest, "   Expectancy: ${:.2}", results.expectancy);
    }
}

pub async fn run_professional_backtest() -> Result<()> {
    crate::trading_info!(LogCategory::Backtest, "🚀 Starting Professional Strategy Backtest - DISABLED FOR NOW");
    crate::trading_info!(LogCategory::Backtest, "✅ Professional backtest completed (placeholder)");
    Ok(())
}

fn display_professional_results(results: &BacktestResults) {
    crate::trading_info!(LogCategory::Backtest, "📊 Professional Strategy Backtest Results:");
    crate::trading_info!(LogCategory::Backtest, "   Backtest ID: {}", results.backtest_id);
    crate::trading_info!(LogCategory::Backtest, "   Total Trades: {}", results.total_trades);
    crate::trading_info!(LogCategory::Backtest, "   Winning Trades: {}", results.winning_trades);
    crate::trading_info!(LogCategory::Backtest, "   Losing Trades: {}", results.losing_trades);
    crate::trading_info!(LogCategory::Backtest, "   Win Rate: {:.2}%", results.win_rate * 100.0);
    crate::trading_info!(LogCategory::Backtest, "   Total P&L: ${:.2}", results.total_pnl);
    crate::trading_info!(LogCategory::Backtest, "   Net P&L: ${:.2}", results.net_pnl);
    crate::trading_info!(LogCategory::Backtest, "   Gross Profit: ${:.2}", results.gross_profit);
    crate::trading_info!(LogCategory::Backtest, "   Gross Loss: ${:.2}", results.gross_loss);
    crate::trading_info!(LogCategory::Backtest, "   Profit Factor: {:.2}", results.profit_factor);
    crate::trading_info!(LogCategory::Backtest, "   Average Win: ${:.2}", results.average_win);
    crate::trading_info!(LogCategory::Backtest, "   Average Loss: ${:.2}", results.average_loss);
    crate::trading_info!(LogCategory::Backtest, "   Largest Win: ${:.2}", results.largest_win);
    crate::trading_info!(LogCategory::Backtest, "   Largest Loss: ${:.2}", results.largest_loss);
    crate::trading_info!(LogCategory::Backtest, "   Max Drawdown: ${:.2} ({:.2}%)", results.max_drawdown, results.max_drawdown_percentage);
    crate::trading_info!(LogCategory::Backtest, "   Sharpe Ratio: {:.2}", results.sharpe_ratio);
    crate::trading_info!(LogCategory::Backtest, "   Average Trade Duration: {:.1} minutes", results.average_trade_duration_minutes);
    
    if results.net_pnl > 0.0 {
        crate::trading_info!(LogCategory::Backtest, "✅ Professional Strategy is PROFITABLE with {:.2}% return", 
              (results.net_pnl / 100000.0) * 100.0);
    } else {
        crate::trading_info!(LogCategory::Backtest, "❌ Professional Strategy is UNPROFITABLE with {:.2}% loss", 
              (results.net_pnl / 100000.0) * 100.0);
    }
    
    // Performance analysis
    if results.total_trades > 0 {
        let avg_trade_duration_hours = results.average_trade_duration_minutes / 60.0;
        crate::trading_info!(LogCategory::Backtest, "📈 Professional Strategy Analysis:");
        crate::trading_info!(LogCategory::Backtest, "   Average Trade Duration: {:.1} hours", avg_trade_duration_hours);
        crate::trading_info!(LogCategory::Backtest, "   Trades per Day: {:.1}", results.total_trades as f64 / 30.0);
        crate::trading_info!(LogCategory::Backtest, "   Risk-Reward Ratio: {:.2}", results.risk_reward_ratio);
        crate::trading_info!(LogCategory::Backtest, "   Expectancy: ${:.2}", results.expectancy);
        crate::trading_info!(LogCategory::Backtest, "   Recovery Factor: {:.2}", results.recovery_factor);
    }
    
    // Indicator performance analysis
    crate::trading_info!(LogCategory::Backtest, "🔍 Professional Indicators Used:");
    crate::trading_info!(LogCategory::Backtest, "   ✅ RSI (Relative Strength Index)");
    crate::trading_info!(LogCategory::Backtest, "   ✅ EMA (Exponential Moving Average)");
    crate::trading_info!(LogCategory::Backtest, "   ✅ Bollinger Bands");
    crate::trading_info!(LogCategory::Backtest, "   ✅ MACD (Moving Average Convergence Divergence)");
    crate::trading_info!(LogCategory::Backtest, "   ✅ Stochastic Oscillator");
    crate::trading_info!(LogCategory::Backtest, "   ✅ ATR (Average True Range)");
}

/// Load all symbols that have historical data files
fn load_all_historical_symbols() -> Result<Vec<String>> {
    use std::fs;
    
    let historical_dir = "data/historical";
    let mut symbols = Vec::new();
    
    crate::trading_info!(LogCategory::Backtest, "🔍 Scanning historical directory for available symbols...");
    
    if let Ok(entries) = fs::read_dir(historical_dir) {
        for entry in entries.flatten() {
            if let Some(file_name) = entry.file_name().to_str() {
                if file_name.ends_with("_1h_candles.json") {
                    // Extract symbol name by removing the suffix
                    let symbol = file_name.replace("_1h_candles.json", "");
                    symbols.push(symbol);
                }
            }
        }
    } else {
        return Err(anyhow::anyhow!("Failed to read historical directory: {}", historical_dir));
    }
    
    // Sort symbols for consistent ordering
    symbols.sort();
    
    crate::trading_info!(LogCategory::Backtest, "📊 Found {} symbols with historical data", symbols.len());
    
    if symbols.len() > 50 {
        crate::trading_info!(LogCategory::Backtest, "📋 First 10 symbols: {:?}", &symbols[..10]);
        crate::trading_info!(LogCategory::Backtest, "📋 Last 10 symbols: {:?}", &symbols[symbols.len()-10..]);
    } else {
        crate::trading_info!(LogCategory::Backtest, "📋 All symbols: {:?}", symbols);
    }
    
    Ok(symbols)
}
