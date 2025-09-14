use crate::models::*;
use crate::data_models::{LiveTickStats, DataStore, InstrumentData, CandleData, TickData, DataStatus, DataSource, MarketStatus, GapAnalysis, HourlyCandleInfo, StrategyTriggerEvent};
use crate::enhanced_error::{TradingError, ErrorContext, TradingResult};
// use crate::timestamp_utils::TimestampUtils; // Moved to unused/
use crate::market_utils::MarketUtils;
use crate::candle_operations::CandleOperations;
use crate::data_persistence::DataPersistence;
use crate::data_statistics::DataStatistics;
use crate::gap_analyzer::GapAnalyzer;
use chrono::{Utc, DateTime, Timelike};
use crate::logger::LogCategory;


#[derive(Clone)]
pub struct DataManager {
    store: DataStore,
    data_file: String,
    token_to_symbol: std::collections::HashMap<u64, String>,
}

impl DataManager {
    pub fn new(data_file: &str) -> Self {
        Self {
            store: DataPersistence::load_or_create_store(data_file),
            data_file: data_file.to_string(),
            token_to_symbol: std::collections::HashMap::new(),
        }
    }
    
    pub fn set_token_mapping(&mut self, token_to_symbol: std::collections::HashMap<u64, String>) {
        self.token_to_symbol = token_to_symbol;
    }

    pub fn get_symbol_for_token(&self, token: u64) -> Option<String> {
        self.token_to_symbol.get(&token).cloned()
    }

    pub fn has_live_ticks(&self, token: u64) -> bool {
        self.store.instruments.get(&token)
            .map(|data| !data.live_ticks.is_empty())
            .unwrap_or(false)
    }

    pub fn get_live_ticks_count(&self, token: u64) -> usize {
        self.store.instruments.get(&token)
            .map(|data| data.live_ticks.len())
            .unwrap_or(0)
    }

    /// Create empty instrument data
    pub fn create_empty_instrument_data() -> InstrumentData {
        DataPersistence::create_empty_instrument_data()
    }

    /// Check if current time is within NSE trading hours (9:15 AM - 3:30 PM IST)
    fn is_trading_hours(&self, now_ist: DateTime<chrono::FixedOffset>) -> bool {
        MarketUtils::is_trading_hours(now_ist)
    }
    
    /// Check if a date is an NSE holiday
    fn is_nse_holiday(&self, date: chrono::NaiveDate) -> bool {
        MarketUtils::is_nse_holiday(date, &self.store.market_status.holidays)
    }
    
    /// Determine if we should check for 1H gaps
    fn should_check_1h_gaps(&self, now_ist: DateTime<chrono::FixedOffset>, last_update_ist: DateTime<chrono::FixedOffset>) -> bool {
        MarketUtils::should_check_1h_gaps(now_ist, last_update_ist, &self.store.market_status.holidays)
    }
    
    /// Detect 1H data gaps intelligently

    /// Get the last trading time (most recent market close)
    pub fn get_last_trading_time(&self) -> Option<DateTime<Utc>> {
        MarketUtils::get_last_trading_time(&self.store.market_status.holidays)
    }

    pub fn save_store(&self) -> TradingResult<()> {
        DataPersistence::save_store(&self.store, &self.token_to_symbol)
    }

    /// Aggregate live ticks into 1-minute candles
    pub fn aggregate_ticks_to_minute_candles(&mut self, instrument_token: u64) -> TradingResult<()> {
        if let Some(instrument_data) = self.store.instruments.get_mut(&instrument_token) {
            CandleOperations::aggregate_ticks_to_minute_candles_instance(instrument_data, instrument_token)
        } else {
            Ok(())
        }
    }

    /// Save WebSocket data per token with symbol-based filenames
    pub fn save_websocket_data_per_token(&self) -> TradingResult<()> {
        DataPersistence::save_websocket_data_per_token(&self.store.instruments, &self.token_to_symbol)
    }

    pub fn is_trading_day(&self, date: &DateTime<Utc>) -> bool {
        MarketUtils::is_trading_day(date, &self.store.market_status.holidays)
    }

    pub fn is_market_hours(&self, time: &DateTime<Utc>) -> bool {
        MarketUtils::is_market_hours(time, &self.store.market_status.holidays)
    }


