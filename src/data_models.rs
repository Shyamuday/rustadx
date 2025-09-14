use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use chrono::{Utc, DateTime};

/// Represents a single candle data point with OHLCV information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CandleData {
    pub timestamp: DateTime<Utc>,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: u64,
}

/// Represents tick data from WebSocket feeds
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TickData {
    pub timestamp: DateTime<Utc>,
    pub price: f64,
    pub volume: u64,
    pub bid: Option<f64>,
    pub ask: Option<f64>,
    pub last_trade_time: Option<DateTime<Utc>>,
}

/// Represents all data for a single instrument/token
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstrumentData {
    // Historical Data (downloaded from API)
    pub historical_1h_candles: Vec<CandleData>,  // Historical 1-hour candles
    pub historical_1m_candles: Vec<CandleData>,  // Historical 1-minute candles (last 3 days)
    
    // Live WebSocket Data (real-time updates)
    pub live_1m_candles: Vec<CandleData>,        // Live 1-minute candles from WebSocket
    pub live_ticks: Vec<TickData>,               // Live tick data from WebSocket
    
    // Metadata
    pub last_historical_update: DateTime<Utc>,
    pub last_live_update: DateTime<Utc>,
    pub data_status: DataStatus,
    pub data_source: DataSource,
}

/// Indicates the source of the data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DataSource {
    Historical,  // Downloaded from API
    Live,        // From WebSocket
    Mixed,       // Both historical and live
}

/// Indicates the completeness status of data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DataStatus {
    Complete,
    Partial,
    Missing,
    Outdated,
}

/// Metadata for a specific token
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenMetadata {
    pub token: u64,
    pub last_historical_update: DateTime<Utc>,
    pub last_live_update: DateTime<Utc>,
    pub data_status: DataStatus,
    pub data_source: DataSource,
    pub historical_1h_count: usize,
    pub historical_1m_count: usize,
    pub live_1m_count: usize,
    pub live_ticks_count: usize,
}

/// Market status information including trading days and holidays
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketStatus {
    pub trading_days: Vec<String>, // YYYY-MM-DD format
    pub holidays: Vec<String>,     // YYYY-MM-DD format
    pub last_market_close: Option<DateTime<Utc>>,
    pub next_market_open: Option<DateTime<Utc>>,
}

/// Main data store containing all instrument data and market status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataStore {
    pub instruments: HashMap<u64, InstrumentData>,
    pub market_status: MarketStatus,
    pub last_sync: DateTime<Utc>,
}

/// Analysis result for data gaps
#[derive(Debug, Clone)]
pub struct GapAnalysis {
    pub missing_1h_periods: Vec<(DateTime<Utc>, DateTime<Utc>)>,
    pub missing_1m_periods: Vec<(DateTime<Utc>, DateTime<Utc>)>,
    pub needs_historical_download: bool,
    pub needs_live_recovery: bool,
}

/// Live tick statistics for today
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiveTickStats {
    pub total_tokens: usize,
    pub tokens_with_ticks: usize,
    pub total_ticks_today: usize,
    pub total_live_candles_today: usize,
    pub active_tokens: Vec<u64>,
    pub token_details: Vec<TokenTickInfo>,
    pub report_time: DateTime<Utc>,
}

/// Individual token tick information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenTickInfo {
    pub token: u64,
    pub tick_count: usize,
    pub candle_count: usize,
    pub last_tick_time: Option<DateTime<Utc>>,
    pub last_update: DateTime<Utc>,
}

/// Information about a built hourly candle
#[derive(Debug, Clone)]
pub struct HourlyCandleInfo {
    pub start: chrono::DateTime<chrono::Utc>,
    pub end: chrono::DateTime<chrono::Utc>,
    pub minute_count: usize,
}

/// Internal struct for hourly range calculations
#[derive(Debug, Clone)]
pub struct HourlyRange {
    pub start: chrono::DateTime<chrono::Utc>,
    pub end: chrono::DateTime<chrono::Utc>,
}

/// Event triggered when a new hourly candle is built
#[derive(Debug, Clone)]
pub struct StrategyTriggerEvent {
    pub token: u64,
    pub candle: CandleData,
    pub trigger_time: chrono::DateTime<chrono::Utc>,
    pub trigger_reason: String,
}

