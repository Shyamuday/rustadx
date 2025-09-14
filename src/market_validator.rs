use crate::data_manager::DataManager;
use log::info;
use chrono::{Utc, Weekday, Datelike, TimeZone};

/// Validates market conditions and trading days
#[derive(Clone)]
pub struct MarketValidator {
    data_manager: DataManager,
}

impl MarketValidator {
    pub fn new(data_manager: DataManager) -> Self {
        Self { data_manager }
    }

    /// Check if it's a valid trading day (not weekend or holiday)
    pub fn is_trading_day(&self, date: &chrono::DateTime<Utc>) -> bool {
        self.data_manager.is_trading_day(date)
    }

    /// Check if current time is within market hours
    pub fn is_market_hours(&self, time: &chrono::DateTime<Utc>) -> bool {
        self.data_manager.is_market_hours(time)
    }

    /// Get market status information
    pub fn get_market_status(&self) -> String {
        let now = Utc::now();
        let ist_time = crate::market_utils::MarketUtils::utc_to_ist(now);
        let weekday = ist_time.weekday();
        
        if !self.is_trading_day(&now) {
            if weekday == Weekday::Sat || weekday == Weekday::Sun {
                format!("📅 Weekend ({} - {})", weekday, ist_time.format("%Y-%m-%d %H:%M:%S IST"))
            } else {
                format!("🎉 NSE Holiday ({})", ist_time.format("%Y-%m-%d"))
            }
        } else if self.is_market_hours(&now) {
            format!("✅ Market OPEN - {} IST", ist_time.format("%H:%M:%S"))
        } else {
            format!("⏰ Market CLOSED - {} IST", ist_time.format("%H:%M:%S"))
        }
    }

    /// Get time until market opens
    pub fn get_time_until_market_open(&self) -> Option<(i64, i64, i64)> {
        let now = Utc::now();
        let _ist_time = crate::market_utils::MarketUtils::utc_to_ist(now);
        
        if self.is_market_hours(&now) {
            return Some((0, 0, 0)); // Market is already open
        }
        
        // Get next trading day
        let next_trading_day = self.get_next_trading_day();
        let next_trading_day_ist = crate::market_utils::MarketUtils::utc_to_ist(next_trading_day);
        
        // Calculate time until market opens (9:15 AM IST of next trading day)
        let market_open_time = next_trading_day_ist.date_naive().and_hms_opt(9, 15, 0).unwrap();
        let market_open_utc = chrono::FixedOffset::east_opt(5 * 3600 + 30 * 60).unwrap()
            .from_local_datetime(&market_open_time).unwrap().with_timezone(&Utc);
        
        let time_until_open = market_open_utc.signed_duration_since(now);
        let days = time_until_open.num_days();
        let hours = time_until_open.num_hours() % 24;
        let minutes = time_until_open.num_minutes() % 60;
        
        Some((days, hours, minutes))
    }

    /// Check if market will open today
    pub fn will_market_open_today(&self) -> bool {
        let now = Utc::now();
        self.is_trading_day(&now)
    }

    /// Get next trading day
    pub fn get_next_trading_day(&self) -> chrono::DateTime<Utc> {
        let now = Utc::now();
        let mut next_day = now + chrono::Duration::days(1);
        
        // Keep moving forward until we find a trading day
        while !self.is_trading_day(&next_day) {
            next_day = next_day + chrono::Duration::days(1);
        }
        
        next_day
    }

    /// Log current market status
    pub fn log_market_status(&self) {
        let status = self.get_market_status();
        info!("{}", status);
        
        if let Some((days, hours, minutes)) = self.get_time_until_market_open() {
            if days > 0 || hours > 0 || minutes > 0 {
                if days > 0 {
                    info!("⏰ Market opens in {}d {}h {}m", days, hours, minutes);
                } else {
                    info!("⏰ Market opens in {}h {}m", hours, minutes);
                }
            }
        }
    }
}
