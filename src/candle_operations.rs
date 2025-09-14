use chrono::{Utc, DateTime, Duration, Timelike};
use crate::data_models::{CandleData, TickData};
use crate::enhanced_error::{TradingError, ErrorContext, TradingResult};
use crate::logger::LogCategory;
use std::collections::HashMap;

/// Candle operations for aggregation, building, and manipulation
pub struct CandleOperations;

impl CandleOperations {
    /// Aggregate live ticks into 1-minute candles
    pub fn aggregate_ticks_to_minute_candles(ticks: &[TickData]) -> Vec<CandleData> {
        if ticks.is_empty() {
            return Vec::new();
        }

        // Group ticks by minute
        let mut minute_groups: HashMap<String, Vec<&TickData>> = HashMap::new();
        
        for tick in ticks {
            let minute_key = tick.timestamp.format("%Y-%m-%d %H:%M").to_string();
            minute_groups.entry(minute_key).or_insert_with(Vec::new).push(tick);
        }

        let mut candles = Vec::new();
        
        // Create 1-minute candles from each group
        for (_minute_key, ticks) in minute_groups {
            if ticks.is_empty() {
                continue;
            }

            // Sort ticks by timestamp
            let mut sorted_ticks = ticks.clone();
            sorted_ticks.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));

            let first_tick = sorted_ticks.first().unwrap();
            let last_tick = sorted_ticks.last().unwrap();

            // Create minute candle
            let minute_candle = CandleData {
                timestamp: first_tick.timestamp
                    .with_second(0)
                    .and_then(|t| t.with_nanosecond(0))
                    .unwrap_or(first_tick.timestamp),
                open: first_tick.price,
                high: sorted_ticks.iter().map(|t| t.price).fold(f64::NEG_INFINITY, f64::max),
                low: sorted_ticks.iter().map(|t| t.price).fold(f64::INFINITY, f64::min),
                close: last_tick.price,
                volume: sorted_ticks.iter().map(|t| t.volume).sum(),
            };

