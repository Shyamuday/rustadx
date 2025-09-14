use chrono::{Utc, DateTime, Datelike};
use crate::data_models::{LiveTickStats, TokenTickInfo, TickData};
use crate::logger::LogCategory;
use std::collections::HashMap;
use std::fs;

/// Data statistics and reporting functions
pub struct DataStatistics;

impl DataStatistics {
    /// Check live tick statistics for today (CLI command)
    pub async fn check_live_tick_stats() -> anyhow::Result<()> {
        use crate::token_manager::{ensure_tokens_loaded, get_token_mapping, get_token_count};
        
        crate::trading_info!(LogCategory::Data, "📊 Loading data store to check live tick statistics");
        
        // Ensure tokens are loaded using centralized manager
        ensure_tokens_loaded().await?;
        let token_count = get_token_count().await?;
        crate::trading_info!(LogCategory::Data, "✅ {} tokens loaded via centralized manager", token_count);
        
        // Load the data store
        let mut data_manager = crate::data_manager::DataManager::new("trading_data.json");
        
        // Get token mapping from centralized manager
        let token_to_symbol = get_token_mapping().await?;
        data_manager.set_token_mapping(token_to_symbol);
        crate::trading_info!(LogCategory::Data, "✅ Token mapping loaded for statistics");
        
        // Get live tick statistics
        let stats = data_manager.get_live_tick_stats_today();
        
        // Display the statistics
        println!("\n📊 LIVE TICK STATISTICS FOR TODAY");
        println!("=====================================");
        println!("🕐 Report Time: {}", stats.report_time.format("%Y-%m-%d %H:%M:%S UTC"));
        println!("📈 Total Tokens in System: {}", stats.total_tokens);
        println!("🎯 Tokens with Live Ticks: {}", stats.tokens_with_ticks);
        println!("📊 Total Live Ticks Today: {}", stats.total_ticks_today);
        println!("🕯️ Total Live Candles Today: {}", stats.total_live_candles_today);
        
        if stats.tokens_with_ticks > 0 {
            println!("\n🏆 TOP 10 MOST ACTIVE TOKENS:");
            println!("==============================");
            for (i, token_info) in stats.token_details.iter().take(10).enumerate() {
                println!("{}. Token {}: {} ticks, {} candles", 
                    i + 1, 
                    token_info.token, 
                    token_info.tick_count, 
                    token_info.candle_count
                );
                if let Some(last_tick) = token_info.last_tick_time {
                    println!("   Last tick: {}", last_tick.format("%H:%M:%S UTC"));
                }
            }
            
            if stats.token_details.len() > 10 {
                println!("... and {} more tokens", stats.token_details.len() - 10);
            }
        } else {
            println!("\n❌ No tokens have received live ticks today");
        }
        
        // Calculate percentage
        let percentage = if stats.total_tokens > 0 {
            (stats.tokens_with_ticks as f64 / stats.total_tokens as f64) * 100.0
        } else {
            0.0
        };
        
        println!("\n📈 SUMMARY:");
        println!("===========");
        println!("• {:.1}% of tokens have received live ticks today", percentage);
        println!("• Average ticks per active token: {:.1}", 
            if stats.tokens_with_ticks > 0 { 
                stats.total_ticks_today as f64 / stats.tokens_with_ticks as f64 
            } else { 
                0.0 
            }
        );
        
        Ok(())
    }

