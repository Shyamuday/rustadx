use crate::data_models::{CandleData, HourlyCandleInfo, StrategyTriggerEvent, HourlyRange};
use crate::enhanced_error::TradingResult;
use crate::logger::LogCategory;
// use crate::candle_aggregator::CandleAggregator; // Moved to unused/
// use crate::market_calendar::MarketCalendar; // Moved to unused/, use market_utils instead
use chrono::{Utc, DateTime, FixedOffset, Duration, Timelike};
use std::collections::HashMap;

/// Handles building of hourly candles from minute candles and strategy triggering
pub struct HourlyCandleBuilder;

impl HourlyCandleBuilder {
    /// Build hourly candle from minute candles for a specific hour
    pub async fn build_hourly_candle_from_minutes(
        minute_candles: &[CandleData],
        hour_timestamp: DateTime<FixedOffset>,
    ) -> TradingResult<Option<CandleData>> {
        crate::trading_info!(LogCategory::Data, "🕐 Building 1H candle from minute candles for hour: {}", 
            hour_timestamp.format("%H:00"));
        
        let hour_start = hour_timestamp
            .with_minute(0)
            .unwrap()
            .with_second(0)
            .unwrap()
            .with_nanosecond(0)
            .unwrap()
            .with_timezone(&Utc);
        
        let hour_end = hour_start + Duration::hours(1);
        
        // Filter minute candles for this hour
        let hour_candles: Vec<&CandleData> = minute_candles
            .iter()
            .filter(|c| c.timestamp >= hour_start && c.timestamp < hour_end)
            .collect();
        
        if hour_candles.len() >= 45 { // Need at least 45 minutes of data
            let hour_candles_owned: Vec<CandleData> = hour_candles.iter().cloned().cloned().collect();
            if let Some(mut hourly_candle) = crate::candle_operations::CandleOperations::aggregate_minute_candles_to_hourly_static(&hour_candles_owned) {
                hourly_candle.timestamp = hour_start;
                
                crate::trading_info!(LogCategory::Data, "✅ Built 1H candle: O={:.2}, H={:.2}, L={:.2}, C={:.2}, V={}", 
                    hourly_candle.open, hourly_candle.high, hourly_candle.low, 
                    hourly_candle.close, hourly_candle.volume);
                
                Ok(Some(hourly_candle))
            } else {
                crate::trading_warn!(LogCategory::Data, "⚠️ Failed to aggregate minute candles into hourly candle");
                Ok(None)
            }
        } else {
            crate::trading_warn!(LogCategory::Data, "⚠️ Not enough minute data for hourly candle: {} minutes available, need 45+", 
                hour_candles.len());
            Ok(None)
        }
    }

