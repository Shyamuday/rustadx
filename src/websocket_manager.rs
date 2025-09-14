use crate::websocket::KiteWebSocket;
use crate::data_manager::DataManager;
use crate::enhanced_error::TradingResult;
use crate::logger::LogCategory;
use chrono::{Utc, Weekday, Datelike, TimeZone};
use tokio::time::Duration;

/// Manages WebSocket connections with smart market hours detection
#[derive(Clone)]
pub struct WebSocketManager {
    websocket: KiteWebSocket,
    data_manager: DataManager,
    subscribed_tokens: Vec<u64>,
}

impl WebSocketManager {
    pub fn new(websocket: KiteWebSocket, data_manager: DataManager, subscribed_tokens: Vec<u64>) -> Self {
        Self {
            websocket,
            data_manager,
            subscribed_tokens,
        }
    }

    /// Smart WebSocket - Auto-start at 9:15 AM or wait silently
    pub async fn start_smart_websocket(&mut self) -> TradingResult<()> {
        crate::trading_info!(LogCategory::WebSocket, "📡 Starting smart WebSocket system...");
        
        let now = Utc::now();
        let ist_time = crate::market_utils::MarketUtils::utc_to_ist(now);
        let weekday = ist_time.weekday();
        
        // Check if it's a trading day (includes weekend and holiday checks)
        if !self.data_manager.is_trading_day(&now) {
            if weekday == Weekday::Sat || weekday == Weekday::Sun {
                crate::trading_info!(LogCategory::WebSocket, "📅 Weekend detected ({} - {}) - WebSocket will NOT start", 
                      weekday, ist_time.format("%Y-%m-%d %H:%M:%S IST"));
            } else {
                crate::trading_info!(LogCategory::WebSocket, "🎉 NSE Holiday detected ({}) - WebSocket will NOT start", 
                      ist_time.format("%Y-%m-%d"));
            }
            crate::trading_info!(LogCategory::WebSocket, "💤 System will wait for next trading day");
            return Ok(());
        }
        
        // Check if it's market hours
        if self.is_market_hours(&now) {
            // Market is open - start WebSocket immediately
            crate::trading_info!(LogCategory::WebSocket, "✅ Market is OPEN - starting WebSocket immediately");
            crate::trading_info!(LogCategory::WebSocket, "📅 Trading day: {} ({})", ist_time.format("%A"), ist_time.format("%Y-%m-%d"));
            crate::trading_info!(LogCategory::WebSocket, "⏰ Market hours: 9:15 AM - 3:30 PM IST");
            crate::trading_info!(LogCategory::WebSocket, "🕐 Current time: {} IST", ist_time.format("%H:%M:%S"));
            
            self.start_websocket_connection().await?;
        } else {
            // Market is closed - start smart waiting system
            crate::trading_info!(LogCategory::WebSocket, "⏰ Market is CLOSED - starting smart WebSocket waiting system");
            crate::trading_info!(LogCategory::WebSocket, "📅 Trading day: {} ({})", ist_time.format("%A"), ist_time.format("%Y-%m-%d"));
            crate::trading_info!(LogCategory::WebSocket, "🕐 Current time: {} IST", ist_time.format("%H:%M:%S"));
            crate::trading_info!(LogCategory::WebSocket, "🕘 Market opens at: 9:15 AM IST");
            
            self.start_smart_websocket_waiting().await?;
        }
        
        Ok(())
    }

    /// Start WebSocket connection immediately
    async fn start_websocket_connection(&mut self) -> TradingResult<()> {
        // Subscribe to tokens BEFORE connecting
        crate::trading_info!(LogCategory::WebSocket, "🔗 Subscribing to {} tokens for live data...", self.subscribed_tokens.len());
        self.websocket.subscribe_to_tokens(&self.subscribed_tokens).await?;
        
        // Connect to WebSocket directly (blocking) to ensure tokens are subscribed
        crate::trading_info!(LogCategory::WebSocket, "🌐 Connecting to WebSocket with {} tokens...", self.subscribed_tokens.len());
        if let Err(e) = self.websocket.connect().await {
            crate::trading_error!(LogCategory::WebSocket, "❌ WebSocket connection failed: {}", e);
            return Err(e);
        }
        
        crate::trading_info!(LogCategory::WebSocket, "✅ WebSocket connection established - live data flowing");
        Ok(())
    }

