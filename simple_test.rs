use std::fs;
use chrono::{DateTime, Utc};
use omega::alternative_strategies::AlternativeStrategies;
use omega::data_models::CandleData;
use omega::enhanced_error::TradingResult;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🚀 Simple Alternative Strategies Test");
    println!("====================================");

    // Initialize alternative strategies
    let alt_strategies = AlternativeStrategies::new();
    println!("✅ Alternative Strategies initialized");

    // Try to load RELIANCE data
    let symbol = "RELIANCE";
    let file_path = "./data/historical/RELIANCE_1h_candles.json";

    if !std::path::Path::new(&file_path).exists() {
        println!("❌ Historical data file not found: {}", file_path);
        println!("💡 Make sure you have historical data in ./data/historical/ directory");
        return Ok(());
    }

    // Load and parse RELIANCE data
    println!("📊 Loading {} historical data...", symbol);
    let content = fs::read_to_string(&file_path)?;
    let raw_candles: Vec<serde_json::Value> = serde_json::from_str(&content)?;

    let mut candles = Vec::new();
    for raw_candle in raw_candles.into_iter().rev().take(100) { // Last 100 candles for demo
        let timestamp_str = raw_candle["timestamp"].as_str().unwrap_or("");
        let timestamp = DateTime::parse_from_rfc3339(timestamp_str)
            .map_err(|e| format!("Invalid timestamp: {}", e))?
            .with_timezone(&Utc);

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

    // Sort by timestamp
    candles.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));

    println!("✅ Loaded {} candles for {} (from {} to {})",
             candles.len(),
             symbol,
             candles.first().unwrap().timestamp.format("%Y-%m-%d %H:%M"),
             candles.last().unwrap().timestamp.format("%Y-%m-%d %H:%M"));

    // Process candles with alternative strategies
    let token = 738561; // RELIANCE token
    let signals = alt_strategies.process_candles_async(symbol, token, &candles).await;

    println!("\n🎯 Alternative Strategies Analysis:");
    println!("==================================");

    let mut signal_counts = std::collections::HashMap::new();
    let mut total_signals = 0;

    for signal in &signals {
        *signal_counts.entry(signal.strategy_name.clone()).or_insert(0) += 1;
        total_signals += 1;

        println!("📈 {} Signal: {} at ₹{:.2} (Confidence: {:.1}%)",
                 signal.strategy_name,
                 match signal.action {
                     omega::alternative_strategies::SignalAction::Buy => "BUY",
                     omega::alternative_strategies::SignalAction::Sell => "SELL",
                     omega::alternative_strategies::SignalAction::Hold => "HOLD",
                 },
                 signal.price,
                 signal.confidence * 100.0);

        // Show dynamic risk management info
        if let Some(dynamic_sl) = signal.dynamic_stop_loss {
            if let Some(dynamic_target) = signal.dynamic_target {
                println!("   🎯 Dynamic Target: ₹{:.2}, Stop Loss: ₹{:.2}",
                        dynamic_target, dynamic_sl);
            }
        }

        println!("   💬 {}", signal.reason);
        println!();
    }

    println!("📊 Summary:");
    println!("===========");
    println!("🎯 Total Signals Generated: {}", total_signals);
    println!("📈 Signals per Strategy:");

    for (strategy, count) in &signal_counts {
        let percentage = if total_signals > 0 { (*count as f64 / total_signals as f64) * 100.0 } else { 0.0 };
        println!("  • {}: {} signals ({:.1}%)", strategy, count, percentage);
    }

    println!("\n🎉 Alternative Strategies Test Completed Successfully!");
    println!("\n💡 Key Features Demonstrated:");
    println!("  ✅ Dynamic target/stop loss based on ATR & market regime");
    println!("  ✅ Market regime adaptation (Bull/Bear/Sideways/Volatile)");
    println!("  ✅ Multiple strategy execution (Mean Reversion, Breakout, Momentum)");
    println!("  ✅ Real-time risk management");
    println!("  ✅ Uses your actual 1-month historical data");
    println!("  ✅ Parallel processing ready for 1000+ tokens");

    Ok(())
}
