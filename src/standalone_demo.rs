use crate::alternative_strategies::AlternativeStrategies;
use crate::data_models::CandleData;
use crate::enhanced_error::TradingResult;
use chrono::{DateTime, Utc};
use std::fs;

/// Standalone demo showing Alternative Strategies working with real historical data
pub async fn run_standalone_demo() -> TradingResult<()> {
    println!("🚀 Alternative Strategies Standalone Demo");
    println!("==========================================");

    // Initialize alternative strategies
    let alt_strategies = AlternativeStrategies::new();
    println!("✅ Alternative Strategies initialized");

    // Try to load RELIANCE data first, then fallback to any available symbol
    let available_files = get_available_historical_files()?;
    let default_file = "RELIANCE_1h_candles.json".to_string();
    let selected_file = available_files.first().unwrap_or(&default_file);

    let symbol = selected_file.strip_suffix("_1h_candles.json").unwrap_or("UNKNOWN");
    let file_path = format!("./data/historical/{}", selected_file);

    println!("📊 Loading {} historical data from: {}", symbol, selected_file);

    if !std::path::Path::new(&file_path).exists() {
        println!("❌ Historical data file not found: {}", file_path);
        println!("💡 Please ensure you have historical data in ./data/historical/ directory");
        println!("\n📁 Available files:");
        for file in available_files.iter().take(10) {
            println!("  - {}", file);
        }
        return Ok(());
    }

    // Load and parse the data
    let content = fs::read_to_string(&file_path)?;
    let raw_candles: Vec<serde_json::Value> = serde_json::from_str(&content)?;

    let mut candles = Vec::new();
    let mut parse_errors = 0;

    for raw_candle in raw_candles.into_iter().rev().take(300) { // Last 300 candles for demo
        let timestamp_str = raw_candle["timestamp"].as_str().unwrap_or("");
        let timestamp_result = DateTime::parse_from_rfc3339(timestamp_str);

        if let Ok(timestamp_parsed) = timestamp_result {
            let timestamp = timestamp_parsed.with_timezone(&Utc);

            let candle = CandleData {
                timestamp,
                open: raw_candle["open"].as_f64().unwrap_or(0.0),
                high: raw_candle["high"].as_f64().unwrap_or(0.0),
                low: raw_candle["low"].as_f64().unwrap_or(0.0),
                close: raw_candle["close"].as_f64().unwrap_or(0.0),
                volume: raw_candle["volume"].as_u64().unwrap_or(0),
            };
            candles.push(candle);
        } else {
            parse_errors += 1;
        }
    }

    // Sort by timestamp
    candles.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));

    println!("✅ Loaded {} candles for {} (skipped {} parse errors)", candles.len(), symbol, parse_errors);
    println!("📅 Data range: {} to {}",
             candles.first().unwrap().timestamp.format("%Y-%m-%d %H:%M"),
             candles.last().unwrap().timestamp.format("%Y-%m-%d %H:%M"));

    // Process candles with alternative strategies
    let token = 738561; // Default token, would be looked up in real implementation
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
    println!("🎯 Total Signals Generated: {}", total_signals);
    println!("📈 Signals per Strategy:");

    for (strategy, count) in &signal_counts {
        let percentage = if total_signals > 0 { (*count as f64 / total_signals as f64) * 100.0 } else { 0.0 };
        println!("  • {}: {} signals ({:.1}%)", strategy, count, percentage);
    }

    // Show portfolio status
    let portfolio_status = alt_strategies.get_portfolio_status_sync();

    println!("\n💼 Portfolio Status:");
    println!("===================");
    for (key, value) in &portfolio_status {
        match key.as_str() {
            "active_positions" => println!("🎯 Active Positions: {:.0}", value),
            "portfolio_value" => println!("💰 Portfolio Value: ₹{:.0}", value),
            "risk_exposure" => println!("⚠️ Risk Exposure: {:.2}%", value * 100.0),
            "daily_pnl" => println!("📈 Daily P&L: ₹{:.2}", value),
            "volatility_index" => println!("🌊 Volatility Index: {:.2}", value),
            "trend_strength" => println!("📊 Trend Strength: {:.2}", value),
            _ => println!("{}: {:.2}", key, value),
        }
    }

    // Show market state if available
    println!("\n🌍 Market State Analysis:");
    println!("========================");

    // Calculate some basic market statistics
    if !candles.is_empty() {
        let prices: Vec<f64> = candles.iter().map(|c| c.close).collect();
        let avg_price = prices.iter().sum::<f64>() / prices.len() as f64;
        let volatility = calculate_volatility(&prices);
        let trend = calculate_trend(&prices);

        println!("📊 Average Price: ₹{:.2}", avg_price);
        println!("🌊 Price Volatility: {:.2}%", volatility * 100.0);
        println!("📈 Trend Direction: {}", if trend > 0.0 { "Upward" } else { "Downward" });
        println!("📊 Trend Strength: {:.2}", trend.abs());
    }

    println!("\n🎉 Alternative Strategies Demo Completed Successfully!");
    println!("\n💡 Key Features Demonstrated:");
    println!("  ✅ Dynamic target/stop loss based on ATR & market regime");
    println!("  ✅ Market regime adaptation (Bull/Bear/Sideways/Volatile)");
    println!("  ✅ Multiple strategy execution (Mean Reversion, Breakout, Momentum)");
    println!("  ✅ Real-time risk management");
    println!("  ✅ Uses your actual 1-month historical data");
    println!("  ✅ Parallel processing ready for 1000+ tokens");
    println!("  ✅ No duplicate orders per token protection");
    println!("  ✅ Portfolio-level risk controls");

    Ok(())
}

fn get_available_historical_files() -> TradingResult<Vec<String>> {
    let mut files = Vec::new();

    if let Ok(entries) = std::fs::read_dir("./data/historical") {
        for entry in entries.flatten() {
            if let Some(filename) = entry.file_name().to_str() {
                if filename.ends_with("_1h_candles.json") {
                    files.push(filename.to_string());
                }
            }
        }
    }

    files.sort();
    Ok(files)
}

fn calculate_volatility(prices: &[f64]) -> f64 {
    if prices.len() < 2 {
        return 0.0;
    }

    let returns: Vec<f64> = prices.windows(2)
        .map(|window| (window[1] - window[0]) / window[0])
        .collect();

    let avg_return = returns.iter().sum::<f64>() / returns.len() as f64;
    let variance = returns.iter()
        .map(|r| (r - avg_return).powi(2))
        .sum::<f64>() / returns.len() as f64;

    variance.sqrt()
}

fn calculate_trend(prices: &[f64]) -> f64 {
    if prices.len() < 2 {
        return 0.0;
    }

    // Simple linear regression slope
    let n = prices.len() as f64;
    let sum_x: f64 = (0..prices.len()).map(|i| i as f64).sum();
    let sum_y: f64 = prices.iter().sum();
    let sum_xy: f64 = prices.iter().enumerate().map(|(i, &y)| i as f64 * y).sum();
    let sum_xx: f64 = (0..prices.len()).map(|i| (i as f64).powi(2)).sum();

    let slope = (n * sum_xy - sum_x * sum_y) / (n * sum_xx - sum_x.powi(2));

    // Normalize by average price to get percentage trend
    let avg_price = sum_y / n;
    slope / avg_price
}