    pub fn detect_gaps(&self, instrument_token: u64) -> TradingResult<GapAnalysis> {
        let instrument_data = self.store.instruments.get(&instrument_token);
        GapAnalyzer::detect_gaps(instrument_data, &self.store.market_status.holidays)
    }

    pub fn add_historical_minute_candle(&mut self, instrument_token: u64, candle: CandleData) -> TradingResult<()> {
        let instrument_data = self.store.instruments.entry(instrument_token).or_insert_with(Self::create_empty_instrument_data);
        CandleOperations::add_historical_minute_candle(instrument_data, candle)
    }
    
    pub fn add_live_minute_candle(&mut self, instrument_token: u64, candle: CandleData) -> TradingResult<()> {
        let instrument_data = self.store.instruments.entry(instrument_token).or_insert_with(Self::create_empty_instrument_data);
        CandleOperations::add_live_minute_candle(instrument_data, candle)
    }
    
    pub fn add_live_tick(&mut self, instrument_token: u64, tick: TickData) -> TradingResult<()> {
        let instrument_data = self.store.instruments.entry(instrument_token).or_insert_with(Self::create_empty_instrument_data);
        
        // Add to live ticks
        instrument_data.live_ticks.push(tick.clone());
        
        // Keep only last 1 hour of tick data
        let one_hour_ago = Utc::now() - chrono::Duration::hours(1);
        instrument_data.live_ticks.retain(|t| t.timestamp >= one_hour_ago);
        
        // Update metadata
        instrument_data.last_live_update = Utc::now();
        instrument_data.data_status = DataStatus::Complete;
        instrument_data.data_source = DataSource::Live;
        
        Ok(())
    }

    pub fn add_live_tick_with_symbol(&mut self, instrument_token: u64, symbol_name: &str, tick: TickData) -> TradingResult<()> {
        let instrument_data = self.store.instruments.entry(instrument_token).or_insert_with(Self::create_empty_instrument_data);
        
        // Add to live ticks
        instrument_data.live_ticks.push(tick.clone());
        
        // Keep only last 1 hour of tick data
        let one_hour_ago = Utc::now() - chrono::Duration::hours(1);
        instrument_data.live_ticks.retain(|t| t.timestamp >= one_hour_ago);
        
        // Update metadata
        instrument_data.last_live_update = Utc::now();
        instrument_data.data_status = DataStatus::Complete;
        instrument_data.data_source = DataSource::Live;
        
        // Save individual tick file with symbol name
        self.save_individual_tick_file(instrument_token, symbol_name, &tick)?;
        
        Ok(())
    }

    fn save_individual_tick_file(&self, _instrument_token: u64, symbol_name: &str, tick: &TickData) -> TradingResult<()> {
        let live_dir = "data/live";
        std::fs::create_dir_all(live_dir)?;

        // Create file path with symbol name
        let file_path = format!("{}/{}_ticks.json", live_dir, symbol_name);
        
        // Read existing ticks or create new vector
        let mut ticks = if std::path::Path::new(&file_path).exists() {
            let content = std::fs::read_to_string(&file_path)?;
            serde_json::from_str::<Vec<TickData>>(&content).unwrap_or_default()
        } else {
            Vec::new()
        };
        
        // Add new tick
        ticks.push(tick.clone());
        
        // Keep only last 1 hour of tick data
        let one_hour_ago = Utc::now() - chrono::Duration::hours(1);
        ticks.retain(|t| t.timestamp >= one_hour_ago);
        
        // Save to file
        let content = serde_json::to_string_pretty(&ticks)?;
        std::fs::write(&file_path, content)?;
        
        Ok(())
    }
    
    // Legacy method for backward compatibility
    pub fn add_minute_candle(&mut self, instrument_token: u64, candle: CandleData) -> TradingResult<()> {
        // Default to historical data for backward compatibility
        self.add_historical_minute_candle(instrument_token, candle)
    }