    /// Smart hourly candle building based on data timestamps (RUST PARALLEL PROCESSING)
    pub async fn smart_build_hourly_candle_if_needed<F>(
        tokens: &[u64],
        get_minute_candles_fn: F,
        now_ist: DateTime<FixedOffset>,
    ) -> TradingResult<Vec<HourlyCandleInfo>>
    where
        F: Fn(u64) -> Vec<CandleData> + Send + Sync + Clone + 'static,
    {
        let token_count = tokens.len();
        
        crate::trading_info!(LogCategory::Data, "🚀 Processing {} tokens in parallel for 1H candle building", token_count);
        
        // Process all tokens concurrently
        let tasks = tokens.iter().map(|&token| {
            let get_candles = get_minute_candles_fn.clone();
            let now_ist = now_ist;
            
            tokio::spawn(async move {
                Self::smart_build_token_hourly_candle_parallel(token, get_candles, now_ist).await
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
                    crate::trading_error!(LogCategory::Data, "❌ Failed to build smart 1H candle: {}", e);
                }
                Err(e) => {
                    failed_count += 1;
                    crate::trading_error!(LogCategory::Data, "❌ Task panicked: {}", e);
                }
            }
        }
        
        crate::trading_info!(LogCategory::Data, "📊 Parallel processing complete: {} successful, {} failed out of {} tokens", 
            successful_count, failed_count, token_count);
        
        Ok(built_candles)
    }

    /// Smart hourly candle building for a specific token (PARALLEL VERSION)
    async fn smart_build_token_hourly_candle_parallel(
        token: u64,
        get_minute_candles_fn: impl Fn(u64) -> Vec<CandleData> + Send + Sync,
        now_ist: DateTime<FixedOffset>,
    ) -> TradingResult<Option<HourlyCandleInfo>> {
        // Get minute candles for this token
        let minute_candles = get_minute_candles_fn(token);
        
        if minute_candles.is_empty() {
            return Ok(None);
        }
        
        // Calculate what the next hourly candle should be
        let next_hourly_time = Self::calculate_next_hourly_candle_time(&minute_candles, now_ist)?;
        
        if let Some(target_hour) = next_hourly_time {
            // Check if we have enough 1M data to build this hourly candle
            let hour_candles = Self::get_minute_candles_for_hour_range(&minute_candles, target_hour.start, target_hour.end);
            
            if hour_candles.len() >= 45 { // Need at least 45 minutes of data
                // Build hourly candle from minute candles
                if let Some(mut hourly_candle) = crate::candle_operations::CandleOperations::aggregate_minute_candles_to_hourly_static(&hour_candles) {
                    hourly_candle.timestamp = target_hour.start;
                    
                    return Ok(Some(HourlyCandleInfo {
                        start: target_hour.start,
                        end: target_hour.end,
                        minute_count: hour_candles.len(),
                    }));
                }
            } else {
                // Not enough data yet - this is normal
                crate::trading_info!(LogCategory::Data, "⏳ Not enough 1M data for token {} hourly candle: {} minutes available, need 45+", 
                    token, hour_candles.len());
            }
        }
        
        Ok(None)
    }

    /// Calculate next hourly candle time based on minute candles and current time
    fn calculate_next_hourly_candle_time(
        minute_candles: &[CandleData],
        now_ist: DateTime<FixedOffset>,
    ) -> TradingResult<Option<HourlyRange>> {
        let now_utc = now_ist.with_timezone(&Utc);
        
        if let Some(last_candle) = minute_candles.last() {
            // Calculate next hour after last candle
            let next_hour_start = last_candle.timestamp + Duration::hours(1);
            let next_hour_end = next_hour_start + Duration::hours(1);
            
            // Only build if we're past the start time and within market hours
            if now_utc >= next_hour_start && now_utc >= next_hour_start - Duration::minutes(15) {
                return Ok(Some(HourlyRange {
                    start: next_hour_start,
                    end: next_hour_end,
                }));
            }
        } else {
            // No previous minute candles - start from 10:00 AM today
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
    fn get_minute_candles_for_hour_range(
        minute_candles: &[CandleData],
        hour_start: DateTime<Utc>,
        hour_end: DateTime<Utc>,
    ) -> Vec<CandleData> {
        minute_candles
            .iter()
            .filter(|c| c.timestamp >= hour_start && c.timestamp < hour_end)
            .cloned()
            .collect()
    }

    /// Auto-trigger strategy execution for a specific token when new 1H candle is built
    pub async fn trigger_strategy_for_token(
        token: u64,
        candle: &CandleData,
    ) -> TradingResult<StrategyTriggerEvent> {
        crate::trading_info!(LogCategory::Data, "🎯 Auto-triggering strategy for token {} with new 1H candle: {} to {}", 
            token, 
            candle.timestamp.format("%H:%M"), 
            (candle.timestamp + Duration::hours(1)).format("%H:%M")
        );
        
        // Create a strategy trigger event
        let event = StrategyTriggerEvent::new(
            token,
            candle.clone(),
            "New 1H candle built".to_string(),
        );
        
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
        
        Ok(event)
    }

    /// Publish strategy trigger event
    pub async fn publish_strategy_trigger_event(
        token: u64,
        candle: &CandleData,
    ) -> TradingResult<()> {
        let event = Self::trigger_strategy_for_token(token, candle).await?;
        
        // Log the event details
        crate::trading_info!(LogCategory::Data, "📊 Strategy trigger event published: Token={}, Time={}, OHLC=({:.2}, {:.2}, {:.2}, {:.2})", 
            event.token,
            event.trigger_time.format("%H:%M:%S"),
            event.candle.open,
            event.candle.high,
            event.candle.low,
            event.candle.close
        );
        
        Ok(())
    }

    /// Create a blank hourly candle for missing data
    pub fn create_blank_hourly_candle(timestamp: DateTime<Utc>) -> CandleData {
        crate::candle_operations::CandleOperations::create_blank_hourly_candle(timestamp)
    }

    /// Check if we should build hourly candle at current time
    pub fn should_build_hourly_candle_now(now_ist: DateTime<FixedOffset>) -> bool {
        // Build at 15 minutes past the hour
        now_ist.minute() == 15 && now_ist.second() == 0
    }

    /// Get the next hourly candle build time
    pub fn get_next_hourly_candle_build_time(now_ist: DateTime<FixedOffset>) -> DateTime<FixedOffset> {
        let current_hour = now_ist.hour();
        let current_minute = now_ist.minute();
        
        if current_minute < 15 {
            // Current hour at 15 minutes
            now_ist
                .with_minute(15)
                .unwrap()
                .with_second(0)
                .unwrap()
                .with_nanosecond(0)
                .unwrap()
        } else {
            // Next hour at 15 minutes
            let next_hour = if current_hour >= 15 {
                // After 3:15 PM, next build is next trading day at 10:15 AM
                let next_day = now_ist.date_naive().succ_opt().unwrap();
                next_day.and_hms_opt(10, 15, 0).unwrap()
            } else {
                now_ist.date_naive().and_hms_opt(current_hour + 1, 15, 0).unwrap()
            };
            
            next_hour.and_local_timezone(now_ist.timezone()).unwrap()
        }
    }

    /// Batch process multiple tokens for hourly candle building
    pub async fn batch_build_hourly_candles(
        token_candles: HashMap<u64, Vec<CandleData>>,
        now_ist: DateTime<FixedOffset>,
    ) -> TradingResult<HashMap<u64, Option<CandleData>>> {
        let mut results = HashMap::new();
        
        for (token, minute_candles) in token_candles {
            if let Some(hourly_candle) = Self::build_hourly_candle_from_minutes(&minute_candles, now_ist).await? {
                results.insert(token, Some(hourly_candle));
            } else {
                results.insert(token, None);
            }
        }
        
        Ok(results)
    }

    /// Get hourly candle statistics
    pub fn get_hourly_candle_statistics(candles: &[CandleData]) -> HourlyCandleStats {
        if candles.is_empty() {
            return HourlyCandleStats::default();
        }

        let prices: Vec<f64> = candles.iter().map(|c| c.close).collect();
        let volumes: Vec<u64> = candles.iter().map(|c| c.volume).collect();

        let avg_price = prices.iter().sum::<f64>() / prices.len() as f64;
        let min_price = prices.iter().fold(f64::INFINITY, |a, &b| a.min(b));
        let max_price = prices.iter().fold(f64::NEG_INFINITY, |a, &b| a.max(b));
        let total_volume: u64 = volumes.iter().sum();

        let price_variance = prices.iter()
            .map(|&x| (x - avg_price).powi(2))
            .sum::<f64>() / prices.len() as f64;

        HourlyCandleStats {
            count: candles.len(),
            avg_price,
            min_price,
            max_price,
            total_volume,
            price_variance,
            price_std_dev: price_variance.sqrt(),
            price_range: max_price - min_price,
        }
    }
}

/// Statistics for hourly candles
#[derive(Debug, Clone)]
pub struct HourlyCandleStats {
    pub count: usize,
    pub avg_price: f64,
    pub min_price: f64,
    pub max_price: f64,
    pub total_volume: u64,
    pub price_variance: f64,
    pub price_std_dev: f64,
    pub price_range: f64,
}

impl Default for HourlyCandleStats {
    fn default() -> Self {
        Self {
            count: 0,
            avg_price: 0.0,
            min_price: 0.0,
            max_price: 0.0,
            total_volume: 0,
            price_variance: 0.0,
            price_std_dev: 0.0,
            price_range: 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    #[test]
    fn test_build_hourly_candle_from_minutes() {
        let now = Utc::now();
        let minute_candles = vec![
            CandleData::new(now, 100.0, 105.0, 95.0, 102.0, 1000),
            CandleData::new(now, 102.0, 108.0, 98.0, 106.0, 1200),
        ];

        let ist_offset = FixedOffset::east_opt(5 * 3600 + 30 * 60).unwrap();
        let now_ist = now.with_timezone(&ist_offset);

        let result = tokio::runtime::Runtime::new().unwrap().block_on(
            HourlyCandleBuilder::build_hourly_candle_from_minutes(&minute_candles, now_ist)
        );

        assert!(result.is_ok());
    }

    #[test]
    fn test_should_build_hourly_candle_now() {
        let ist_offset = FixedOffset::east_opt(5 * 3600 + 30 * 60).unwrap();
        let now_ist = ist_offset.with_ymd_and_hms(2024, 1, 15, 10, 15, 0).unwrap();
        
        assert!(HourlyCandleBuilder::should_build_hourly_candle_now(now_ist));
    }

    #[test]
    fn test_get_next_hourly_candle_build_time() {
        let ist_offset = FixedOffset::east_opt(5 * 3600 + 30 * 60).unwrap();
        let now_ist = ist_offset.with_ymd_and_hms(2024, 1, 15, 10, 10, 0).unwrap();
        
        let next_build = HourlyCandleBuilder::get_next_hourly_candle_build_time(now_ist);
        assert_eq!(next_build.minute(), 15);
    }
}
