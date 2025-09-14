// Note: This binary needs to be updated to work with the library structure
// For now, we'll comment out the imports to allow compilation
// use zerodha_kite_rust::backtest_engine::BacktestEngine;
// use zerodha_kite_rust::backtest_models::*;
// use zerodha_kite_rust::token_loader::TokenLoader;
use anyhow::Result;
use chrono::{Utc, Duration};
use clap::{Parser, Subcommand};
use log::info;
use std::collections::HashMap;

#[derive(Parser)]
#[command(name = "backtest-cli")]
#[command(about = "Dynamic Backtest System for Trading Strategies")]
#[command(version = "1.0.0")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Run a backtest with specified parameters
    Run {
        /// Strategy name
        #[arg(short, long, default_value = "simple_adx_1h")]
        strategy: String,
        
        /// Start date (YYYY-MM-DD)
        #[arg(short, long)]
        start_date: String,
        
        /// End date (YYYY-MM-DD)
        #[arg(short, long)]
        end_date: String,
        
        /// Initial capital
        #[arg(short, long, default_value = "100000.0")]
        capital: f64,
        
        /// Symbols to trade (comma-separated)
        #[arg(short, long, default_value = "INFY,RELIANCE,TCS")]
        symbols: String,
        
        /// Commission per trade
        #[arg(short, long, default_value = "20.0")]
        commission: f64,
        
        /// Risk per trade (percentage)
        #[arg(short, long, default_value = "0.02")]
        risk_per_trade: f64,
        
        /// Stop loss percentage
        #[arg(short, long, default_value = "0.02")]
        stop_loss: f64,
        
        /// Take profit percentage
        #[arg(short, long, default_value = "0.04")]
        take_profit: f64,
        
        /// Max open trades
        #[arg(short, long, default_value = "5")]
        max_trades: u32,
    },
    
    /// List available strategies
    ListStrategies,
    
    /// Show backtest results from file
    Show {
        /// Path to backtest results JSON file
        #[arg(short, long)]
        file: String,
    },
    
    /// Compare multiple backtest results
    Compare {
        /// Paths to backtest results JSON files (comma-separated)
        #[arg(short, long)]
        files: String,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::init();
    
    let cli = Cli::parse();
    
    match cli.command {
        Commands::Run {
            strategy,
            start_date,
            end_date,
            capital,
            symbols,
            commission,
            risk_per_trade,
            stop_loss,
            take_profit,
            max_trades,
        } => {
            run_backtest(
                strategy,
                start_date,
                end_date,
                capital,
                symbols,
                commission,
                risk_per_trade,
                stop_loss,
                take_profit,
                max_trades,
            ).await?;
        }
        
        Commands::ListStrategies => {
            list_strategies().await?;
        }
        
        Commands::Show { file } => {
            show_backtest_results(file).await?;
        }
        
        Commands::Compare { files } => {
            compare_backtest_results(files).await?;
        }
    }
    
    Ok(())
}

async fn run_backtest(
    strategy: String,
    start_date: String,
    end_date: String,
    capital: f64,
    symbols: String,
    commission: f64,
    risk_per_trade: f64,
    stop_loss: f64,
    take_profit: f64,
    max_trades: u32,
) -> Result<()> {
    info!("🚀 Starting backtest with parameters:");
    info!("   Strategy: {}", strategy);
    info!("   Period: {} to {}", start_date, end_date);
    info!("   Capital: {:.2}", capital);
    info!("   Symbols: {}", symbols);
    info!("   Commission: {:.2}", commission);
    info!("   Risk per trade: {:.2}%", risk_per_trade * 100.0);
    info!("   Stop loss: {:.2}%", stop_loss * 100.0);
    info!("   Take profit: {:.2}%", take_profit * 100.0);
    info!("   Max trades: {}", max_trades);
    
    // Parse dates
    let start_date = chrono::NaiveDate::parse_from_str(&start_date, "%Y-%m-%d")?
        .and_hms_opt(9, 15, 0)
        .unwrap()
        .and_utc();
    let end_date = chrono::NaiveDate::parse_from_str(&end_date, "%Y-%m-%d")?
        .and_hms_opt(15, 30, 0)
        .unwrap()
        .and_utc();
    
    // Parse symbols
    let symbol_list: Vec<String> = symbols.split(',')
        .map(|s| s.trim().to_string())
        .collect();
    
    // Create backtest configuration
    let config = BacktestConfig {
        strategy_name: strategy.clone(),
        start_date,
        end_date,
        initial_capital: capital,
        commission_per_trade: commission,
        slippage_per_trade: 0.0,
        max_position_size: capital * 0.1, // 10% of capital per position
        risk_per_trade,
        stop_loss_percentage: stop_loss,
        take_profit_percentage: take_profit,
        symbols: symbol_list,
        timeframe: "1H".to_string(),
        warmup_periods: 50,
        max_open_trades: max_trades,
        enable_paper_trading: true,
        custom_parameters: HashMap::new(),
    };
    
    // Create and run backtest engine
    let mut engine = BacktestEngine::new(config);
    let results = engine.run_backtest().await?;
    
    // Display results
    display_backtest_results(&results);
    
    Ok(())
}