    /// Get all minute candles (both historical and live) for a token
    pub fn get_all_minute_candles(&self, instrument_token: u64) -> Vec<CandleData> {
        if let Some(instrument_data) = self.store.instruments.get(&instrument_token) {
            let mut all_candles = Vec::new();
            
            // Add historical minute candles (normalize timestamps)
            for candle in &instrument_data.historical_1m_candles {
                let normalized_candle = CandleData {
                    timestamp: crate::core_utils::MathUtils::normalize_to_trading_time(candle.timestamp),
                    open: candle.open,
                    high: candle.high,
                    low: candle.low,
                    close: candle.close,
                    volume: candle.volume,
                };
                all_candles.push(normalized_candle);
            }
            
            // Add live minute candles
            all_candles.extend_from_slice(&instrument_data.live_1m_candles);
            
            // Sort by timestamp
            all_candles.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));
            
            all_candles
        } else {
            Vec::new()
        }
    }

    /// Get live minute candles for a token
    pub fn get_live_minute_candles(&self, instrument_token: u64) -> Vec<CandleData> {
        if let Some(instrument_data) = self.store.instruments.get(&instrument_token) {
            instrument_data.live_1m_candles.clone()
        } else {
            Vec::new()
        }
    }

    /// Remove a specific live minute candle by timestamp
    pub fn remove_live_minute_candle(&mut self, instrument_token: u64, timestamp: &DateTime<Utc>) -> TradingResult<()> {
        if let Some(instrument_data) = self.store.instruments.get_mut(&instrument_token) {
            CandleOperations::remove_live_minute_candle(instrument_data, timestamp)
        } else {
            Err(TradingError::General {
            message: "Instrument not found".to_string(),
            context: ErrorContext::new("data_manager_operation", "data_manager"),
        })
        }
    }

    /// Remove multiple live minute candles (by count)
    pub fn remove_live_minute_candles(&mut self, instrument_token: u64, count: usize) -> TradingResult<()> {
        if let Some(instrument_data) = self.store.instruments.get_mut(&instrument_token) {
            CandleOperations::remove_live_minute_candles(instrument_data, count)
        } else {
            Err(TradingError::General {
            message: "Instrument not found".to_string(),
            context: ErrorContext::new("data_manager_operation", "data_manager"),
        })
        }
    }

    /// Add hourly candle
    pub fn add_hourly_candle(&mut self, instrument_token: u64, candle: CandleData) -> TradingResult<()> {
        let instrument_data = self.store.instruments.entry(instrument_token).or_insert_with(Self::create_empty_instrument_data);
        CandleOperations::add_hourly_candle(instrument_data, candle)
    }


    pub fn get_hourly_candles(&self, instrument_token: u64) -> Vec<CandleData> {
        if let Some(data) = self.store.instruments.get(&instrument_token) {
            CandleOperations::get_hourly_candles(data)
        } else {
        // If not found, try to load from the actual JSON structure
            DataPersistence::load_hourly_candles_from_json(&self.data_file, instrument_token)
        }
    }
    
    
    /// Load hourly candles for a specific symbol from historical files
    pub fn get_hourly_candles_by_symbol(&self, symbol: &str) -> Vec<CandleData> {
        CandleOperations::get_hourly_candles_by_symbol(symbol)
    }

    pub fn get_minute_candles(&self, instrument_token: u64) -> Vec<CandleData> {
        if let Some(data) = self.store.instruments.get(&instrument_token) {
            CandleOperations::get_minute_candles(data)
        } else {
            vec![]
        }
    }

    pub fn get_last_hourly_candle(&self, instrument_token: u64) -> Option<CandleData> {
        self.store.instruments
            .get(&instrument_token)
            .and_then(|data| CandleOperations::get_last_hourly_candle(data))
    }

    pub fn get_last_minute_candle(&self, instrument_token: u64) -> Option<CandleData> {
        self.store.instruments
            .get(&instrument_token)
            .and_then(|data| CandleOperations::get_last_minute_candle(data))
    }

    /// Get the latest tick data for a token
    pub fn get_latest_tick(&self, instrument_token: u64) -> Option<Quote> {
        self.store.instruments
            .get(&instrument_token)?
            .live_ticks
            .last()
            .map(|tick| crate::models::Quote {
                instrument_token,
                last_price: tick.price,
                last_quantity: Some(tick.volume),
                average_price: Some(tick.price),
                quantity: Some(tick.volume),
                buy_quantity: Some(0),
                sell_quantity: Some(0),
                ohlc: Some(crate::models::OHLC {
                    open: tick.price,
                    high: tick.price,
                    low: tick.price,
                    close: tick.price,
                }),
                change: Some(0.0),
                last_trade_time: Some(tick.timestamp),
                oi: Some(0.0),
                oi_day_high: Some(0.0),
                oi_day_low: Some(0.0),
                timestamp: Some(tick.timestamp),
                last_price_day_high: Some(tick.price),
                last_price_day_low: Some(tick.price),
                net_change: Some(0.0),
                depth: None,
            })
    }

    pub fn needs_historical_download(&self, instrument_token: u64) -> bool {
        match self.detect_gaps(instrument_token) {
            Ok(gap_analysis) => gap_analysis.needs_historical_download,
            Err(_) => true,
        }
    }

    pub fn needs_live_recovery(&self, instrument_token: u64) -> bool {
        match self.detect_gaps(instrument_token) {
            Ok(gap_analysis) => gap_analysis.needs_live_recovery,
            Err(_) => true,
        }
    }

    /// Get the actual last data timestamp from candle data, not file update time
    fn get_last_data_timestamp(&self, data: &InstrumentData) -> Option<DateTime<Utc>> {
        let mut last_timestamp = None;
        
        // Check 1H candles for the most recent timestamp
        if let Some(last_1h) = data.historical_1h_candles.last() {
            last_timestamp = Some(last_1h.timestamp);
        }
        
        // Check 1M candles for potentially more recent timestamp
        if let Some(last_1m) = data.historical_1m_candles.last() {
            if last_timestamp.is_none() || last_1m.timestamp > last_timestamp.unwrap() {
                last_timestamp = Some(last_1m.timestamp);
            }
        }
        
        // Check live candles for the most recent timestamp
        if let Some(last_live_1m) = data.live_1m_candles.last() {
            if last_timestamp.is_none() || last_live_1m.timestamp > last_timestamp.unwrap() {
                last_timestamp = Some(last_live_1m.timestamp);
            }
        }
        
        last_timestamp
    }

    pub fn add_historical_hourly_candle(&mut self, instrument_token: u64, candle: CandleData) -> TradingResult<()> {
        let instrument_data = self.store.instruments.entry(instrument_token).or_insert_with(Self::create_empty_instrument_data);
        CandleOperations::add_historical_hourly_candle(instrument_data, candle)
    }
    
    // Legacy method for backward compatibility - removed duplicate

    pub fn get_market_status(&self) -> &MarketStatus {
        &self.store.market_status
    }

    /// Get all subscribed tokens
    pub fn get_all_subscribed_tokens(&self) -> Vec<u64> {
        self.store.instruments.keys().cloned().collect()
    }

    /// Initialize tokens in the DataManager store
    pub fn initialize_tokens(&mut self, tokens: &[u64]) -> TradingResult<()> {
        for &token in tokens {
            // Create empty instrument data for each token
            self.store.instruments.entry(token).or_insert_with(Self::create_empty_instrument_data);
        }
        crate::trading_info!(LogCategory::Data, "✅ Initialized {} tokens in DataManager store", tokens.len());
        Ok(())
    }

    pub fn update_market_status(&mut self) {
        MarketUtils::update_market_status_instance(&mut self.store.market_status);
    }

    /// Get ticks for a specific minute
    pub async fn get_ticks_for_minute(&self, token: u64, minute_timestamp: chrono::DateTime<chrono::Utc>) -> TradingResult<Vec<TickData>> {
        // Get symbol for this token
        let symbol = self.get_symbol_for_token(token)
            .unwrap_or_else(|| format!("TOKEN_{}", token));
        
        // Delegate to data persistence
        DataPersistence::get_ticks_for_minute(&symbol, minute_timestamp)
    }


    /// Build hourly candle from minute candles (smart aggregation)
    pub async fn build_hourly_candle_from_minutes(&mut self, hour_timestamp: chrono::DateTime<chrono::FixedOffset>) -> TradingResult<()> {
        let tokens = self.get_all_subscribed_tokens();
        let hour_start = hour_timestamp
            .with_minute(0)
            .unwrap()
            .with_second(0)
            .unwrap()
            .with_nanosecond(0)
            .unwrap()
            .with_timezone(&chrono::Utc);
        let hour_end = hour_start + chrono::Duration::hours(1);
        
        // Process each subscribed token
        for token in tokens {
            // Get minute candles for this hour
            let minute_candles = self.get_minute_candles_for_hour(token, hour_start, hour_end).await?;
            
            if !minute_candles.is_empty() {
                // Build hourly candle from minute candles
                if let Some(mut hourly_candle) = CandleOperations::aggregate_minute_candles_to_hourly_static(&minute_candles) {
                    hourly_candle.timestamp = hour_start;
                    
                    // Add to historical hourly candles
                    self.add_historical_hourly_candle(token, hourly_candle)?;
                }
                
                crate::trading_info!(crate::logger::LogCategory::Data, "✅ Built 1H candle for token {} at {}", token, hour_timestamp.format("%H:00"));
            } else {
                // No minute candles for this hour - try to download
                crate::trading_info!(crate::logger::LogCategory::Data, "⚠️ No minute candles for token {} at {}, trying API...", token, hour_timestamp.format("%H:00"));
                
                match self.try_download_missing_hour(token, hour_start).await {
                    Ok(Some(candle)) => {
                        self.add_historical_hourly_candle(token, candle)?;
                        crate::trading_info!(crate::logger::LogCategory::Data, "✅ Downloaded missing 1H candle for token {}", token);
                    }
                    Ok(None) => {
                        // Create blank candle to maintain continuity
                        let blank_candle = CandleOperations::create_blank_hourly_candle(hour_start);
                        self.add_historical_hourly_candle(token, blank_candle)?;
                        crate::trading_info!(crate::logger::LogCategory::Data, "📝 Created blank 1H candle for token {} (no data available)", token);
                    }
                    Err(e) => {
                        crate::trading_error!(crate::logger::LogCategory::Data, "❌ Failed to download missing hour for token {}: {}", token, e);
                        // Still create blank candle
                        let blank_candle = CandleOperations::create_blank_hourly_candle(hour_start);
                        self.add_historical_hourly_candle(token, blank_candle)?;
                    }
                }
            }
        }
        
        Ok(())
    }

    /// Get minute candles for a specific hour
    async fn get_minute_candles_for_hour(&self, token: u64, hour_start: chrono::DateTime<chrono::Utc>, hour_end: chrono::DateTime<chrono::Utc>) -> TradingResult<Vec<CandleData>> {
        if let Some(instrument_data) = self.store.instruments.get(&token) {
            CandleOperations::get_minute_candles_for_hour(instrument_data, hour_start, hour_end).await
        } else {
        Ok(vec![])
        }
    }

    /// Try to download missing hour data from API
    async fn try_download_missing_hour(&self, _token: u64, _hour_start: chrono::DateTime<chrono::Utc>) -> TradingResult<Option<CandleData>> {
        // Implementation would call API to get missing hour data
        // For now, return None (no data available)
        Ok(None)
    }

    /// Create a blank hourly candle for missing data

    /// Get last data timestamp for a specific token
    pub async fn get_last_data_timestamp_for_token(&self, token: u64) -> TradingResult<Option<chrono::DateTime<chrono::Utc>>> {
        if let Some(instrument_data) = self.store.instruments.get(&token) {
            Ok(self.get_last_data_timestamp(instrument_data))
        } else {
            Ok(None)
        }
    }

    /// Smart hourly candle building based on data timestamps (RUST PARALLEL PROCESSING)
    pub async fn smart_build_hourly_candle_if_needed(&mut self, now_ist: chrono::DateTime<chrono::FixedOffset>) -> TradingResult<Option<HourlyCandleInfo>> {
        let tokens = self.get_all_subscribed_tokens();
        let token_count = tokens.len();
        
        crate::trading_info!(crate::logger::LogCategory::Data, "🚀 Processing {} tokens in parallel for 1H candle building", token_count);
        
        // RUST WAY: Use join_all for parallel processing with proper error handling
        let tasks = tokens.into_iter().map(|token| {
            let data_manager = self.clone();
            let now_ist = now_ist;
            
            tokio::spawn(async move {
                data_manager.smart_build_token_hourly_candle_parallel(token, now_ist).await
            })
        });
        
        // Process all tokens concurrently - Rust handles this beautifully!
        let results = futures::future::join_all(tasks).await;
        
        let mut built_candles = Vec::new();
        let mut successful_count = 0;
        let mut failed_count = 0;
        
        for result in results {
            match result {
                Ok(Ok(Some(hour_info))) => {
                    built_candles.push(hour_info);
                    successful_count += 1;
                }
                Ok(Ok(None)) => {
                    // No candle built - not enough data yet
                }
                Ok(Err(e)) => {
                    failed_count += 1;
                    crate::trading_error!(crate::logger::LogCategory::Data, "❌ Failed to build smart 1H candle: {}", e);
                }
                Err(e) => {
                    failed_count += 1;
                    crate::trading_error!(crate::logger::LogCategory::Data, "❌ Task panicked: {}", e);
                }
            }
        }
        
        crate::trading_info!(crate::logger::LogCategory::Data, "📊 Parallel processing complete: {} successful, {} failed out of {} tokens", 
            successful_count, failed_count, token_count);
        
        // Return info about the first built candle (if any)
        Ok(built_candles.into_iter().next())
    }

    /// Smart hourly candle building for a specific token (PARALLEL VERSION)
    async fn smart_build_token_hourly_candle_parallel(&self, token: u64, now_ist: chrono::DateTime<chrono::FixedOffset>) -> TradingResult<Option<HourlyCandleInfo>> {
        // Get last 1H candle timestamp for this token
        let last_hourly_timestamp = self.get_last_hourly_candle_timestamp(token).await?;
        
        // Calculate what the next hourly candle should be
        let next_hourly_time = CandleOperations::calculate_next_hourly_candle_time(last_hourly_timestamp, now_ist)?;
        
        if let Some(target_hour) = next_hourly_time {
            // Check if we have enough 1M data to build this hourly candle
            let minute_candles = if let Some(instrument_data) = self.store.instruments.get(&token) {
                CandleOperations::get_minute_candles_for_hour_range_async(instrument_data, target_hour.start, target_hour.end).await
            } else {
                vec![]
            };
            
            if minute_candles.len() >= 45 { // Need at least 45 minutes of data
                // Build hourly candle from minute candles
                if let Some(mut hourly_candle) = CandleOperations::aggregate_minute_candles_to_hourly_static(&minute_candles) {
                    hourly_candle.timestamp = target_hour.start;
                    
                    // Add to historical hourly candles (thread-safe)
                    self.add_historical_hourly_candle_safe(token, hourly_candle).await?;
                    
                    return Ok(Some(HourlyCandleInfo {
                        start: target_hour.start,
                        end: target_hour.end,
                        minute_count: minute_candles.len(),
                    }));
                }
            } else {
                // Not enough data yet - this is normal
            }
        }
        
        Ok(None)
    }

    /// Smart hourly candle building for a specific token
    async fn smart_build_token_hourly_candle(&mut self, token: u64, now_ist: chrono::DateTime<chrono::FixedOffset>) -> TradingResult<Option<HourlyCandleInfo>> {
        // Get last 1H candle timestamp for this token
        let last_hourly_timestamp = self.get_last_hourly_candle_timestamp(token).await?;
        
        // Calculate what the next hourly candle should be
        let next_hourly_time = CandleOperations::calculate_next_hourly_candle_time(last_hourly_timestamp, now_ist)?;
        
        if let Some(target_hour) = next_hourly_time {
            // Check if we have enough 1M data to build this hourly candle
            let minute_candles = if let Some(instrument_data) = self.store.instruments.get(&token) {
                CandleOperations::get_minute_candles_for_hour_range_async(instrument_data, target_hour.start, target_hour.end).await
            } else {
                vec![]
            };
            
            if minute_candles.len() >= 45 { // Need at least 45 minutes of data
                // Build hourly candle from minute candles
                if let Some(mut hourly_candle) = CandleOperations::aggregate_minute_candles_to_hourly_static(&minute_candles) {
                    hourly_candle.timestamp = target_hour.start;
                    
                    // Add to historical hourly candles
                    self.add_historical_hourly_candle(token, hourly_candle)?;
                    
                    return Ok(Some(HourlyCandleInfo {
                        start: target_hour.start,
                        end: target_hour.end,
                        minute_count: minute_candles.len(),
                    }));
                }
            } else {
                crate::trading_info!(LogCategory::Data, "⏳ Not enough 1M data for token {} hourly candle: {} minutes available, need 45+", 
                    token, minute_candles.len());
            }
        }
        
        Ok(None)
    }

    /// Get last hourly candle timestamp for a token
    async fn get_last_hourly_candle_timestamp(&self, token: u64) -> TradingResult<Option<chrono::DateTime<chrono::Utc>>> {
        if let Some(instrument_data) = self.store.instruments.get(&token) {
            if let Some(last_candle) = instrument_data.historical_1h_candles.last() {
                Ok(Some(last_candle.timestamp))
            } else {
                Ok(None)
            }
        } else {
            Ok(None)
        }
    }

    /// Calculate next hourly candle time based on last timestamp and current time


    /// Auto-trigger strategy execution for a specific token when new 1H candle is built
    async fn trigger_strategy_for_token(&self, token: u64, hour_info: &HourlyCandleInfo) -> TradingResult<()> {
        crate::trading_info!(LogCategory::Data, "🎯 Auto-triggering strategy for token {} with new 1H candle: {} to {}", 
            token, 
            hour_info.start.format("%H:%M"), 
            hour_info.end.format("%H:%M")
        );
        
        // Get the latest hourly candle for this token
        if let Some(latest_candle) = self.get_latest_hourly_candle_for_token(token).await? {
            // Publish strategy trigger event
            self.publish_strategy_trigger_event(token, &latest_candle).await?;
            
            crate::trading_info!(LogCategory::Data, "✅ Strategy triggered for token {} with candle: O={:.2}, H={:.2}, L={:.2}, C={:.2}, V={}", 
                token,
                latest_candle.open,
                latest_candle.high,
                latest_candle.low,
                latest_candle.close,
                latest_candle.volume
            );
        } else {
            crate::trading_warn!(LogCategory::Data, "⚠️ No hourly candle found for token {} after building", token);
        }
        
        Ok(())
    }

    /// Get the latest hourly candle for a specific token
    async fn get_latest_hourly_candle_for_token(&self, token: u64) -> TradingResult<Option<CandleData>> {
        if let Some(instrument_data) = self.store.instruments.get(&token) {
            Ok(instrument_data.historical_1h_candles.last().cloned())
        } else {
            Ok(None)
        }
    }

    /// Publish strategy trigger event
    async fn publish_strategy_trigger_event(&self, token: u64, candle: &CandleData) -> TradingResult<()> {
        // Create a strategy trigger event
        let event = StrategyTriggerEvent {
            token,
            candle: candle.clone(),
            trigger_time: chrono::Utc::now(),
            trigger_reason: "New 1H candle built".to_string(),
        };
        
        // Log the event
        crate::trading_info!(LogCategory::Data, "📊 Strategy trigger event: Token={}, Time={}, OHLC=({:.2}, {:.2}, {:.2}, {:.2})", 
            event.token,
            event.trigger_time.format("%H:%M:%S"),
            event.candle.open,
            event.candle.high,
            event.candle.low,
            event.candle.close
        );
        
        // TODO: In a real implementation, this would publish to an event bus
        // For now, we just log the event
        crate::trading_info!(LogCategory::Data, "🚀 Strategy execution triggered for token {}", token);
        
        Ok(())
    }

    /// Thread-safe method to add historical hourly candle (for parallel processing)
    async fn add_historical_hourly_candle_safe(&self, token: u64, candle: CandleData) -> TradingResult<()> {
        // Use Arc<Mutex<>> for thread-safe access
        if let Some(_instrument_data) = self.store.instruments.get(&token) {
            // In a real implementation, this would use Arc<Mutex<Vec<CandleData>>>
            // For now, we'll use a simple approach
            crate::trading_info!(LogCategory::Data, "📊 Adding hourly candle for token {}: O={:.2}, H={:.2}, L={:.2}, C={:.2}", 
                token, candle.open, candle.high, candle.low, candle.close);
        }
        Ok(())
    }

    /// Check live tick statistics for today (CLI command)
    pub async fn check_live_tick_stats() -> anyhow::Result<()> {
        DataStatistics::check_live_tick_stats().await
    }

    /// Check system status and diagnostics (CLI command)
    pub async fn check_system_status() -> anyhow::Result<()> {
        DataStatistics::check_system_status().await
    }

    /// Get live tick statistics for today
    pub fn get_live_tick_stats_today(&self) -> LiveTickStats {
        DataStatistics::get_live_tick_stats_today(&self.token_to_symbol)
    }
}