            candles.push(minute_candle);
        }

        candles
    }

    /// Aggregate minute candles to hourly candles
    pub fn aggregate_minute_candles_to_hourly(minute_candles: &[CandleData]) -> Option<CandleData> {
        if minute_candles.is_empty() {
            return None;
        }

        // Group minute candles by hour
        let mut hourly_candles: HashMap<String, Vec<&CandleData>> = HashMap::new();
        
        for candle in minute_candles {
            let hour_key = candle.timestamp.format("%Y-%m-%d %H:00:00").to_string();
            hourly_candles.entry(hour_key).or_insert_with(Vec::new).push(candle);
        }

        // Find the most recent hour with complete data (60 minutes)
        let mut latest_hour: Option<CandleData> = None;
        for (_, candles) in hourly_candles {
            if candles.len() >= 60 { // Complete hour
                let open = candles[0].open;
                let close = candles[candles.len() - 1].close;
                let high = candles.iter().map(|c| c.high).fold(f64::NEG_INFINITY, f64::max);
                let low = candles.iter().map(|c| c.low).fold(f64::INFINITY, f64::min);
                let volume = candles.iter().map(|c| c.volume).sum();
                let timestamp = candles[0].timestamp;

                let hourly_candle = CandleData {
                    timestamp,
                    open,
                    high,
                    low,
                    close,
                    volume,
                };

                if latest_hour.is_none() || hourly_candle.timestamp > latest_hour.as_ref().unwrap().timestamp {
                    latest_hour = Some(hourly_candle);
                }
            }
        }

        latest_hour
    }

    /// Check if a candle should trigger hourly candle creation
    pub fn should_create_hourly_candle(candle: &CandleData) -> bool {
        // Create hourly candle at 15 minutes past the hour
        candle.timestamp.minute() == 15 && candle.timestamp.second() == 0
    }

    /// Create a blank candle for missing data
    pub fn create_blank_candle(timestamp: DateTime<Utc>) -> CandleData {
        CandleData {
            timestamp,
            open: 0.0,
            high: 0.0,
            low: 0.0,
            close: 0.0,
            volume: 0,
        }
    }

    /// Create a blank hourly candle for missing data
    pub fn create_blank_hourly_candle(timestamp: DateTime<Utc>) -> CandleData {
        Self::create_blank_candle(timestamp)
    }

    /// Validate candle data
    pub fn validate_candle(candle: &CandleData) -> TradingResult<()> {
        if candle.open < 0.0 || candle.high < 0.0 || candle.low < 0.0 || candle.close < 0.0 {
            return Err(TradingError::General {
                message: "Candle prices cannot be negative".to_string(),
                context: ErrorContext::new("candle_validation", "candle_operations"),
            });
        }

        if candle.high < candle.low {
            return Err(TradingError::General {
                message: "High price cannot be less than low price".to_string(),
                context: ErrorContext::new("candle_validation", "candle_operations"),
            });
        }

        if candle.high < candle.open || candle.high < candle.close {
            return Err(TradingError::General {
                message: "High price must be >= open and close prices".to_string(),
                context: ErrorContext::new("candle_validation", "candle_operations"),
            });
        }

        if candle.low > candle.open || candle.low > candle.close {
            return Err(TradingError::General {
                message: "Low price must be <= open and close prices".to_string(),
                context: ErrorContext::new("candle_validation", "candle_operations"),
            });
        }

        Ok(())
    }

    /// Clean up old candles based on retention policy
    pub fn cleanup_old_candles(
        candles: &mut Vec<CandleData>,
        retention_days: u64,
        candle_type: &str
    ) -> TradingResult<()> {
        let cutoff_time = Utc::now() - Duration::days(retention_days as i64);
        let original_count = candles.len();
        
        candles.retain(|c| c.timestamp >= cutoff_time);
        
        let removed_count = original_count - candles.len();
        if removed_count > 0 {
            crate::trading_info!(LogCategory::Data, "🧹 Cleaned up {} old {} candles (older than {} days)", 
                removed_count, candle_type, retention_days);
        }
        
        Ok(())
    }

    /// Merge overlapping candles (remove duplicates)
    pub fn merge_overlapping_candles(candles: &mut Vec<CandleData>) -> TradingResult<()> {
        if candles.is_empty() {
            return Ok(());
        }

        // Sort by timestamp
        candles.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));

        let mut merged = Vec::new();
        let mut current = candles[0].clone();

        for candle in candles.iter().skip(1) {
            // If timestamps are the same, merge the candles
            if candle.timestamp == current.timestamp {
                current.high = current.high.max(candle.high);
                current.low = current.low.min(candle.low);
                current.volume += candle.volume;
                // Keep the last close price
                current.close = candle.close;
            } else {
                merged.push(current);
                current = candle.clone();
            }
        }
        merged.push(current);

        *candles = merged;
        Ok(())
    }

    /// Calculate next hourly candle time based on last timestamp and current time
    pub fn calculate_next_hourly_candle_time(
        last_timestamp: Option<DateTime<Utc>>, 
        now_ist: DateTime<chrono::FixedOffset>
    ) -> TradingResult<Option<HourlyRange>> {
        let now_utc = now_ist.with_timezone(&Utc);
        
        if let Some(last_time) = last_timestamp {
            // Calculate next hour after last candle
            let next_hour_start = last_time + Duration::hours(1);
            let next_hour_end = next_hour_start + Duration::hours(1);
            
            // Only build if we're past the start time and within market hours
            if now_utc >= next_hour_start && now_utc >= next_hour_start - Duration::minutes(15) {
                return Ok(Some(HourlyRange {
                    start: next_hour_start,
                    end: next_hour_end,
                }));
            }
        } else {
            // No previous hourly candles - start from 10:00 AM today
            let today_10am = now_ist
                .with_hour(10)
                .unwrap()
                .with_minute(0)
                .unwrap()
                .with_second(0)
                .unwrap()
                .with_nanosecond(0)
                .unwrap()
                .with_timezone(&Utc);
            
            let today_11am = today_10am + Duration::hours(1);
            
            // Only build if we're past 10:00 AM
            if now_utc >= today_10am {
                return Ok(Some(HourlyRange {
                    start: today_10am,
                    end: today_11am,
                }));
            }
        }
        
        Ok(None)
    }

    /// Get minute candles for a specific hour range
    pub fn get_minute_candles_for_hour_range(
        live_candles: &[CandleData],
        historical_candles: &[CandleData],
        hour_start: DateTime<Utc>,
        hour_end: DateTime<Utc>
    ) -> Vec<CandleData> {
        let mut candles = Vec::new();
        
        // Get live minute candles in the range
        for candle in live_candles {
            if candle.timestamp >= hour_start && candle.timestamp < hour_end {
                candles.push(candle.clone());
            }
        }
        
        // Get historical minute candles in the range
        for candle in historical_candles {
            if candle.timestamp >= hour_start && candle.timestamp < hour_end {
                candles.push(candle.clone());
            }
        }
        
        // Sort by timestamp
        candles.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));
        
        candles
    }

    /// Aggregate minute candles to hourly (instance version)
    pub fn aggregate_minute_candles_to_hourly_instance(minute_candles: &[CandleData]) -> Option<CandleData> {
        if minute_candles.is_empty() {
            return None;
        }

        // Group minute candles by hour
        let mut hourly_candles: std::collections::HashMap<String, Vec<&CandleData>> = std::collections::HashMap::new();
        
        for candle in minute_candles {
            let hour_key = candle.timestamp.format("%Y-%m-%d %H:00:00").to_string();
            hourly_candles.entry(hour_key).or_insert_with(Vec::new).push(candle);
        }

        // Find the most recent hour with complete data (60 minutes)
        let mut latest_hour: Option<CandleData> = None;
        for (_, candles) in hourly_candles {
            if candles.len() >= 60 { // Complete hour
                let open = candles[0].open;
                let close = candles[candles.len() - 1].close;
                let high = candles.iter().map(|c| c.high).fold(f64::NEG_INFINITY, f64::max);
                let low = candles.iter().map(|c| c.low).fold(f64::INFINITY, f64::min);
                let volume = candles.iter().map(|c| c.volume).sum();
                let timestamp = candles[0].timestamp;

                let hourly_candle = CandleData {
                    timestamp,
                    open,
                    high,
                    low,
                    close,
                    volume,
                };

                if latest_hour.is_none() || hourly_candle.timestamp > latest_hour.as_ref().unwrap().timestamp {
                    latest_hour = Some(hourly_candle);
                }
            }
        }

        latest_hour
    }

    /// Aggregate minute candles to hourly (static version - duplicate for compatibility)
    pub fn aggregate_minute_candles_to_hourly_static(minute_candles: &[CandleData]) -> Option<CandleData> {
        Self::aggregate_minute_candles_to_hourly_instance(minute_candles)
    }


    /// Get minute candles for hour range (async version with live data)
    pub async fn get_minute_candles_for_hour_range_async(instrument_data: &crate::data_models::InstrumentData, hour_start: DateTime<Utc>, hour_end: DateTime<Utc>) -> Vec<CandleData> {
        let mut candles = Vec::new();
        
        // Get live minute candles in the range
        for candle in &instrument_data.live_1m_candles {
            if candle.timestamp >= hour_start && candle.timestamp < hour_end {
                candles.push(candle.clone());
            }
        }
        
        // Get historical minute candles in the range
        for candle in &instrument_data.historical_1m_candles {
            if candle.timestamp >= hour_start && candle.timestamp < hour_end {
                candles.push(candle.clone());
            }
        }
        
        // Sort by timestamp
        candles.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));
        candles
    }

    /// Add historical minute candle
    pub fn add_historical_minute_candle(instrument_data: &mut crate::data_models::InstrumentData, candle: CandleData) -> TradingResult<()> {
        // Add to historical minute candles
        instrument_data.historical_1m_candles.push(candle);
        
        // Update metadata
        instrument_data.last_historical_update = Utc::now();
        instrument_data.data_status = crate::data_models::DataStatus::Complete;
        instrument_data.data_source = crate::data_models::DataSource::Historical;
        
        Ok(())
    }

    /// Add live minute candle
    pub fn add_live_minute_candle(instrument_data: &mut crate::data_models::InstrumentData, candle: CandleData) -> TradingResult<()> {
        // Add to live minute candles
        instrument_data.live_1m_candles.push(candle);
        
        // Keep only last 1 day of live minute data
        let one_day_ago = Utc::now() - chrono::Duration::days(1);
        instrument_data.live_1m_candles.retain(|c| c.timestamp >= one_day_ago);
        
        // Update metadata
        instrument_data.last_live_update = Utc::now();
        instrument_data.data_status = crate::data_models::DataStatus::Complete;
        instrument_data.data_source = crate::data_models::DataSource::Live;
        
        Ok(())
    }

    /// Get all minute candles (historical + live)
    pub fn get_all_minute_candles(instrument_data: &crate::data_models::InstrumentData) -> Vec<CandleData> {
        let mut all_candles = Vec::new();
        
        // Add historical minute candles
        all_candles.extend(instrument_data.historical_1m_candles.clone());
        
        // Add live minute candles
        all_candles.extend(instrument_data.live_1m_candles.clone());
        
        // Sort by timestamp
        all_candles.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));
        all_candles
    }

    /// Get live minute candles only
    pub fn get_live_minute_candles(instrument_data: &crate::data_models::InstrumentData) -> Vec<CandleData> {
        instrument_data.live_1m_candles.clone()
    }

    /// Remove live minute candle by timestamp
    pub fn remove_live_minute_candle(instrument_data: &mut crate::data_models::InstrumentData, timestamp: &DateTime<Utc>) -> TradingResult<()> {
        instrument_data.live_1m_candles.retain(|c| c.timestamp != *timestamp);
        Ok(())
    }

    /// Remove multiple live minute candles
    pub fn remove_live_minute_candles(instrument_data: &mut crate::data_models::InstrumentData, count: usize) -> TradingResult<()> {
        let remove_count = count.min(instrument_data.live_1m_candles.len());
        instrument_data.live_1m_candles.drain(0..remove_count);
        Ok(())
    }

    /// Add hourly candle
    pub fn add_hourly_candle(instrument_data: &mut crate::data_models::InstrumentData, candle: CandleData) -> TradingResult<()> {
        // Add to historical hourly candles
        instrument_data.historical_1h_candles.push(candle.clone());
        
        // Keep only last 30 days of historical hourly data
        let thirty_days_ago = Utc::now() - chrono::Duration::days(30);
        instrument_data.historical_1h_candles.retain(|c| c.timestamp >= thirty_days_ago);
        
        // Update metadata
        instrument_data.last_historical_update = Utc::now();
        instrument_data.data_status = crate::data_models::DataStatus::Complete;
        instrument_data.data_source = crate::data_models::DataSource::Historical;
        
        Ok(())
    }

    /// Add historical hourly candle
    pub fn add_historical_hourly_candle(instrument_data: &mut crate::data_models::InstrumentData, candle: CandleData) -> TradingResult<()> {
        // Add to historical hourly candles
        instrument_data.historical_1h_candles.push(candle);
        
        // Keep only last 30 days of historical hourly data
        let thirty_days_ago = Utc::now() - chrono::Duration::days(30);
        instrument_data.historical_1h_candles.retain(|c| c.timestamp >= thirty_days_ago);
        
        // Update metadata
        instrument_data.last_historical_update = Utc::now();
        instrument_data.data_status = crate::data_models::DataStatus::Complete;
        instrument_data.data_source = crate::data_models::DataSource::Historical;
        
        Ok(())
    }

    /// Get hourly candles
    pub fn get_hourly_candles(instrument_data: &crate::data_models::InstrumentData) -> Vec<CandleData> {
        if !instrument_data.historical_1h_candles.is_empty() {
            return instrument_data.historical_1h_candles.clone();
        }
        vec![]
    }

    /// Get minute candles
    pub fn get_minute_candles(instrument_data: &crate::data_models::InstrumentData) -> Vec<CandleData> {
        instrument_data.historical_1m_candles.clone()
    }

    /// Get last hourly candle
    pub fn get_last_hourly_candle(instrument_data: &crate::data_models::InstrumentData) -> Option<CandleData> {
        instrument_data.historical_1h_candles.last().cloned()
    }

    /// Get last minute candle
    pub fn get_last_minute_candle(instrument_data: &crate::data_models::InstrumentData) -> Option<CandleData> {
        instrument_data.historical_1m_candles.last().cloned()
    }

    /// Get last hourly candle timestamp
    pub fn get_last_hourly_candle_timestamp(instrument_data: &crate::data_models::InstrumentData) -> Option<DateTime<Utc>> {
        instrument_data.historical_1h_candles.last().map(|c| c.timestamp)
    }

    /// Get latest hourly candle for token
    pub fn get_latest_hourly_candle_for_token(instrument_data: &crate::data_models::InstrumentData) -> Option<CandleData> {
        instrument_data.historical_1h_candles.last().cloned()
    }

    /// Build hourly candle from minute candles (smart aggregation)
    pub async fn build_hourly_candle_from_minutes(
        hour_timestamp: chrono::DateTime<chrono::FixedOffset>,
        tokens: Vec<u64>,
        get_minute_candles_for_hour: impl Fn(u64, chrono::DateTime<chrono::Utc>, chrono::DateTime<chrono::Utc>) -> std::pin::Pin<Box<dyn std::future::Future<Output = TradingResult<Vec<CandleData>>> + Send>>,
        try_download_missing_hour: impl Fn(u64, chrono::DateTime<chrono::Utc>) -> std::pin::Pin<Box<dyn std::future::Future<Output = TradingResult<Option<CandleData>>> + Send>>,
        add_historical_hourly_candle: impl Fn(u64, CandleData) -> TradingResult<()>,
    ) -> TradingResult<()> {
        crate::trading_info!(crate::logger::LogCategory::Data, "🕐 Building 1H candle from minute candles for hour: {}", hour_timestamp.format("%H:00"));
        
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
            let minute_candles = get_minute_candles_for_hour(token, hour_start, hour_end).await?;
            
            if !minute_candles.is_empty() {
                // Build hourly candle from minute candles
                if let Some(mut hourly_candle) = Self::aggregate_minute_candles_to_hourly_static(&minute_candles) {
                    hourly_candle.timestamp = hour_start;
                    
                    // Add to historical hourly candles
                    add_historical_hourly_candle(token, hourly_candle)?;
                }
                
                crate::trading_info!(crate::logger::LogCategory::Data, "✅ Built 1H candle for token {} at {}", token, hour_timestamp.format("%H:00"));
            } else {
                // No minute candles for this hour - try to download
                crate::trading_info!(crate::logger::LogCategory::Data, "⚠️ No minute candles for token {} at {}, trying API...", token, hour_timestamp.format("%H:00"));
                
                match try_download_missing_hour(token, hour_start).await {
                    Ok(Some(candle)) => {
                        add_historical_hourly_candle(token, candle)?;
                        crate::trading_info!(crate::logger::LogCategory::Data, "✅ Downloaded missing 1H candle for token {}", token);
                    }
                    Ok(None) => {
                        // Create blank candle to maintain continuity
                        let blank_candle = Self::create_blank_hourly_candle(hour_start);
                        add_historical_hourly_candle(token, blank_candle)?;
                        crate::trading_info!(crate::logger::LogCategory::Data, "📝 Created blank 1H candle for token {} (no data available)", token);
                    }
                    Err(e) => {
                        crate::trading_error!(crate::logger::LogCategory::Data, "❌ Failed to download missing hour for token {}: {}", token, e);
                        // Still create blank candle
                        let blank_candle = Self::create_blank_hourly_candle(hour_start);
                        add_historical_hourly_candle(token, blank_candle)?;
                    }
                }
            }
        }
        
        Ok(())
    }

    /// Get minute candles for a specific hour
    pub async fn get_minute_candles_for_hour(
        instrument_data: &crate::data_models::InstrumentData,
        hour_start: chrono::DateTime<chrono::Utc>,
        hour_end: chrono::DateTime<chrono::Utc>
    ) -> TradingResult<Vec<CandleData>> {
        // Get minute candles for the hour range
        let minute_candles = Self::get_minute_candles_for_hour_range_async(instrument_data, hour_start, hour_end).await;
        Ok(minute_candles)
    }

    /// Aggregate ticks to minute candles (instance version)
    pub fn aggregate_ticks_to_minute_candles_instance(
        instrument_data: &mut crate::data_models::InstrumentData,
        instrument_token: u64,
    ) -> TradingResult<()> {
        if instrument_data.live_ticks.is_empty() {
            return Ok(());
        }

        // Use CandleOperations to aggregate ticks
        let candles = Self::aggregate_ticks_to_minute_candles(&instrument_data.live_ticks);
        instrument_data.live_1m_candles.extend(candles);

        // Keep only last 1 day of live minute data
        let one_day_ago = chrono::Utc::now() - chrono::Duration::days(1);
        instrument_data.live_1m_candles.retain(|c| c.timestamp >= one_day_ago);

        // Update metadata
        instrument_data.last_live_update = chrono::Utc::now();
        instrument_data.data_status = crate::data_models::DataStatus::Complete;
        instrument_data.data_source = crate::data_models::DataSource::Live;

        crate::trading_info!(crate::logger::LogCategory::Data, "📊 Aggregated {} ticks into {} minute candles for token {}", 
              instrument_data.live_ticks.len(), 
              instrument_data.live_1m_candles.len(), 
              instrument_token);

        Ok(())
    }

    /// Get hourly candles by symbol from file
    pub fn get_hourly_candles_by_symbol(symbol: &str) -> Vec<CandleData> {
        let file_path = format!("data/historical/{}_1h_candles.json", symbol);
        
        if let Ok(content) = std::fs::read_to_string(&file_path) {
            if let Ok(candles) = serde_json::from_str::<Vec<CandleData>>(&content) {
                return candles;
            }
        }
        
        Vec::new()
    }

    // Note: duplicate candle aggregation functions removed - already existed above

}

#[derive(Debug, Clone)]
pub struct HourlyRange {
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
}
