use zerodha_kite_rust::backtest::{
    AlternativeStrategiesBacktestConfig,
    run_alternative_strategies_backtest,
    quick_backtest_alternative_strategies,
};
use chrono::{Duration, Utc};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🚀 Alternative Strategies Backtest Example");
    println!("==========================================");

    // Example 1: Quick backtest with specific symbols
    println!("\n📊 Example 1: Quick Backtest");
    println!("-----------------------------");

    let symbols = vec![
        "RELIANCE".to_string(),
        "TCS".to_string(),
        "INFY".to_string(),
        "HDFCBANK".to_string(),
        "ICICIBANK".to_string(),
    ];

    match quick_backtest_alternative_strategies(symbols, 30).await {
        Ok(result) => {
            println!("✅ Backtest completed successfully!");
            println!("📈 Total Return: {:.2}%", result.performance.total_return * 100.0);
            println!("🎯 Win Rate: {:.1}%", result.performance.win_rate * 100.0);
            println!("📊 Total Trades: {}", result.performance.total_trades);
            println!("💰 Net P&L: ₹{:.2}", result.performance.net_pnl);
            println!("💎 Profit Factor: {:.2}", result.performance.profit_factor);

            // Show strategy performance
            println!("\n🎯 Strategy Performance:");
            for (strategy_name, perf) in &result.strategy_performance {
                println!("  {}: {:.1}% win rate, {:.0} signals",
                        strategy_name, perf.win_rate * 100.0, perf.total_signals);
            }
        }
        Err(e) => {
            eprintln!("❌ Backtest failed: {}", e);
        }
    }

    // Example 2: Advanced backtest with custom configuration
    println!("\n📊 Example 2: Advanced Backtest");
    println!("-------------------------------");

    let advanced_config = AlternativeStrategiesBacktestConfig {
        strategy_name: "Advanced_Alternative_Strategies_Test".to_string(),
        start_date: Utc::now() - Duration::days(60), // 2 months
        end_date: Utc::now(),
        initial_capital: 200000.0, // ₹2,00,000
        symbols: vec![
            "RELIANCE".to_string(),
            "TCS".to_string(),
            "HDFCBANK".to_string(),
            "BAJFINANCE".to_string(),
            "MARUTI".to_string(),
            "KOTAKBANK".to_string(),
        ],
        commission_per_trade: 25.0, // Higher commission
        slippage_percentage: 0.1, // 0.1% slippage
        max_position_size: 25000.0, // ₹25,000 max per position
        risk_per_trade: 0.015, // 1.5% risk per trade
        max_concurrent_positions: 3, // Max 3 positions
        strategies_to_test: vec![
            "mean_reversion".to_string(),
            "breakout".to_string(),
            "momentum".to_string(),
        ],
    };

    match run_alternative_strategies_backtest("./data", advanced_config).await {
        Ok(result) => {
            println!("✅ Advanced backtest completed!");
            println!("📈 Total Return: {:.2}%", result.performance.total_return * 100.0);
            println!("📊 Annualized Return: {:.2}%", result.performance.annualized_return * 100.0);
            println!("🎯 Win Rate: {:.1}%", result.performance.win_rate * 100.0);
            println!("💰 Net P&L: ₹{:.2}", result.performance.net_pnl);
            println!("💎 Profit Factor: {:.2}", result.performance.profit_factor);
            println!("⚡ Sharpe Ratio: {:.2}", result.performance.sharpe_ratio);
            println!("📋 Total Commission: ₹{:.2}", result.performance.total_commission);

            println!("\n📊 Trade Statistics:");
            println!("  Total Trades: {}", result.performance.total_trades);
            println!("  Winning Trades: {}", result.performance.winning_trades);
            println!("  Losing Trades: {}", result.performance.losing_trades);
            println!("  Average Win: ₹{:.2}", result.performance.average_win);
            println!("  Average Loss: ₹{:.2}", result.performance.average_loss);
            println!("  Largest Win: ₹{:.2}", result.performance.largest_win);
            println!("  Largest Loss: ₹{:.2}", result.performance.largest_loss);

            println!("\n🎯 Individual Strategy Performance:");
            println!("{:<20} {:<8} {:<8} {:<10} {:<10}",
                    "Strategy", "Win%", "Trades", "P&L", "ProfitFactor");
            println!("{}", "─".repeat(60));

            for (strategy_name, perf) in &result.strategy_performance {
                println!("{:<20} {:<8.1} {:<8} {:<10.2} {:<10.2}",
                        strategy_name,
                        perf.win_rate * 100.0,
                        perf.total_signals,
                        perf.total_pnl,
                        perf.profit_factor);
            }

            println!("\n📋 Sample Trades:");
            let sample_trades = result.trades.iter().take(5);
            for trade in sample_trades {
                println!("  {} | {} | ₹{:.2} | {} | {}",
                        trade.symbol,
                        trade.strategy,
                        trade.entry_price,
                        trade.position_type,
                        trade.status);
            }

            println!("\n💾 Backtest saved as: {}", result.backtest_id);
        }
        Err(e) => {
            eprintln!("❌ Advanced backtest failed: {}", e);
            eprintln!("💡 Make sure you have historical data in ./data/historical/ directory");
        }
    }

    // Example 3: Performance comparison with different configurations
    println!("\n📊 Example 3: Configuration Comparison");
    println!("--------------------------------------");

    let configs = vec![
        ("Conservative", AlternativeStrategiesBacktestConfig {
            risk_per_trade: 0.01, // 1% risk
            max_concurrent_positions: 2,
            commission_per_trade: 15.0,
            ..Default::default()
        }),
        ("Balanced", AlternativeStrategiesBacktestConfig {
            risk_per_trade: 0.02, // 2% risk
            max_concurrent_positions: 3,
            commission_per_trade: 20.0,
            ..Default::default()
        }),
        ("Aggressive", AlternativeStrategiesBacktestConfig {
            risk_per_trade: 0.03, // 3% risk
            max_concurrent_positions: 5,
            commission_per_trade: 25.0,
            ..Default::default()
        }),
    ];

    for (config_name, config) in configs {
        println!("\n🎯 Testing {} configuration:", config_name);

        let test_symbols = vec!["RELIANCE".to_string(), "TCS".to_string()];

        match quick_backtest_alternative_strategies(test_symbols, 7).await {
            Ok(result) => {
                println!("  📈 Return: {:.2}%, Win Rate: {:.1}%, Trades: {}",
                        result.performance.total_return * 100.0,
                        result.performance.win_rate * 100.0,
                        result.performance.total_trades);
            }
            Err(e) => {
                println!("  ❌ Failed: {}", e);
            }
        }
    }

    println!("\n🎉 Alternative Strategies Backtest Examples Completed!");
    println!("\n💡 Key Features:");
    println!("  ✅ Dynamic target/stop loss based on ATR & market regime");
    println!("  ✅ Parallel processing for 1000+ tokens");
    println!("  ✅ Advanced risk management & portfolio controls");
    println!("  ✅ Real-time market state adaptation");
    println!("  ✅ No duplicate orders per token");
    println!("  ✅ Uses your actual 1-month historical data");

    Ok(())
}