    /// Check system status and diagnostics (CLI command)
    pub async fn check_system_status() -> anyhow::Result<()> {
        println!("\n🔍 SYSTEM STATUS DIAGNOSTICS");
        println!("=============================");
        
        // Check current time and market status
        let now = Utc::now();
        let ist_offset = chrono::FixedOffset::east_opt(5 * 3600 + 30 * 60).unwrap();
        let now_ist = now.with_timezone(&ist_offset);
        
        println!("🕐 Current Time: {} IST", now_ist.format("%Y-%m-%d %H:%M:%S"));
        
        // Check if market is open
        let is_weekend = now_ist.weekday() == chrono::Weekday::Sat || now_ist.weekday() == chrono::Weekday::Sun;
        let holidays = crate::market_utils::MarketUtils::get_nse_holidays(now_ist.year());
        let is_holiday = crate::market_utils::MarketUtils::is_nse_holiday(now_ist.date_naive(), &holidays);
        let is_trading_hours = crate::market_utils::MarketUtils::is_trading_hours(now_ist);
        
        println!("📈 Market Status:");
        println!("  • Weekend: {}", if is_weekend { "❌ Yes" } else { "✅ No" });
        println!("  • Holiday: {}", if is_holiday { "❌ Yes" } else { "✅ No" });
        println!("  • Trading Hours: {}", if is_trading_hours { "✅ Yes" } else { "❌ No" });
        
        // Check data store
        let data_manager = crate::data_manager::DataManager::new("trading_data.json");
        let stats = data_manager.get_live_tick_stats_today();
        
        println!("\n📊 Data Status:");
        println!("  • Total Tokens Loaded: {}", stats.total_tokens);
        println!("  • Tokens with Live Data: {}", stats.tokens_with_ticks);
        println!("  • Total Live Ticks Today: {}", stats.total_ticks_today);
        
        // Check token files
        println!("\n📁 Token Files:");
        let token_files = ["tradable_tokens.json", "all_nse_equity_tokens.json", "real_tokens.json"];
        for file in &token_files {
            match fs::metadata(file) {
                Ok(metadata) => {
                    let size = metadata.len();
                    println!("  • {}: ✅ {} bytes", file, size);
                }
                Err(_) => {
                    println!("  • {}: ❌ Not found", file);
                }
            }
        }
        
        // Check log files
        println!("\n📝 Log Files:");
        match fs::read_dir("logs") {
            Ok(entries) => {
                let mut log_count = 0;
                for entry in entries {
                    if let Ok(entry) = entry {
                        if entry.path().extension().and_then(|s| s.to_str()) == Some("log") {
                            log_count += 1;
                        }
                    }
                }
                println!("  • Log directory: ✅ {} log files found", log_count);
            }
            Err(_) => {
                println!("  • Log directory: ❌ Not found");
            }
        }
        
        // Check data directory
        println!("\n💾 Data Directory:");
        match fs::read_dir("data") {
            Ok(entries) => {
                let mut data_count = 0;
                for entry in entries {
                    if let Ok(entry) = entry {
                        if entry.path().is_file() {
                            data_count += 1;
                        }
                    }
                }
                println!("  • Data directory: ✅ {} files found", data_count);
            }
            Err(_) => {
                println!("  • Data directory: ❌ Not found");
            }
        }
        
        // Recommendations
        println!("\n💡 RECOMMENDATIONS:");
        println!("===================");
        
        if stats.total_tokens == 0 {
            println!("❌ No tokens loaded - Run the trading system to load tokens");
        } else if stats.tokens_with_ticks == 0 {
            if is_trading_hours && !is_weekend && !is_holiday {
                println!("❌ No live data received during market hours - Check WebSocket connection");
            } else {
                println!("ℹ️  No live data (market closed or no WebSocket connection)");
            }
        } else {
            println!("✅ System appears to be working correctly");
        }
        
        Ok(())
    }

