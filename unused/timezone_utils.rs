use chrono::{DateTime, Utc, FixedOffset, Datelike, Timelike};
use crate::logger::LogCategory;

/// IST timezone offset (UTC + 5:30)
const IST_OFFSET: i32 = 5 * 60 + 30; // 5 hours 30 minutes in minutes

/// Get IST timezone
pub fn ist_timezone() -> FixedOffset {
    FixedOffset::east_opt(IST_OFFSET * 60).unwrap()
}

/// Convert UTC time to IST
pub fn utc_to_ist(utc_time: DateTime<Utc>) -> DateTime<FixedOffset> {
    utc_time.with_timezone(&ist_timezone())
}

/// Convert IST time to UTC
pub fn ist_to_utc(ist_time: DateTime<FixedOffset>) -> DateTime<Utc> {
    ist_time.with_timezone(&Utc)
}

/// Get current IST time
pub fn now_ist() -> DateTime<FixedOffset> {
    utc_to_ist(Utc::now())
}

/// Get current UTC time
pub fn now_utc() -> DateTime<Utc> {
    Utc::now()
}

/// Check if current time is market hours (9:15 AM - 3:30 PM IST)
pub fn is_market_hours_ist(time: DateTime<Utc>) -> bool {
    let ist_time = utc_to_ist(time);
    let weekday = ist_time.weekday();
    
    // Check if weekend
    if weekday == chrono::Weekday::Sat || weekday == chrono::Weekday::Sun {
        return false;
    }
    
    let hour = ist_time.hour();
    let minute = ist_time.minute();
    
    // Market hours: 9:15 AM to 3:30 PM IST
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

/// Get next market open time in UTC
pub fn get_next_market_open_utc() -> DateTime<Utc> {
    let now_utc = Utc::now();
    let now_ist = utc_to_ist(now_utc);
    let weekday = now_ist.weekday();
    
    // If it's weekend, wait until next Monday
    if weekday == chrono::Weekday::Sat {
        let days_until_monday = 2;
        let next_monday = now_ist.date_naive() + chrono::Duration::days(days_until_monday);
        let market_open_ist = next_monday.and_hms_opt(9, 15, 0).unwrap().and_local_timezone(ist_timezone()).unwrap();
        return ist_to_utc(market_open_ist);
    } else if weekday == chrono::Weekday::Sun {
        let days_until_monday = 1;
        let next_monday = now_ist.date_naive() + chrono::Duration::days(days_until_monday);
        let market_open_ist = next_monday.and_hms_opt(9, 15, 0).unwrap().and_local_timezone(ist_timezone()).unwrap();
        return ist_to_utc(market_open_ist);
    }
    
    // If it's a weekday, check if market is already open today
    let today_market_open_ist = now_ist.date_naive().and_hms_opt(9, 15, 0).unwrap();
    let today_market_close_ist = now_ist.date_naive().and_hms_opt(15, 30, 0).unwrap();
    
    if now_ist.time() < today_market_open_ist.time() {
        // Market hasn't opened today yet
        return ist_to_utc(today_market_open_ist.and_local_timezone(ist_timezone()).unwrap());
    } else if now_ist.time() > today_market_close_ist.time() {
        // Market closed today, wait until tomorrow
        let tomorrow = now_ist.date_naive() + chrono::Duration::days(1);
        let tomorrow_market_open_ist = tomorrow.and_hms_opt(9, 15, 0).unwrap();
        return ist_to_utc(tomorrow_market_open_ist.and_local_timezone(ist_timezone()).unwrap());
    }
    
    // This shouldn't happen if market hours check is working correctly
    now_utc
}

/// Format time for logging (IST)
pub fn format_time_ist(time: DateTime<Utc>) -> String {
    utc_to_ist(time).format("%Y-%m-%d %H:%M:%S IST").to_string()
}

/// Format time for logging (UTC)
pub fn format_time_utc(time: DateTime<Utc>) -> String {
    time.format("%Y-%m-%d %H:%M:%S UTC").to_string()
}

/// Log current time in both UTC and IST
pub fn log_current_time() {
    let now_utc = now_utc();
    crate::trading_info!(LogCategory::System, "🕐 Current time: {} / {}", format_time_utc(now_utc), format_time_ist(now_utc));
}
