use chrono::{DateTime, Utc, FixedOffset, TimeZone, Timelike, Datelike};
use crate::logger::LogCategory;

/// Utility functions for timestamp synchronization between historical and live data
pub struct TimestampUtils;

impl TimestampUtils {
    /// Convert settlement timestamp to trading time
    /// Settlement time: 15:45 UTC = 9:15 PM IST (settlement)
    /// Trading time: 9:15 AM IST = 3:45 AM UTC (actual trading)
    pub fn settlement_to_trading_time(settlement_time: DateTime<Utc>) -> DateTime<Utc> {
        // Settlement time is 6 hours ahead of trading time
        // Settlement: 15:45 UTC = 9:15 PM IST
        // Trading: 3:45 UTC = 9:15 AM IST
        settlement_time - chrono::Duration::hours(6)
    }

    /// Convert trading time to settlement timestamp (for consistency with historical data)
    /// Trading time: 3:45 UTC = 9:15 AM IST (actual trading)
    /// Settlement time: 15:45 UTC = 9:15 PM IST (settlement)
    pub fn trading_to_settlement_time(trading_time: DateTime<Utc>) -> DateTime<Utc> {
        // Trading time is 6 hours behind settlement time
        trading_time + chrono::Duration::hours(6)
    }

    /// Normalize timestamp to trading time format
    /// This ensures both historical and live data use the same timestamp format
    pub fn normalize_to_trading_time(timestamp: DateTime<Utc>) -> DateTime<Utc> {
        // Check if this looks like a settlement timestamp (15:45 UTC pattern)
        if timestamp.hour() == 15 && timestamp.minute() == 45 {
            // This is a settlement timestamp, convert to trading time
            Self::settlement_to_trading_time(timestamp)
        } else {
            // This is already trading time or real-time, keep as is
            timestamp
        }
    }

    /// Create a trading time timestamp for the current market time
    /// This ensures websocket data uses trading time instead of real-time
    pub fn create_trading_timestamp() -> DateTime<Utc> {
        let now = Utc::now();
        
        // Convert current UTC time to IST
        let ist_offset = FixedOffset::east_opt(5 * 3600 + 30 * 60).unwrap();
        let ist_time = now.with_timezone(&ist_offset);
        
        // Check if it's market hours (9:15 AM to 3:30 PM IST)
        let hour = ist_time.hour();
        let minute = ist_time.minute();
        
        if hour >= 9 && hour <= 15 {
            if hour == 9 && minute < 15 {
                // Before market open, use market open time
                Utc.with_ymd_and_hms(now.year(), now.month(), now.day(), 3, 45, 0)
                    .unwrap()
            } else if hour == 15 && minute > 30 {
                // After market close, use market close time
                Utc.with_ymd_and_hms(now.year(), now.month(), now.day(), 9, 0, 0)
                    .unwrap()
            } else {
                // During market hours, use current time converted to trading format
                // Round down to the nearest minute for 1M candle boundaries
                let trading_time = Utc.with_ymd_and_hms(
                    now.year(), now.month(), now.day(),
                    now.hour(), now.minute(), 0
                ).unwrap();
                trading_time
            }
        } else {
            // Outside market hours, use last trading time
            Utc.with_ymd_and_hms(now.year(), now.month(), now.day(), 9, 0, 0)
                .unwrap()
        }
    }

    /// Create a 1-minute candle timestamp aligned to minute boundaries
    /// This ensures proper 1M candle aggregation
    pub fn create_minute_candle_timestamp(timestamp: DateTime<Utc>) -> DateTime<Utc> {
        // Round down to the nearest minute
        timestamp
            .with_second(0)
            .and_then(|t| t.with_nanosecond(0))
            .unwrap_or(timestamp)
    }

    /// Check if two timestamps are from the same minute (for 1M candle grouping)
    pub fn is_same_minute(timestamp1: DateTime<Utc>, timestamp2: DateTime<Utc>) -> bool {
        timestamp1.year() == timestamp2.year() &&
        timestamp1.month() == timestamp2.month() &&
        timestamp1.day() == timestamp2.day() &&
        timestamp1.hour() == timestamp2.hour() &&
        timestamp1.minute() == timestamp2.minute()
    }

    /// Get the start of the current hour for 1H candle aggregation
    pub fn get_hour_start(timestamp: DateTime<Utc>) -> DateTime<Utc> {
        timestamp
            .with_minute(0)
            .and_then(|t| t.with_second(0))
            .and_then(|t| t.with_nanosecond(0))
            .unwrap_or(timestamp)
    }

    /// Check if timestamp is at 15 minutes past the hour (1H candle trigger)
    pub fn is_hourly_candle_trigger(timestamp: DateTime<Utc>) -> bool {
        timestamp.minute() == 15 && timestamp.second() == 0
    }

    /// Debug function to log timestamp conversion
    pub fn debug_timestamp_conversion(original: DateTime<Utc>, converted: DateTime<Utc>, source: &str) {
        crate::trading_info!(LogCategory::System, "🕐 Timestamp conversion for {}: {} -> {}", 
              source, 
              original.format("%Y-%m-%d %H:%M:%S UTC"),
              converted.format("%Y-%m-%d %H:%M:%S UTC"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn test_settlement_to_trading_time() {
        // Settlement time: 15:45 UTC = 9:15 PM IST
        let settlement = Utc.with_ymd_and_hms(2025, 1, 15, 15, 45, 0).unwrap();
        // Trading time: 3:45 UTC = 9:15 AM IST
        let expected = Utc.with_ymd_and_hms(2025, 1, 15, 3, 45, 0).unwrap();
        
        let result = TimestampUtils::settlement_to_trading_time(settlement);
        assert_eq!(result, expected);
    }

    #[test]
    fn test_trading_to_settlement_time() {
        // Trading time: 3:45 UTC = 9:15 AM IST
        let trading = Utc.with_ymd_and_hms(2025, 1, 15, 3, 45, 0).unwrap();
        // Settlement time: 15:45 UTC = 9:15 PM IST
        let expected = Utc.with_ymd_and_hms(2025, 1, 15, 15, 45, 0).unwrap();
        
        let result = TimestampUtils::trading_to_settlement_time(trading);
        assert_eq!(result, expected);
    }

    #[test]
    fn test_normalize_to_trading_time() {
        // Settlement timestamp should be converted
        let settlement = Utc.with_ymd_and_hms(2025, 1, 15, 15, 45, 0).unwrap();
        let result = TimestampUtils::normalize_to_trading_time(settlement);
        assert_eq!(result.hour(), 3);
        assert_eq!(result.minute(), 45);

        // Trading timestamp should remain unchanged
        let trading = Utc.with_ymd_and_hms(2025, 1, 15, 3, 45, 0).unwrap();
        let result = TimestampUtils::normalize_to_trading_time(trading);
        assert_eq!(result, trading);
    }

    #[test]
    fn test_is_same_minute() {
        let time1 = Utc.with_ymd_and_hms(2025, 1, 15, 10, 30, 15).unwrap();
        let time2 = Utc.with_ymd_and_hms(2025, 1, 15, 10, 30, 45).unwrap();
        let time3 = Utc.with_ymd_and_hms(2025, 1, 15, 10, 31, 0).unwrap();

        assert!(TimestampUtils::is_same_minute(time1, time2));
        assert!(!TimestampUtils::is_same_minute(time1, time3));
    }
}