async fn list_strategies() -> Result<()> {
    info!("📋 Available Strategies:");
    info!("   1. simple_adx_1h - Simple ADX strategy for 1H data");
    info!("   2. rsi_mean_reversion - RSI mean reversion strategy");
    info!("   3. moving_average_crossover - Moving average crossover strategy");
    info!("   4. bollinger_bands - Bollinger Bands strategy");
    info!("   5. macd_strategy - MACD strategy");
    
    Ok(())
}

async fn show_backtest_results(file: String) -> Result<()> {
    info!("📊 Loading backtest results from: {}", file);
    
    let content = std::fs::read_to_string(&file)?;
    let backtest_data: BacktestData = serde_json::from_str(&content)?;
    
    display_backtest_results(&backtest_data.results);
    
    // Display trade details
    info!("📈 Trade Details:");
    for (i, trade) in backtest_data.trades.iter().enumerate() {
        if i < 10 { // Show first 10 trades
            info!("   Trade {}: {} {} {} at {:.2} -> {:.2} (PnL: {:.2})", 
                  i + 1,
                  trade.symbol,
                  trade.entry.action,
                  trade.entry.quantity,
                  trade.entry.entry_price,
                  trade.exit.as_ref().map(|e| e.exit_price).unwrap_or(0.0),
                  trade.pnl.unwrap_or(0.0));
        }
    }
    
    if backtest_data.trades.len() > 10 {
        info!("   ... and {} more trades", backtest_data.trades.len() - 10);
    }
    
    Ok(())
}

async fn compare_backtest_results(files: String) -> Result<()> {
    let file_list: Vec<String> = files.split(',')
        .map(|s| s.trim().to_string())
        .collect();
    
    info!("📊 Comparing {} backtest results:", file_list.len());
    
    let mut results = Vec::new();
    for file in file_list {
        let content = std::fs::read_to_string(&file)?;
        let backtest_data: BacktestData = serde_json::from_str(&content)?;
        results.push(backtest_data);
    }
    
    // Create comparison table
    info!("{:<20} {:<10} {:<10} {:<10} {:<10} {:<10}", 
          "Strategy", "Trades", "Win Rate", "Net PnL", "Max DD%", "Sharpe");
    info!("{}", "-".repeat(80));
    
    for result in &results {
        info!("{:<20} {:<10} {:<10.2} {:<10.2} {:<10.2} {:<10.2}",
              result.results.strategy_name,
              result.results.total_trades,
              result.results.win_rate,
              result.results.net_pnl,
              result.results.max_drawdown_percentage,
              result.results.sharpe_ratio);
    }
    
    Ok(())
}

fn display_backtest_results(results: &BacktestResults) {
    info!("📊 Backtest Results Summary:");
    info!("   Strategy: {}", results.strategy_name);
    info!("   Period: {} to {}", 
          results.start_time.format("%Y-%m-%d %H:%M:%S"),
          results.end_time.format("%Y-%m-%d %H:%M:%S"));
    info!("   Total Trades: {}", results.total_trades);
    info!("   Winning Trades: {}", results.winning_trades);
    info!("   Losing Trades: {}", results.losing_trades);
    info!("   Win Rate: {:.2}%", results.win_rate);
    info!("   Total PnL: {:.2}", results.total_pnl);
    info!("   Net PnL: {:.2}", results.net_pnl);
    info!("   Commission: {:.2}", results.total_commission);
    info!("   Gross Profit: {:.2}", results.gross_profit);
    info!("   Gross Loss: {:.2}", results.gross_loss);
    info!("   Profit Factor: {:.2}", results.profit_factor);
    info!("   Average Win: {:.2}", results.average_win);
    info!("   Average Loss: {:.2}", results.average_loss);
    info!("   Largest Win: {:.2}", results.largest_win);
    info!("   Largest Loss: {:.2}", results.largest_loss);
    info!("   Max Drawdown: {:.2}%", results.max_drawdown_percentage);
    info!("   Max Consecutive Wins: {}", results.max_consecutive_wins);
    info!("   Max Consecutive Losses: {}", results.max_consecutive_losses);
    info!("   Average Trade Duration: {:.1} minutes", results.average_trade_duration_minutes);
    info!("   Sharpe Ratio: {:.2}", results.sharpe_ratio);
    info!("   Sortino Ratio: {:.2}", results.sortino_ratio);
    info!("   Calmar Ratio: {:.2}", results.calmar_ratio);
    info!("   Risk-Reward Ratio: {:.2}", results.risk_reward_ratio);
    info!("   Expectancy: {:.2}", results.expectancy);
    info!("   Recovery Factor: {:.2}", results.recovery_factor);
    info!("   Trades per Day: {:.2}", results.trades_per_day);
    info!("   Symbols Traded: {:?}", results.symbols_traded);
}


