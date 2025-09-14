use crate::data_models::MarketStatus;
use chrono::{Utc, DateTime, Datelike, Weekday, FixedOffset, NaiveDate, NaiveTime, Timelike};
use crate::logger::LogCategory;

/// Market calendar utilities for NSE trading hours and holidays
pub struct MarketCalendar;

impl MarketCalendar {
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

    /// Check if a time is within market hours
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

    /// Get NSE holidays for 2025 (Equity Segment, Equity Derivative Segment and SLB Segment)
    pub fn get_nse_holidays_2025() -> Vec<String> {
        vec![
            "2025-02-26".to_string(), // Mahashivratri
            "2025-03-14".to_string(), // Holi
            "2025-03-31".to_string(), // Eid-Ul-Fitr (Ramadan Eid)
            "2025-04-10".to_string(), // Shri Mahavir Jayanti
            "2025-04-14".to_string(), // Dr. Baba Saheb Ambedkar Jayanti
            "2025-04-18".to_string(), // Good Friday
            "2025-05-01".to_string(), // Maharashtra Day
            "2025-08-15".to_string(), // Independence Day
            "2025-08-27".to_string(), // Ganesh Chaturthi
            "2025-10-02".to_string(), // Mahatma Gandhi Jayanti/Dussehra
            "2025-10-21".to_string(), // Diwali Laxmi Pujan
            "2025-10-22".to_string(), // Diwali-Balipratipada
            "2025-11-05".to_string(), // Prakash Gurpurb Sri Guru Nanak Dev
            "2025-12-25".to_string(), // Christmas
        ]
    }

    /// Get NSE holidays for 2026
    pub fn get_nse_holidays_2026() -> Vec<String> {
        vec![
            "2026-01-26".to_string(), // Republic Day
            "2026-02-15".to_string(), // Maha Shivaratri
            "2026-03-03".to_string(), // Holi
            "2026-03-21".to_string(), // Id-ul-Fitr (Ramzan ID)
            "2026-03-27".to_string(), // Ram Navami
            "2026-03-31".to_string(), // Mahavir Jayanti
            "2026-04-03".to_string(), // Good Friday
            "2026-04-14".to_string(), // Dr.Baba Saheb Ambedkar Jayanti
            "2026-05-01".to_string(), // Maharashtra Day
            "2026-05-27".to_string(), // Bakri Id / Eid ul-Adha
            "2026-06-26".to_string(), // Muharram
            "2026-08-15".to_string(), // Independence Day
            "2026-09-14".to_string(), // Ganesh Chaturthi
            "2026-10-02".to_string(), // Mathatma Gandhi Jayanti
            "2026-10-20".to_string(), // Dasara
            "2026-11-08".to_string(), // Diwali-Laxmi Pujan (Morning Off)
            "2026-11-09".to_string(), // Diwali-Balipratipada
            "2026-11-24".to_string(), // Guru Nanak Jayanti
            "2026-12-25".to_string(), // Christmas
        ]
    }

    /// Get NSE holidays for a specific year
    pub fn get_nse_holidays(year: i32) -> Vec<String> {
        match year {
            2024 => Self::get_nse_holidays_2024(),
            2025 => Self::get_nse_holidays_2025(),
            2026 => Self::get_nse_holidays_2026(),
            _ => vec![], // Return empty for unsupported years
        }
    }