impl Default for InstrumentData {
    fn default() -> Self {
        Self {
            historical_1h_candles: Vec::new(),
            historical_1m_candles: Vec::new(),
            live_1m_candles: Vec::new(),
            live_ticks: Vec::new(),
            last_historical_update: Utc::now(),
            last_live_update: Utc::now(),
            data_status: DataStatus::Missing,
            data_source: DataSource::Historical,
        }
    }
}

impl Default for DataStore {
    fn default() -> Self {
        Self {
            instruments: HashMap::new(),
            market_status: MarketStatus {
                trading_days: Vec::new(),
                holidays: Vec::new(),
                last_market_close: None,
                next_market_open: None,
            },
            last_sync: Utc::now(),
        }
    }
}

impl CandleData {
    /// Create a new candle with the given parameters
    pub fn new(timestamp: DateTime<Utc>, open: f64, high: f64, low: f64, close: f64, volume: u64) -> Self {
        Self {
            timestamp,
            open,
            high,
            low,
            close,
            volume,
        }
    }

    /// Calculate the price change percentage
    pub fn change_percentage(&self) -> f64 {
        if self.close != 0.0 {
            (self.close - self.open) * 100.0 / self.open
        } else {
            0.0
        }
    }

    /// Check if this is a bullish candle (close > open)
    pub fn is_bullish(&self) -> bool {
        self.close > self.open
    }

    /// Check if this is a bearish candle (close < open)
    pub fn is_bearish(&self) -> bool {
        self.close < self.open
    }
}

impl TickData {
    /// Create a new tick with the given parameters
    pub fn new(timestamp: DateTime<Utc>, price: f64, volume: u64) -> Self {
        Self {
            timestamp,
            price,
            volume,
            bid: None,
            ask: None,
            last_trade_time: None,
        }
    }

    /// Create a new tick with bid/ask information
    pub fn new_with_bid_ask(timestamp: DateTime<Utc>, price: f64, volume: u64, bid: Option<f64>, ask: Option<f64>) -> Self {
        Self {
            timestamp,
            price,
            volume,
            bid,
            ask,
            last_trade_time: Some(timestamp),
        }
    }
}

impl TokenMetadata {
    /// Create new metadata for a token
    pub fn new(token: u64) -> Self {
        let now = Utc::now();
        Self {
            token,
            last_historical_update: now,
            last_live_update: now,
            data_status: DataStatus::Missing,
            data_source: DataSource::Historical,
            historical_1h_count: 0,
            historical_1m_count: 0,
            live_1m_count: 0,
            live_ticks_count: 0,
        }
    }

    /// Update metadata with new counts
    pub fn update_counts(&mut self, historical_1h: usize, historical_1m: usize, live_1m: usize, live_ticks: usize) {
        self.historical_1h_count = historical_1h;
        self.historical_1m_count = historical_1m;
        self.live_1m_count = live_1m;
        self.live_ticks_count = live_ticks;
    }
}

impl GapAnalysis {
    /// Create a new gap analysis
    pub fn new() -> Self {
        Self {
            missing_1h_periods: Vec::new(),
            missing_1m_periods: Vec::new(),
            needs_historical_download: false,
            needs_live_recovery: false,
        }
    }

    /// Check if there are any gaps that need attention
    pub fn has_gaps(&self) -> bool {
        self.needs_historical_download || self.needs_live_recovery
    }

    /// Get total number of missing periods
    pub fn total_missing_periods(&self) -> usize {
        self.missing_1h_periods.len() + self.missing_1m_periods.len()
    }
}

impl Default for GapAnalysis {
    fn default() -> Self {
        Self::new()
    }
}

impl HourlyCandleInfo {
    /// Create new hourly candle info
    pub fn new(start: chrono::DateTime<chrono::Utc>, end: chrono::DateTime<chrono::Utc>, minute_count: usize) -> Self {
        Self {
            start,
            end,
            minute_count,
        }
    }

    /// Get the duration of the hourly candle
    pub fn duration(&self) -> chrono::Duration {
        self.end.signed_duration_since(self.start)
    }
}

impl StrategyTriggerEvent {
    /// Create a new strategy trigger event
    pub fn new(token: u64, candle: CandleData, trigger_reason: String) -> Self {
        Self {
            token,
            candle,
            trigger_time: Utc::now(),
            trigger_reason,
        }
    }
}
