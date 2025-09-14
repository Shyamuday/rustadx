use crate::data_models::{CandleData, TickData, DataStatus, DataSource};
use crate::enhanced_error::{TradingError, ErrorContext, TradingResult};
use crate::logger::LogCategory;
use chrono::{Utc, Duration, Timelike};
use std::collections::HashMap;

/// Handles aggregation of ticks into candles and candle-to-candle conversions
pub struct CandleAggregator;

impl CandleAggregator {
    /// Aggregate live ticks into 1-minute candles
    pub fn aggregate_ticks_to_minute_candles(
        ticks: &[TickData],
        instrument_token: u64,
    ) -> TradingResult<Vec<CandleData>> {
        if ticks.is_empty() {
            return Ok(vec![]);
        }

        // Group ticks by minute
        let mut minute_groups: HashMap<String, Vec<&TickData>> = HashMap::new();
        
        for tick in ticks {
            let minute_key = tick.timestamp.format("%Y-%m-%d %H:%M").to_string();
            minute_groups.entry(minute_key).or_insert_with(Vec::new).push(tick);
        }

        let mut minute_candles = Vec::new();

        // Create 1-minute candles from each group
        for (minute_key, ticks) in minute_groups {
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

            minute_candles.push(minute_candle);
        }

        // Sort candles by timestamp
        minute_candles.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));

        crate::trading_info!(LogCategory::Data, "📊 Aggregated {} ticks into {} minute candles for token {}", 
            ticks.len(), minute_candles.len(), instrument_token);

        Ok(minute_candles)
    }

    /// Aggregate minute candles into hourly candles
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
            if candles.len() >= 45 { // Need at least 45 minutes for a valid hourly candle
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

    /// Static version of minute to hourly aggregation (for parallel processing)
    pub fn aggregate_minute_candles_to_hourly_static(minute_candles: &[CandleData]) -> Option<CandleData> {
        Self::aggregate_minute_candles_to_hourly(minute_candles)
    }

    /// Aggregate minute candles for a specific hour range
    pub fn aggregate_minute_candles_for_hour_range(
        minute_candles: &[CandleData],
        hour_start: chrono::DateTime<Utc>,
        hour_end: chrono::DateTime<Utc>,
    ) -> Option<CandleData> {
        // Filter candles within the hour range
        let hour_candles: Vec<&CandleData> = minute_candles
            .iter()
            .filter(|c| c.timestamp >= hour_start && c.timestamp < hour_end)
            .collect();

        if hour_candles.is_empty() {
            return None;
        }

        // Sort by timestamp
        let mut sorted_candles = hour_candles.clone();
        sorted_candles.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));

        let open = sorted_candles.first()?.open;
        let close = sorted_candles.last()?.close;
        let high = sorted_candles.iter().map(|c| c.high).fold(f64::NEG_INFINITY, f64::max);
        let low = sorted_candles.iter().map(|c| c.low).fold(f64::INFINITY, f64::min);
        let volume: u64 = sorted_candles.iter().map(|c| c.volume).sum();

        Some(CandleData {
            timestamp: hour_start,
            open,
            high,
            low,
            close,
            volume,
        })
    }

    /// Create a blank candle for missing data
    pub fn create_blank_candle(timestamp: chrono::DateTime<Utc>) -> CandleData {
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
    pub fn create_blank_hourly_candle(timestamp: chrono::DateTime<Utc>) -> CandleData {
        Self::create_blank_candle(timestamp)
    }

    /// Check if a minute candle should trigger hourly candle creation
    pub fn should_create_hourly_candle(candle: &CandleData) -> bool {
        // Create hourly candle at 15 minutes past the hour
        candle.timestamp.minute() == 15 && candle.timestamp.second() == 0
    }

    /// Validate candle data for consistency
    pub fn validate_candle(candle: &CandleData) -> TradingResult<()> {
        if candle.high < candle.low {
            return Err(TradingError::DataError {
                message: "High price cannot be less than low price".to_string(),
                context: ErrorContext::new("validate_candle", "candle_aggregator"),
            });
        }

        if candle.high < candle.open || candle.high < candle.close {
            return Err(TradingError::DataError {
                message: "High price must be >= open and close prices".to_string(),
                context: ErrorContext::new("validate_candle", "candle_aggregator"),
            });
        }

        if candle.low > candle.open || candle.low > candle.close {
            return Err(TradingError::DataError {
                message: "Low price must be <= open and close prices".to_string(),
                context: ErrorContext::new("validate_candle", "candle_aggregator"),
            });
        }

        if candle.volume < 0 {
            return Err(TradingError::DataError {
                message: "Volume cannot be negative".to_string(),
                context: ErrorContext::new("validate_candle", "candle_aggregator"),
            });
        }

        Ok(())
    }

    /// Clean up old candles (keep only recent data)
    pub fn cleanup_old_candles(
        candles: &mut Vec<CandleData>,
        keep_duration: Duration,
    ) -> usize {
        let cutoff_time = Utc::now() - keep_duration;
        let original_count = candles.len();
        
        candles.retain(|c| c.timestamp >= cutoff_time);
        
        let removed_count = original_count - candles.len();
        if removed_count > 0 {
            crate::trading_info!(LogCategory::Data, "🗑️ Cleaned up {} old candles", removed_count);
        }
        
        removed_count
    }

    /// Merge overlapping candles (useful for data cleanup)
    pub fn merge_overlapping_candles(candles: &mut Vec<CandleData>) -> TradingResult<()> {
        if candles.is_empty() {
            return Ok(());
        }

        // Sort by timestamp
        candles.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));

        let mut merged = Vec::new();
        let mut current = candles[0].clone();

        for candle in candles.iter().skip(1) {
            // Check if candles are within the same minute (overlapping)
            let time_diff = candle.timestamp.signed_duration_since(current.timestamp);
            if time_diff.num_seconds() < 60 {
                // Merge candles
                current.high = current.high.max(candle.high);
                current.low = current.low.min(candle.low);
                current.close = candle.close; // Use the later close price
                current.volume += candle.volume;
            } else {
                // No overlap, add current candle and start new one
                merged.push(current);
                current = candle.clone();
            }
        }

        // Add the last candle
        merged.push(current);

        *candles = merged;
        Ok(())
    }

    /// Calculate technical indicators for a candle
    pub fn calculate_candle_indicators(candle: &CandleData) -> CandleIndicators {
        let change = candle.close - candle.open;
        let change_percent = if candle.open != 0.0 {
            (change / candle.open) * 100.0
        } else {
            0.0
        };

        let body_size = (candle.close - candle.open).abs();
        let total_range = candle.high - candle.low;
        let body_percentage = if total_range != 0.0 {
            body_size / total_range
        } else {
            0.0
        };

        let upper_shadow = candle.high - candle.open.max(candle.close);
        let lower_shadow = candle.open.min(candle.close) - candle.low;

        CandleIndicators {
            change,
            change_percent,
            body_size,
            body_percentage,
            upper_shadow,
            lower_shadow,
            is_doji: body_percentage < 0.1, // Body is less than 10% of total range
            is_hammer: lower_shadow > body_size * 2.0 && upper_shadow < body_size * 0.5,
            is_shooting_star: upper_shadow > body_size * 2.0 && lower_shadow < body_size * 0.5,
        }
    }

    /// Get candle statistics for a series of candles
    pub fn get_candle_statistics(candles: &[CandleData]) -> CandleStatistics {
        if candles.is_empty() {
            return CandleStatistics::default();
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
        let price_std_dev = price_variance.sqrt();

        CandleStatistics {
            count: candles.len(),
            avg_price,
            min_price,
            max_price,
            total_volume,
            price_variance,
            price_std_dev,
            price_range: max_price - min_price,
        }
    }
}