    /// Get the last trading time (most recent market close)
    pub fn get_last_trading_time(holidays: &[String]) -> Option<DateTime<Utc>> {
        let ist_offset = FixedOffset::east_opt(5 * 3600 + 30 * 60).unwrap();
        let now_ist = crate::timezone_utils::now_ist();
        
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

    /// Get expected number of candles for a time period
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

    /// Update market status with current information
    pub fn update_market_status(market_status: &mut MarketStatus) {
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

    /// Determine if we should check for 1H gaps based on current time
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

    /// Get current IST time
    pub fn now_ist() -> DateTime<FixedOffset> {
        crate::timezone_utils::now_ist()
    }

    /// Convert UTC time to IST
    pub fn utc_to_ist(utc_time: DateTime<Utc>) -> DateTime<FixedOffset> {
        let ist_offset = FixedOffset::east_opt(5 * 3600 + 30 * 60).unwrap();
        utc_time.with_timezone(&ist_offset)
    }

    /// Convert IST time to UTC
    pub fn ist_to_utc(ist_time: DateTime<FixedOffset>) -> DateTime<Utc> {
        ist_time.with_timezone(&Utc)
    }

    /// Get market open time for a given date
    pub fn get_market_open_time(date: NaiveDate) -> DateTime<Utc> {
        let ist_offset = FixedOffset::east_opt(5 * 3600 + 30 * 60).unwrap();
        date.and_hms_opt(9, 15, 0).unwrap()
            .and_local_timezone(ist_offset).unwrap()
            .with_timezone(&Utc)
    }

    /// Get market close time for a given date
    pub fn get_market_close_time(date: NaiveDate) -> DateTime<Utc> {
        let ist_offset = FixedOffset::east_opt(5 * 3600 + 30 * 60).unwrap();
        date.and_hms_opt(15, 30, 0).unwrap()
            .and_local_timezone(ist_offset).unwrap()
            .with_timezone(&Utc)
    }

    /// Check if current time is within pre-market hours (9:00 AM - 9:15 AM IST)
    pub fn is_pre_market_hours(now_ist: DateTime<FixedOffset>) -> bool {
        let hour = now_ist.hour();
        let minute = now_ist.minute();
        hour == 9 && minute < 15
    }

    /// Check if current time is within post-market hours (3:30 PM - 4:00 PM IST)
    pub fn is_post_market_hours(now_ist: DateTime<FixedOffset>) -> bool {
        let hour = now_ist.hour();
        let minute = now_ist.minute();
        hour == 15 && minute >= 30
    }

    /// Get next trading day from a given date
    pub fn get_next_trading_day(from_date: NaiveDate, holidays: &[String]) -> NaiveDate {
        let mut next_day = from_date + chrono::Duration::days(1);
        while next_day.weekday() == Weekday::Sat || 
              next_day.weekday() == Weekday::Sun ||
              Self::is_nse_holiday(next_day, holidays) {
            next_day = next_day + chrono::Duration::days(1);
        }
        next_day
    }

    /// Get previous trading day from a given date
    pub fn get_previous_trading_day(from_date: NaiveDate, holidays: &[String]) -> NaiveDate {
        let mut prev_day = from_date - chrono::Duration::days(1);
        while prev_day.weekday() == Weekday::Sat || 
              prev_day.weekday() == Weekday::Sun ||
              Self::is_nse_holiday(prev_day, holidays) {
            prev_day = prev_day - chrono::Duration::days(1);
        }
        prev_day
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn test_trading_hours() {
        let ist_offset = FixedOffset::east_opt(5 * 3600 + 30 * 60).unwrap();
        
        // Test market open time (9:15 AM IST)
        let market_open = ist_offset.with_ymd_and_hms(2024, 1, 15, 9, 15, 0).unwrap();
        assert!(MarketCalendar::is_trading_hours(market_open));
        
        // Test market close time (3:30 PM IST)
        let market_close = ist_offset.with_ymd_and_hms(2024, 1, 15, 15, 30, 0).unwrap();
        assert!(MarketCalendar::is_trading_hours(market_close));
        
        // Test before market hours (9:00 AM IST)
        let before_market = ist_offset.with_ymd_and_hms(2024, 1, 15, 9, 0, 0).unwrap();
        assert!(!MarketCalendar::is_trading_hours(before_market));
        
        // Test after market hours (4:00 PM IST)
        let after_market = ist_offset.with_ymd_and_hms(2024, 1, 15, 16, 0, 0).unwrap();
        assert!(!MarketCalendar::is_trading_hours(after_market));
    }

    #[test]
    fn test_trading_day() {
        let holidays = MarketCalendar::get_nse_holidays_2024();
        
        // Test regular weekday
        let weekday = Utc.with_ymd_and_hms(2024, 1, 15, 10, 0, 0).unwrap(); // Monday
        assert!(MarketCalendar::is_trading_day(&weekday, &holidays));
        
        // Test weekend
        let saturday = Utc.with_ymd_and_hms(2024, 1, 13, 10, 0, 0).unwrap(); // Saturday
        assert!(!MarketCalendar::is_trading_day(&saturday, &holidays));
        
        // Test holiday
        let republic_day = Utc.with_ymd_and_hms(2024, 1, 26, 10, 0, 0).unwrap(); // Republic Day
        assert!(!MarketCalendar::is_trading_day(&republic_day, &holidays));
    }

    #[test]
    fn test_2025_holidays() {
        let holidays_2025 = MarketCalendar::get_nse_holidays_2025();
        
        // Test Mahashivratri (Feb 26, 2025)
        let mahashivratri = Utc.with_ymd_and_hms(2025, 2, 26, 10, 0, 0).unwrap();
        assert!(!MarketCalendar::is_trading_day(&mahashivratri, &holidays_2025));
        
        // Test Holi (Mar 14, 2025)
        let holi = Utc.with_ymd_and_hms(2025, 3, 14, 10, 0, 0).unwrap();
        assert!(!MarketCalendar::is_trading_day(&holi, &holidays_2025));
        
        // Test Diwali (Oct 21-22, 2025)
        let diwali1 = Utc.with_ymd_and_hms(2025, 10, 21, 10, 0, 0).unwrap();
        let diwali2 = Utc.with_ymd_and_hms(2025, 10, 22, 10, 0, 0).unwrap();
        assert!(!MarketCalendar::is_trading_day(&diwali1, &holidays_2025));
        assert!(!MarketCalendar::is_trading_day(&diwali2, &holidays_2025));
        
        // Test regular trading day
        let regular_day = Utc.with_ymd_and_hms(2025, 1, 15, 10, 0, 0).unwrap();
        assert!(MarketCalendar::is_trading_day(&regular_day, &holidays_2025));
    }

    #[test]
    fn test_2026_holidays() {
        let holidays_2026 = MarketCalendar::get_nse_holidays_2026();
        
        // Test Republic Day (Jan 26, 2026)
        let republic_day = Utc.with_ymd_and_hms(2026, 1, 26, 10, 0, 0).unwrap();
        assert!(!MarketCalendar::is_trading_day(&republic_day, &holidays_2026));
        
        // Test Maha Shivaratri (Feb 15, 2026)
        let maha_shivaratri = Utc.with_ymd_and_hms(2026, 2, 15, 10, 0, 0).unwrap();
        assert!(!MarketCalendar::is_trading_day(&maha_shivaratri, &holidays_2026));
        
        // Test Diwali (Nov 8-9, 2026)
        let diwali1 = Utc.with_ymd_and_hms(2026, 11, 8, 10, 0, 0).unwrap();
        let diwali2 = Utc.with_ymd_and_hms(2026, 11, 9, 10, 0, 0).unwrap();
        assert!(!MarketCalendar::is_trading_day(&diwali1, &holidays_2026));
        assert!(!MarketCalendar::is_trading_day(&diwali2, &holidays_2026));
        
        // Test regular trading day
        let regular_day = Utc.with_ymd_and_hms(2026, 1, 15, 10, 0, 0).unwrap();
        assert!(MarketCalendar::is_trading_day(&regular_day, &holidays_2026));
    }

    #[test]
    fn test_get_nse_holidays_by_year() {
        // Test 2024
        let holidays_2024 = MarketCalendar::get_nse_holidays(2024);
        assert!(!holidays_2024.is_empty());
        assert!(holidays_2024.contains(&"2024-01-26".to_string()));
        
        // Test 2025
        let holidays_2025 = MarketCalendar::get_nse_holidays(2025);
        assert!(!holidays_2025.is_empty());
        assert!(holidays_2025.contains(&"2025-02-26".to_string()));
        
        // Test 2026
        let holidays_2026 = MarketCalendar::get_nse_holidays(2026);
        assert!(!holidays_2026.is_empty());
        assert!(holidays_2026.contains(&"2026-01-26".to_string()));
        
        // Test unsupported year
        let holidays_2023 = MarketCalendar::get_nse_holidays(2023);
        assert!(holidays_2023.is_empty());
    }
}
