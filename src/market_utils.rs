use chrono::{Utc, DateTime, Timelike, Datelike, Weekday, FixedOffset, NaiveDate, NaiveTime};
use crate::logger::LogCategory;

/// IST timezone offset (UTC + 5:30)  
const IST_OFFSET: i32 = 5 * 60 + 30; // 5 hours 30 minutes in minutes

/// Market utilities for trading hours, holidays, and market status
pub struct MarketUtils;

impl MarketUtils {
    /// Check if current time is within NSE trading hours (9:15 AM - 3:30 PM IST)
    pub fn is_trading_hours(now_ist: DateTime<FixedOffset>) -> bool {
        let hour = now_ist.hour();
        let minute = now_ist.minute();
        let time_minutes = hour * 60 + minute;
        
        // Market hours: 9:15 AM (555 minutes) to 3:30 PM (930 minutes)
        time_minutes >= 555 && time_minutes <= 930
    }
    
    /// Check if a date is an NSE holiday
    pub fn is_nse_holiday(date: NaiveDate, holidays: &[String]) -> bool {
        let date_str = date.format("%Y-%m-%d").to_string();
        holidays.contains(&date_str)
    }
    
    /// Check if a date is a trading day (not weekend or holiday)
    pub fn is_trading_day(date: &DateTime<Utc>, holidays: &[String]) -> bool {
        let date_str = date.format("%Y-%m-%d").to_string();
        let weekday = date.weekday();
        
        // Check if it's a weekend
        if weekday == Weekday::Sat || weekday == Weekday::Sun {
            return false;
        }
        
        // Check if it's a holiday
        if holidays.contains(&date_str) {
            return false;
        }
        
        true
    }
    
    /// Check if time is within market hours
    pub fn is_market_hours(time: &DateTime<Utc>, holidays: &[String]) -> bool {
        if !Self::is_trading_day(time, holidays) {
            return false;
        }
        
        let hour = time.hour();
        let minute = time.minute();
        
        // Market hours: 9:15 AM to 3:30 PM
        if hour < 9 || hour > 15 {
            return false;
        }
        if hour == 9 && minute < 15 {
            return false;
        }
        if hour == 15 && minute > 30 {
            return false;
        }
        
        true
    }
    
    /// Get the last trading time (most recent market close)
    pub fn get_last_trading_time(holidays: &[String]) -> Option<DateTime<Utc>> {
        let ist_offset = FixedOffset::east_opt(5 * 3600 + 30 * 60).unwrap();
        let now_ist = Self::now_ist();
        
        // Calculate last trading day
        let mut last_trading_day = now_ist.date_naive();
        
        // If today is weekend or holiday, go back to last trading day
        while last_trading_day.weekday() == Weekday::Sat || 
              last_trading_day.weekday() == Weekday::Sun ||
              Self::is_nse_holiday(last_trading_day, holidays) {
            last_trading_day = last_trading_day.pred_opt().unwrap();
        }
        
        // If today is a trading day and it's before 3:30 PM, use yesterday
        if last_trading_day == now_ist.date_naive() && now_ist.time() < NaiveTime::from_hms_opt(15, 30, 0).unwrap() {
            last_trading_day = last_trading_day.pred_opt().unwrap();
            // Make sure it's not a weekend/holiday
            while last_trading_day.weekday() == Weekday::Sat || 
                  last_trading_day.weekday() == Weekday::Sun ||
                  Self::is_nse_holiday(last_trading_day, holidays) {
                last_trading_day = last_trading_day.pred_opt().unwrap();
            }
        }
        
        // Return 3:30 PM IST of last trading day
        let last_trading_time = last_trading_day.and_hms_opt(15, 30, 0).unwrap()
            .and_local_timezone(ist_offset).unwrap()
            .with_timezone(&Utc);
        
        Some(last_trading_time)
    }
    
    /// Get expected candles count for a time period
    pub fn get_expected_candles_count(start: DateTime<Utc>, end: DateTime<Utc>, holidays: &[String]) -> (usize, usize) {
        let mut current = start;
        let mut hourly_count = 0;
        let mut minute_count = 0;
        
        while current < end {
            if Self::is_trading_day(&current, holidays) {
                if Self::is_market_hours(&current, holidays) {
                    minute_count += 1;
                    
                    // Check if it's a new hour
                    if current.minute() == 15 && current.second() == 0 {
                        hourly_count += 1;
                    }
                }
            }
            current = current + chrono::Duration::minutes(1);
        }
        
        (hourly_count, minute_count)
    }
    