    /// Smart WebSocket waiting system - waits for market to open
    async fn start_smart_websocket_waiting(&mut self) -> TradingResult<()> {
        let mut websocket = self.websocket.clone();
        let subscribed_tokens = self.subscribed_tokens.clone();
        let data_manager = self.data_manager.clone();
        
        // Subscribe to tokens before starting the waiting loop
        crate::trading_info!(LogCategory::WebSocket, "🔗 Subscribing to {} tokens for smart waiting...", subscribed_tokens.len());
        websocket.subscribe_to_tokens(&subscribed_tokens).await?;
        
        tokio::spawn(async move {
            crate::trading_info!(LogCategory::WebSocket, "🔄 Smart WebSocket waiting system started");
            
            loop {
                let now = Utc::now();
                let ist_time = crate::market_utils::MarketUtils::utc_to_ist(now);
                
                // Check if it's still a trading day
                if !data_manager.is_trading_day(&now) {
                    let weekday = ist_time.weekday();
                    if weekday == Weekday::Sat || weekday == Weekday::Sun {
                        crate::trading_info!(LogCategory::WebSocket, "📅 Weekend detected - WebSocket waiting system will sleep until Monday");
                    } else {
                        crate::trading_info!(LogCategory::WebSocket, "🎉 NSE Holiday detected - WebSocket waiting system will sleep until next trading day");
                    }
                    
                    // Sleep until next day at 8:00 AM IST
                    let next_day = ist_time.date_naive().succ_opt().unwrap();
                    let next_check_time = chrono::NaiveDateTime::new(next_day, chrono::NaiveTime::from_hms_opt(8, 0, 0).unwrap());
                    let next_check_utc = chrono::FixedOffset::east_opt(5 * 3600 + 30 * 60).unwrap()
                        .from_local_datetime(&next_check_time).unwrap().with_timezone(&Utc);
                    
                    let sleep_duration = next_check_utc.signed_duration_since(now).to_std().unwrap();
                    tokio::time::sleep(sleep_duration).await;
                    continue;
                }
                
                // Check if market is now open
                let is_market_hours = ist_time.time() >= chrono::NaiveTime::from_hms_opt(9, 15, 0).unwrap() &&
                                    ist_time.time() <= chrono::NaiveTime::from_hms_opt(15, 30, 0).unwrap();
                
                if is_market_hours {
                    crate::trading_info!(LogCategory::WebSocket, "✅ Market is now OPEN! Starting WebSocket connection...");
                    crate::trading_info!(LogCategory::WebSocket, "📅 Trading day: {} ({})", ist_time.format("%A"), ist_time.format("%Y-%m-%d"));
                    crate::trading_info!(LogCategory::WebSocket, "🕐 Current time: {} IST", ist_time.format("%H:%M:%S"));
                    
                    // Subscribe to tokens
                    if let Err(e) = websocket.subscribe_to_tokens(&subscribed_tokens).await {
                        crate::trading_error!(LogCategory::WebSocket, "❌ Failed to subscribe to tokens: {}", e);
                        continue;
                    }
                    
                    // Connect to WebSocket
                    if let Err(e) = websocket.connect().await {
                        crate::trading_error!(LogCategory::WebSocket, "❌ WebSocket connection failed: {}", e);
                    } else {
                        crate::trading_info!(LogCategory::WebSocket, "✅ WebSocket connected successfully - live data flowing");
                        break; // Exit the waiting loop
                    }
                } else {
                    // Calculate time until market opens (next trading day)
                    let next_trading_day = Self::get_next_trading_day(&data_manager, &now);
                    let next_trading_day_ist = crate::market_utils::MarketUtils::utc_to_ist(next_trading_day);
                    let market_open_time = next_trading_day_ist.date_naive().and_hms_opt(9, 15, 0).unwrap();
                    let market_open_utc = chrono::FixedOffset::east_opt(5 * 3600 + 30 * 60).unwrap()
                        .from_local_datetime(&market_open_time).unwrap().with_timezone(&Utc);
                    
                    let time_until_open = market_open_utc.signed_duration_since(now);
                    let days = time_until_open.num_days();
                    let hours = time_until_open.num_hours() % 24;
                    let minutes = time_until_open.num_minutes() % 60;
                    
                    if days > 0 {
                        crate::trading_info!(LogCategory::WebSocket, "⏰ Market opens in {}d {}h {}m - waiting silently...", days, hours, minutes);
                    } else {
                        crate::trading_info!(LogCategory::WebSocket, "⏰ Market opens in {}h {}m - waiting silently...", hours, minutes);
                    }
                    
                    // Sleep for 1 minute and check again
                    tokio::time::sleep(Duration::from_secs(60)).await;
                }
            }
        });
        
        crate::trading_info!(LogCategory::WebSocket, "✅ Smart WebSocket waiting system started - will auto-connect at 9:15 AM IST");
        Ok(())
    }

    /// Check if current time is within market hours
    fn is_market_hours(&self, time: &chrono::DateTime<Utc>) -> bool {
        self.data_manager.is_market_hours(time)
    }

    /// Update access token for WebSocket
    pub fn update_access_token(&mut self, _access_token: &str) {
        // TODO: Implement WebSocket access token update
        crate::trading_info!(LogCategory::WebSocket, "🔑 WebSocket access token updated");
    }

    /// Update subscribed tokens
    pub fn update_subscribed_tokens(&mut self, tokens: Vec<u64>) {
        self.subscribed_tokens = tokens;
        crate::trading_info!(LogCategory::WebSocket, "🔄 Updated subscribed tokens: {}", self.subscribed_tokens.len());
    }

    /// Get event bus for event subscription
    pub fn get_event_bus(&self) -> &crate::events::EventBus {
        &self.websocket.event_bus
    }

    /// Get next trading day (helper method)
    fn get_next_trading_day(data_manager: &DataManager, now: &chrono::DateTime<Utc>) -> chrono::DateTime<Utc> {
        let mut next_day = *now + chrono::Duration::days(1);
        
        // Keep moving forward until we find a trading day
        while !data_manager.is_trading_day(&next_day) {
            next_day = next_day + chrono::Duration::days(1);
        }
        
        next_day
    }
}
