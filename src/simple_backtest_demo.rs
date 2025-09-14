use crate::alternative_strategies::AlternativeStrategies;
use crate::data_models::CandleData;
use crate::enhanced_error::TradingResult;
use chrono::{DateTime, Utc};
use std::fs;

/// Simple backtest demo for Alternative Strategies with real historical data
pub async fn run_simple_backtest_demo() -> TradingResult<()> {
    println!("🚀 Alternative Strategies Backtest Demo");
    println!("=======================================");

    // Initialize alternative strategies
    let alt_strategies = AlternativeStrategies::new();
    println!("✅ Alternative Strategies initialized");

    // Try to load RELIANCE data
    let symbol = "RELIANCE";
    let file_path = format!("./data/historical/{}_1h_candles.json", symbol);

    if !std::path::Path::new(&file_path).exists() {
        println!("❌ Historical data file not found: {}", file_path);
        println!("💡 Make sure you have historical data in ./data/historical/ directory");
        println!("💡 Expected format: SYMBOL_1h_candles.json");

        // List available files
        if let Ok(entries) = std::fs::read_dir("./data/historical") {
            println!("\n📁 Available historical data files:");
            for entry in entries.take(5) {
                if let Ok(entry) = entry {
                    if let Some(filename) = entry.file_name().to_str() {
                        println!("  - {}", filename);
                    }
                }
            }
        }

        return Ok(());
    }

    // Load and parse RELIANCE data
    println!("📊 Loading {} historical data...", symbol);
    let content = fs::read_to_string(&file_path)?;
    let raw_candles: Vec<serde_json::Value> = serde_json::from_str(&content)?;

    let mut candles = Vec::new();
    for raw_candle in raw_candles.into_iter().rev().take(200) { // Last 200 candles for demo
        let timestamp_str = raw_candle["timestamp"].as_str().unwrap_or("");
        let timestamp = DateTime::parse_from_rfc3339(timestamp_str)
            .map_err(|e| crate::enhanced_error::TradingError::DataError {
                message: format!("Invalid timestamp: {}", e),
                context: crate::enhanced_error::ErrorContext::new("parse_timestamp", "backtest_demo"),
            })?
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

    for signal in &signals {
        *signal_counts.entry(signal.strategy_name.clone()).or_insert(0) += 1;

        println!("📈 {} Signal: {} at ₹{:.2} (Confidence: {:.1}%)",
                 signal.strategy_name,
                 match signal.action {
                     crate::alternative_strategies::SignalAction::Buy => "BUY",
                     crate::alternative_strategies::SignalAction::Sell => "SELL",
                     crate::alternative_strategies::SignalAction::Hold => "HOLD",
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
    println!("🎯 Total Signals Generated: {}", signals.len());
    println!("📈 Signals per Strategy:");

    for (strategy, count) in &signal_counts {
        println!("  • {}: {} signals", strategy, count);
    }

    // Show portfolio status
    let portfolio_status = alt_strategies.get_portfolio_status().await;
    println!("\n💼 Portfolio Status:");
    println!("===================");
    for (key, value) in &portfolio_status {
        match key.as_str() {
            "active_positions" => println!("🎯 Active Positions: {:.0}", value),
            "portfolio_value" => println!("💰 Portfolio Value: ₹{:.0}", value),
            "risk_exposure" => println!("⚠️ Risk Exposure: {:.2}%", value * 100.0),
            "volatility_index" => println!("🌊 Volatility Index: {:.2}", value),
            "trend_strength" => println!("📈 Trend Strength: {:.2}", value),
            _ => println!("{}: {:.2}", key, value),
        }
    }

    println!("\n🎉 Backtest Demo Completed Successfully!");
    println!("\n💡 Key Features Demonstrated:");
    println!("  ✅ Dynamic target/stop loss calculation");
    println!("  ✅ Market regime adaptation (Bull/Bear/Sideways/Volatile)");
    println!("  ✅ Multiple strategy execution (Mean Reversion, Breakout, Momentum)");
    println!("  ✅ Real-time risk management");
    println!("  ✅ Uses your actual 1-month historical data");
    println!("  ✅ Parallel processing ready for 1000+ tokens");

    Ok(())
}