/// Technical indicators for a single candle
#[derive(Debug, Clone)]
pub struct CandleIndicators {
    pub change: f64,
    pub change_percent: f64,
    pub body_size: f64,
    pub body_percentage: f64,
    pub upper_shadow: f64,
    pub lower_shadow: f64,
    pub is_doji: bool,
    pub is_hammer: bool,
    pub is_shooting_star: bool,
}

/// Statistics for a series of candles
#[derive(Debug, Clone)]
pub struct CandleStatistics {
    pub count: usize,
    pub avg_price: f64,
    pub min_price: f64,
    pub max_price: f64,
    pub total_volume: u64,
    pub price_variance: f64,
    pub price_std_dev: f64,
    pub price_range: f64,
}

impl Default for CandleStatistics {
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
    fn test_aggregate_ticks_to_minute_candles() {
        let now = Utc::now();
        let ticks = vec![
            TickData::new(now, 100.0, 100),
            TickData::new(now, 101.0, 200),
            TickData::new(now, 99.0, 150),
        ];

        let candles = CandleAggregator::aggregate_ticks_to_minute_candles(&ticks, 12345).unwrap();
        
        assert_eq!(candles.len(), 1);
        assert_eq!(candles[0].open, 100.0);
        assert_eq!(candles[0].high, 101.0);
        assert_eq!(candles[0].low, 99.0);
        assert_eq!(candles[0].close, 99.0);
        assert_eq!(candles[0].volume, 450);
    }

    #[test]
    fn test_aggregate_minute_candles_to_hourly() {
        let now = Utc::now();
        let minute_candles = vec![
            CandleData::new(now, 100.0, 105.0, 95.0, 102.0, 1000),
            CandleData::new(now, 102.0, 108.0, 98.0, 106.0, 1200),
        ];

        let hourly_candle = CandleAggregator::aggregate_minute_candles_to_hourly(&minute_candles);
        
        assert!(hourly_candle.is_some());
        let candle = hourly_candle.unwrap();
        assert_eq!(candle.open, 100.0);
        assert_eq!(candle.high, 108.0);
        assert_eq!(candle.low, 95.0);
        assert_eq!(candle.close, 106.0);
        assert_eq!(candle.volume, 2200);
    }

    #[test]
    fn test_validate_candle() {
        let valid_candle = CandleData::new(Utc::now(), 100.0, 105.0, 95.0, 102.0, 1000);
        assert!(CandleAggregator::validate_candle(&valid_candle).is_ok());

        let invalid_candle = CandleData::new(Utc::now(), 100.0, 95.0, 105.0, 102.0, 1000);
        assert!(CandleAggregator::validate_candle(&invalid_candle).is_err());
    }
}