    /// Get live tick statistics for today
    pub fn get_live_tick_stats_today(token_to_symbol: &HashMap<u64, String>) -> LiveTickStats {
        let now = Utc::now();
        let today_start = now.date_naive().and_hms_opt(0, 0, 0).unwrap().and_utc();
        let today_end = now.date_naive().and_hms_opt(23, 59, 59).unwrap().and_utc();
        
        let mut tokens_with_ticks = 0;
        let mut total_ticks = 0;
        let total_live_candles = 0;
        let mut active_tokens = Vec::new();
        let mut token_details = Vec::new();
        
        // Read from individual token files in data/live/ directory
        if let Ok(entries) = fs::read_dir("data/live") {
            for entry in entries.flatten() {
                if let Some(file_name) = entry.file_name().to_str() {
                    if file_name.ends_with("_ticks.json") {
                        // Extract symbol or token from filename
                        let file_identifier = file_name.strip_suffix("_ticks.json").unwrap_or("");
                        
                        // Try to find token from symbol mapping first
                        let mut token = None;
                        for (t, symbol) in token_to_symbol {
                            if symbol == file_identifier {
                                token = Some(*t);
                                break;
                            }
                        }
                        
                        // If not found in mapping, try parsing as token ID
                        if token.is_none() {
                            if let Ok(parsed_token) = file_identifier.parse::<u64>() {
                                token = Some(parsed_token);
                            }
                        }
                        
                        if let Some(token_id) = token {
                            let mut token_tick_count = 0;
                            let mut last_tick_time = None;
                            
                            // Read tick data from file
                            if let Ok(file_content) = fs::read_to_string(entry.path()) {
                                if let Ok(ticks) = serde_json::from_str::<Vec<TickData>>(&file_content) {
                                    for tick in &ticks {
                                        if tick.timestamp >= today_start && tick.timestamp <= today_end {
                                            token_tick_count += 1;
                                        }
                                        last_tick_time = Some(tick.timestamp);
                                    }
                                }
                            }
                            
                            if token_tick_count > 0 {
                                tokens_with_ticks += 1;
                                total_ticks += token_tick_count;
                                active_tokens.push(token_id);
                                
                                token_details.push(TokenTickInfo {
                                    token: token_id,
                                    tick_count: token_tick_count,
                                    candle_count: 0, // We'll add candle counting later if needed
                                    last_tick_time,
                                    last_update: last_tick_time.unwrap_or(now),
                                });
                            }
                        }
                    }
                }
            }
        }
        
        // Sort by tick count (descending)
        token_details.sort_by(|a, b| b.tick_count.cmp(&a.tick_count));
        
        LiveTickStats {
            total_tokens: active_tokens.len(), // Count of tokens with data
            tokens_with_ticks,
            total_ticks_today: total_ticks,
            total_live_candles_today: total_live_candles,
            active_tokens,
            token_details,
            report_time: now,
        }
    }

    /// Generate data quality report
    pub fn generate_data_quality_report(
        instruments: &HashMap<u64, crate::data_models::InstrumentData>,
        token_to_symbol: &HashMap<u64, String>
    ) -> DataQualityReport {
        let mut report = DataQualityReport::new();
        
        for (token, instrument_data) in instruments {
            let symbol = token_to_symbol.get(token).map(|s| s.as_str()).unwrap_or("UNKNOWN");
            
            let mut token_quality = TokenDataQuality {
                token: *token,
                symbol: symbol.to_string(),
                historical_1h_count: instrument_data.historical_1h_candles.len(),
                historical_1m_count: instrument_data.historical_1m_candles.len(),
                live_1m_count: instrument_data.live_1m_candles.len(),
                live_ticks_count: instrument_data.live_ticks.len(),
                last_historical_update: instrument_data.last_historical_update,
                last_live_update: instrument_data.last_live_update,
                data_status: instrument_data.data_status.clone(),
                data_source: instrument_data.data_source.clone(),
                quality_score: 0.0,
                issues: Vec::new(),
            };
            
            // Calculate quality score
            let mut score = 0.0;
            
            // Historical data score (40%)
            if !instrument_data.historical_1h_candles.is_empty() {
                score += 0.2;
            }
            if !instrument_data.historical_1m_candles.is_empty() {
                score += 0.2;
            }
            
            // Live data score (40%)
            if !instrument_data.live_ticks.is_empty() {
                score += 0.2;
            }
            if !instrument_data.live_1m_candles.is_empty() {
                score += 0.2;
            }
            
            // Data freshness score (20%)
            let now = Utc::now();
            let hours_since_historical = now.signed_duration_since(instrument_data.last_historical_update).num_hours();
            let hours_since_live = now.signed_duration_since(instrument_data.last_live_update).num_hours();
            
            if hours_since_historical < 24 {
                score += 0.1;
            }
            if hours_since_live < 1 {
                score += 0.1;
            }
            
            token_quality.quality_score = score;
            
            // Identify issues
            if instrument_data.historical_1h_candles.is_empty() {
                token_quality.issues.push("No historical 1H data".to_string());
            }
            if instrument_data.historical_1m_candles.is_empty() {
                token_quality.issues.push("No historical 1M data".to_string());
            }
            if instrument_data.live_ticks.is_empty() {
                token_quality.issues.push("No live tick data".to_string());
            }
            if hours_since_historical > 48 {
                token_quality.issues.push("Historical data is stale".to_string());
            }
            if hours_since_live > 2 {
                token_quality.issues.push("Live data is stale".to_string());
            }
            
            report.token_qualities.push(token_quality);
        }
        
        // Calculate overall statistics
        report.total_tokens = instruments.len();
        report.tokens_with_historical_data = report.token_qualities.iter()
            .filter(|t| t.historical_1h_count > 0 || t.historical_1m_count > 0)
            .count();
        report.tokens_with_live_data = report.token_qualities.iter()
            .filter(|t| t.live_ticks_count > 0 || t.live_1m_count > 0)
            .count();
        report.average_quality_score = if !report.token_qualities.is_empty() {
            report.token_qualities.iter().map(|t| t.quality_score).sum::<f64>() / report.token_qualities.len() as f64
        } else {
            0.0
        };
        
        report
    }

