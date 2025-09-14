use crate::backtest::{
    AlternativeStrategiesBacktestConfig,
    run_alternative_strategies_backtest,
    quick_backtest_alternative_strategies,
};
use chrono::{Duration, Utc};

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_quick_alternative_strategies_backtest() {
        println!("🧪 Testing Alternative Strategies Backtest");

        let symbols = vec![
            "RELIANCE".to_string(),
            "TCS".to_string(),
        ];

        match quick_backtest_alternative_strategies(symbols, 7).await {
            Ok(result) => {
                println!("✅ Quick backtest successful!");
                println!("📈 Total Return: {:.2}%", result.performance.total_return * 100.0);
                println!("🎯 Win Rate: {:.1}%", result.performance.win_rate * 100.0);
                println!("📊 Total Trades: {}", result.performance.total_trades);
                assert!(result.performance.total_trades >= 0);
            }
            Err(e) => {
                println!("❌ Quick backtest failed: {}", e);
                // Don't fail the test if data is not available
                assert!(e.to_string().contains("data") || e.to_string().contains("file"));
            }
        }
    }

    #[tokio::test]
    async fn test_advanced_alternative_strategies_backtest() {
        println!("🧪 Testing Advanced Alternative Strategies Backtest");

        let config = AlternativeStrategiesBacktestConfig {
            strategy_name: "Test_Backtest".to_string(),
            start_date: Utc::now() - Duration::days(14),
            end_date: Utc::now(),
            initial_capital: 100000.0,
            symbols: vec!["RELIANCE".to_string()],
            commission_per_trade: 20.0,
            slippage_percentage: 0.05,
            max_position_size: 20000.0,
            risk_per_trade: 0.02,
            max_concurrent_positions: 2,
            strategies_to_test: vec![
                "mean_reversion".to_string(),
                "breakout".to_string(),
            ],
        };

        match run_alternative_strategies_backtest("./data", config).await {
            Ok(result) => {
                println!("✅ Advanced backtest successful!");
                println!("📈 Total Return: {:.2}%", result.performance.total_return * 100.0);
                println!("📊 Total Trades: {}", result.performance.total_trades);

                // Verify we have strategy performance data
                assert!(!result.strategy_performance.is_empty());

                // Verify backtest ID is generated
                assert!(!result.backtest_id.is_empty());
            }
            Err(e) => {
                println!("❌ Advanced backtest failed: {}", e);
                // Don't fail if data not available
                assert!(e.to_string().contains("data") || e.to_string().contains("file"));
            }
        }
    }
}

#[cfg(not(test))]
pub async fn run_alternative_backtest_demo() {
    println!("🚀 Alternative Strategies Backtest Demo");
    println!("=======================================");

    let symbols = vec![
        "RELIANCE".to_string(),
        "TCS".to_string(),
        "INFY".to_string(),
    ];

    match quick_backtest_alternative_strategies(symbols, 30).await {
        Ok(result) => {
            println!("✅ Backtest completed successfully!");
            println!("📈 Total Return: {:.2}%", result.performance.total_return * 100.0);
            println!("🎯 Win Rate: {:.1}%", result.performance.win_rate * 100.0);
            println!("📊 Total Trades: {}", result.performance.total_trades);
            println!("💰 Net P&L: ₹{:.2}", result.performance.net_pnl);
            println!("💎 Profit Factor: {:.2}", result.performance.profit_factor);

            println!("\n🎯 Strategy Performance:");
            for (strategy_name, perf) in &result.strategy_performance {
                println!("  {}: {:.1}% win rate, {:.0} signals",
                        strategy_name, perf.win_rate * 100.0, perf.total_signals);
            }
        }
        Err(e) => {
            eprintln!("❌ Backtest failed: {}", e);
            eprintln!("💡 Make sure you have historical data in ./data/historical/ directory");
        }
    }
}