    /// Determine if we should check for 1H gaps
    pub fn should_check_1h_gaps(now_ist: DateTime<FixedOffset>, last_update_ist: DateTime<FixedOffset>, holidays: &[String]) -> bool {
        let is_weekend = now_ist.weekday() == Weekday::Sat || now_ist.weekday() == Weekday::Sun;
        let is_holiday = Self::is_nse_holiday(now_ist.date_naive(), holidays);
        let is_trading_hours = Self::is_trading_hours(now_ist);
        
        // Check 1H gaps if:
        // 1. It's weekend/holiday (market closed)
        // 2. It's after market hours (after 3:30 PM)
        // 3. It's been more than 1 hour since last update during trading hours
        if is_weekend || is_holiday {
            return true;
        }
        
        if !is_trading_hours {
            return true; // After market hours
        }
        
        // During trading hours, only check if it's been more than 1 hour
        let time_diff = now_ist.signed_duration_since(last_update_ist);
        time_diff.num_minutes() > 60
    }
    
    /// Get NSE holidays for any year (currently supports 2024)
    pub fn get_nse_holidays(year: i32) -> Vec<String> {
        // For now, we only support 2024. This should be expanded or made dynamic
        if year == 2024 {
            Self::get_nse_holidays_2024()
        } else {
            // Return empty vec for unsupported years, or add more years as needed
            Vec::new()
        }
    }

    /// Get NSE holidays for 2024
    pub fn get_nse_holidays_2024() -> Vec<String> {
        vec![
            "2024-01-26".to_string(), // Republic Day
            "2024-03-08".to_string(), // Holi
            "2024-03-29".to_string(), // Good Friday
            "2024-04-11".to_string(), // Eid
            "2024-04-17".to_string(), // Ram Navami
            "2024-05-01".to_string(), // Labour Day
            "2024-06-17".to_string(), // Eid
            "2024-08-15".to_string(), // Independence Day
            "2024-08-26".to_string(), // Janmashtami
            "2024-10-02".to_string(), // Gandhi Jayanti
            "2024-10-12".to_string(), // Dussehra
            "2024-10-31".to_string(), // Diwali
            "2024-11-01".to_string(), // Diwali
            "2024-11-15".to_string(), // Guru Nanak Jayanti
        ]
    }
    
    /// Update market status
    pub fn update_market_status(market_status: &mut crate::data_models::MarketStatus) {
        let now = Utc::now();
        let today = now.format("%Y-%m-%d").to_string();
        
        // Update trading days
        if !market_status.trading_days.contains(&today) {
            if Self::is_trading_day(&now, &market_status.holidays) {
                market_status.trading_days.push(today);
            }
        }
        
        // Update market close time
        if Self::is_market_hours(&now, &market_status.holidays) {
            // Market is open, set next close time
            let market_close = now
                .with_hour(15)
                .and_then(|t| t.with_minute(30))
                .and_then(|t| t.with_second(0))
                .and_then(|t| t.with_nanosecond(0))
                .unwrap();
            market_status.last_market_close = Some(market_close);
        } else {
            // Market is closed, set next open time
            let next_open = if now.hour() < 9 || (now.hour() == 9 && now.minute() < 15) {
                // Same day market open
                now.with_hour(9)
                    .and_then(|t| t.with_minute(15))
                    .and_then(|t| t.with_second(0))
                    .and_then(|t| t.with_nanosecond(0))
                    .unwrap()
            } else {
                // Next trading day market open
                let mut next_day = now + chrono::Duration::days(1);
                while !Self::is_trading_day(&next_day, &market_status.holidays) {
                    next_day = next_day + chrono::Duration::days(1);
                }
                next_day.with_hour(9)
                    .and_then(|t| t.with_minute(15))
                    .and_then(|t| t.with_second(0))
                    .and_then(|t| t.with_nanosecond(0))
                    .unwrap()
            };
            market_status.next_market_open = Some(next_open);
        }
    }

    /// Update market status (instance version for DataManager)
    pub fn update_market_status_instance(market_status: &mut crate::data_models::MarketStatus) {
        Self::update_market_status(market_status);
    }

    // === TIMEZONE UTILITIES ===
    // These functions were moved from timezone_utils.rs

    /// Get IST timezone
    pub fn ist_timezone() -> FixedOffset {
        FixedOffset::east_opt(IST_OFFSET * 60).unwrap()
    }

    /// Convert UTC time to IST
    pub fn utc_to_ist(utc_time: DateTime<Utc>) -> DateTime<FixedOffset> {
        utc_time.with_timezone(&Self::ist_timezone())
    }

    /// Convert IST time to UTC
    pub fn ist_to_utc(ist_time: DateTime<FixedOffset>) -> DateTime<Utc> {
        ist_time.with_timezone(&Utc)
    }

    /// Get current IST time
    pub fn now_ist() -> DateTime<FixedOffset> {
        Self::utc_to_ist(Utc::now())
    }

    /// Get current UTC time
    pub fn now_utc() -> DateTime<Utc> {
        Utc::now()
    }

    /// Log current time in IST
    pub fn log_current_time() {
        let now_ist = Self::now_ist();
        crate::trading_info!(LogCategory::Data, "🕐 Current IST time: {}", now_ist.format("%Y-%m-%d %H:%M:%S"));
    }
}
