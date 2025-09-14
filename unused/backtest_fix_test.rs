use crate::backtest_data_loader::BacktestDataLoader;
use crate::enhanced_error::{TradingError, ErrorContext, TradingResult};
use crate::logger::LogCategory;
use chrono::{Utc, Duration};

/// Test the backtest data loader to ensure it works with 1 month of 1H data
pub async fn test_backtest_data_loader() -> TradingResult<()> {
    crate::trading_info!(LogCategory::Backtest, "🧪 Testing Backtest Data Loader");
    
    let mut loader = BacktestDataLoader::new("data");
    
    // Test 1: Load token mapping
    crate::trading_info!(LogCategory::Backtest, "📋 Test 1: Loading token mapping");
    loader.load_token_mapping()?;
    crate::trading_info!(LogCategory::Backtest, "✅ Token mapping loaded successfully");
    
    // Test 2: Find available symbols
    crate::trading_info!(LogCategory::Backtest, "🔍 Test 2: Finding symbols with 1H data");
    let symbols = loader.load_available_symbols()?;
    crate::trading_info!(LogCategory::Backtest, "✅ Found {} symbols with 1H data", symbols.len());
    
    if symbols.is_empty() {
        crate::trading_warn!(LogCategory::Backtest, "⚠️ No symbols found with 1H data");
        return Ok(());
    }
    
    // Test 3: Get data statistics
    crate::trading_info!(LogCategory::Backtest, "📊 Test 3: Getting data statistics");
    let stats = loader.get_data_stats()?;
    stats.print_summary();
    
    // Test 4: Load 1H data for first few symbols
    let test_symbols = symbols.iter().take(3).collect::<Vec<_>>();
    crate::trading_info!(LogCategory::Backtest, "📈 Test 4: Loading 1H data for test symbols: {:?}", test_symbols);
    
    let start_date = Utc::now() - Duration::days(30);
    let end_date = Utc::now();
    
    for symbol in test_symbols {
        crate::trading_info!(LogCategory::Backtest, "🔍 Testing symbol: {}", symbol);
        
        let candles = loader.load_1h_candles(symbol, Some(start_date), Some(end_date))?;
        crate::trading_info!(LogCategory::Backtest, "✅ Loaded {} candles for {}", candles.len(), symbol);
        
        if !candles.is_empty() {
            let first_candle = &candles[0];
            let last_candle = &candles[candles.len() - 1];
            
            crate::trading_info!(LogCategory::Backtest, "   📅 Date range: {} to {}", 
                first_candle.timestamp.format("%Y-%m-%d %H:%M"),
                last_candle.timestamp.format("%Y-%m-%d %H:%M")
            );
            crate::trading_info!(LogCategory::Backtest, "   💰 Price range: {:.2} to {:.2}", 
                candles.iter().map(|c| c.low).fold(f64::INFINITY, f64::min),
                candles.iter().map(|c| c.high).fold(0.0, f64::max)
            );
        }
    }
    
    // Test 5: Load all data
    crate::trading_info!(LogCategory::Backtest, "📊 Test 5: Loading all 1H data");
    let all_data = loader.load_all_1h_data(Some(start_date), Some(end_date))?;
    crate::trading_info!(LogCategory::Backtest, "✅ Loaded data for {} symbols", all_data.len());
    
    let total_candles: usize = all_data.values().map(|candles| candles.len()).sum();
    crate::trading_info!(LogCategory::Backtest, "📊 Total candles loaded: {}", total_candles);
    
    crate::trading_info!(LogCategory::Backtest, "🎉 All backtest data loader tests passed!");
    
    Ok(())
}