    /// Print data quality report
    pub fn print_data_quality_report(report: &DataQualityReport) {
        println!("\n📊 DATA QUALITY REPORT");
        println!("======================");
        println!("📈 Total Tokens: {}", report.total_tokens);
        println!("📊 Tokens with Historical Data: {}", report.tokens_with_historical_data);
        println!("🎯 Tokens with Live Data: {}", report.tokens_with_live_data);
        println!("⭐ Average Quality Score: {:.2}/1.0", report.average_quality_score);
        
        println!("\n🏆 TOP 10 HIGHEST QUALITY TOKENS:");
        println!("==================================");
        let mut sorted_tokens = report.token_qualities.clone();
        sorted_tokens.sort_by(|a, b| b.quality_score.partial_cmp(&a.quality_score).unwrap());
        
        for (i, token_quality) in sorted_tokens.iter().take(10).enumerate() {
            println!("{}. {} ({}): {:.2} - {} issues", 
                i + 1, 
                token_quality.symbol, 
                token_quality.token,
                token_quality.quality_score,
                token_quality.issues.len()
            );
        }
        
        println!("\n⚠️  TOKENS WITH ISSUES:");
        println!("=======================");
        let problem_tokens: Vec<_> = report.token_qualities.iter()
            .filter(|t| !t.issues.is_empty())
            .collect();
        
        if problem_tokens.is_empty() {
            println!("✅ No tokens with issues found!");
        } else {
            for token_quality in problem_tokens.iter().take(20) {
                println!("• {} ({}): {}", 
                    token_quality.symbol, 
                    token_quality.token,
                    token_quality.issues.join(", ")
                );
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct DataQualityReport {
    pub total_tokens: usize,
    pub tokens_with_historical_data: usize,
    pub tokens_with_live_data: usize,
    pub average_quality_score: f64,
    pub token_qualities: Vec<TokenDataQuality>,
}

impl DataQualityReport {
    pub fn new() -> Self {
        Self {
            total_tokens: 0,
            tokens_with_historical_data: 0,
            tokens_with_live_data: 0,
            average_quality_score: 0.0,
            token_qualities: Vec::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct TokenDataQuality {
    pub token: u64,
    pub symbol: String,
    pub historical_1h_count: usize,
    pub historical_1m_count: usize,
    pub live_1m_count: usize,
    pub live_ticks_count: usize,
    pub last_historical_update: DateTime<Utc>,
    pub last_live_update: DateTime<Utc>,
    pub data_status: crate::data_models::DataStatus,
    pub data_source: crate::data_models::DataSource,
    pub quality_score: f64,
    pub issues: Vec<String>,
}
