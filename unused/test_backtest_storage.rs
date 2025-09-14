use std::fs;
use serde_json;
use chrono::Utc;

/// Test backtest results storage
fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🧪 Testing Backtest Results Storage");
    println!("===================================");
    
    // Simulate backtest results
    let mock_results = serde_json::json!({
        "symbol": "RELIANCE",
        "timestamp": Utc::now().to_rfc3339(),
        "initial_capital": 100000.0,
        "final_capital": 105000.0,
        "total_pnl": 5000.0,
        "total_trades": 12,
        "winning_trades": 8,
        "win_rate_percent": 66.7,
        "trades": [
            {
                "action": "BUY",
                "price": 2500.0,
                "quantity": 40.0,
                "pnl": 0.0
            },
            {
                "action": "SELL", 
                "price": 2550.0,
                "quantity": 40.0,
                "pnl": 2000.0
            },
            {
                "action": "BUY",
                "price": 2600.0,
                "quantity": 38.0,
                "pnl": 0.0
            },
            {
                "action": "SELL",
                "price": 2650.0,
                "quantity": 38.0,
                "pnl": 1900.0
            }
        ]
    });
    
    // Save to file
    let filename = format!("backtest_results_minimal_RELIANCE_{}.json", 
        Utc::now().format("%Y%m%d_%H%M%S"));
    
    fs::write(&filename, serde_json::to_string_pretty(&mock_results)?)?;
    
    println!("✅ Results saved to: {}", filename);
    println!("📊 Sample results:");
    println!("   Symbol: {}", mock_results["symbol"]);
    println!("   Initial Capital: ₹{:.0}", mock_results["initial_capital"].as_f64().unwrap());
    println!("   Final Capital: ₹{:.0}", mock_results["final_capital"].as_f64().unwrap());
    println!("   Total PnL: ₹{:.0}", mock_results["total_pnl"].as_f64().unwrap());
    println!("   Win Rate: {:.1}%", mock_results["win_rate_percent"].as_f64().unwrap());
    println!("   Total Trades: {}", mock_results["total_trades"]);
    
    // Show file contents
    println!("\n📁 File contents:");
    let content = fs::read_to_string(&filename)?;
    println!("{}", content);
    
    Ok(())
}
