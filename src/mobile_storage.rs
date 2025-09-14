use crate::data_models::{DataStore, InstrumentData, CandleData, TickData};
use crate::enhanced_error::{TradingError, ErrorContext, TradingResult};
use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use chrono::{DateTime, Utc};
use rusqlite::{Connection, Result as SqliteResult, params};
use std::path::Path;
use crate::logger::LogCategory;

/// Mobile-optimized storage using SQLite
pub struct MobileStorage {
    db_path: String,
    connection: Connection,
}

impl MobileStorage {
    pub fn new(db_path: &str) -> TradingResult<Self> {
        crate::trading_info!(LogCategory::Data, "📱 Initializing mobile SQLite storage: {}", db_path);
        
        // Create database directory if it doesn't exist
        if let Some(parent) = Path::new(db_path).parent() {
            std::fs::create_dir_all(parent)?;
        }
        
        let connection = Connection::open(db_path)?;
        let storage = Self {
            db_path: db_path.to_string(),
            connection,
        };
        
        storage.init_tables()?;
        Ok(storage)
    }

    fn init_tables(&self) -> TradingResult<()> {
        crate::trading_info!(LogCategory::Data, "📱 Creating mobile database tables");
        
        // Create instruments table
        self.connection.execute(
            "CREATE TABLE IF NOT EXISTS instruments (
                token INTEGER PRIMARY KEY,
                symbol TEXT NOT NULL,
                last_historical_update INTEGER,
                last_live_update INTEGER,
                data_status TEXT,
                data_source TEXT
            )",
            [],
        )?;

        // Create hourly candles table (optimized for mobile)
        self.connection.execute(
            "CREATE TABLE IF NOT EXISTS hourly_candles (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                token INTEGER NOT NULL,
                timestamp INTEGER NOT NULL,
                open REAL NOT NULL,
                high REAL NOT NULL,
                low REAL NOT NULL,
                close REAL NOT NULL,
                volume INTEGER NOT NULL,
                FOREIGN KEY (token) REFERENCES instruments (token),
                UNIQUE(token, timestamp)
            )",
            [],
        )?;

        // Create minute candles table (limited retention for mobile)
        self.connection.execute(
            "CREATE TABLE IF NOT EXISTS minute_candles (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                token INTEGER NOT NULL,
                timestamp INTEGER NOT NULL,
                open REAL NOT NULL,
                high REAL NOT NULL,
                low REAL NOT NULL,
                close REAL NOT NULL,
                volume INTEGER NOT NULL,
                FOREIGN KEY (token) REFERENCES instruments (token),
                UNIQUE(token, timestamp)
            )",
            [],
        )?;

        // Create live ticks table (minimal retention)
        self.connection.execute(
            "CREATE TABLE IF NOT EXISTS live_ticks (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                token INTEGER NOT NULL,
                timestamp INTEGER NOT NULL,
                price REAL NOT NULL,
                volume INTEGER NOT NULL,
                bid REAL,
                ask REAL,
                last_trade_time INTEGER,
                FOREIGN KEY (token) REFERENCES instruments (token)
            )",
            [],
        )?;

        // Create indexes for better performance
        self.connection.execute(
            "CREATE INDEX IF NOT EXISTS idx_hourly_token_time ON hourly_candles (token, timestamp)",
            [],
        )?;

        self.connection.execute(
            "CREATE INDEX IF NOT EXISTS idx_minute_token_time ON minute_candles (token, timestamp)",
            [],
        )?;

        self.connection.execute(
            "CREATE INDEX IF NOT EXISTS idx_ticks_token_time ON live_ticks (token, timestamp)",
            [],
        )?;

        crate::trading_info!(LogCategory::Data, "✅ Mobile database tables created successfully");
        Ok(())
    }

    /// Add or update instrument metadata
    pub fn upsert_instrument(&self, token: u64, symbol: &str) -> TradingResult<()> {
        self.connection.execute(
            "INSERT OR REPLACE INTO instruments (token, symbol, data_status, data_source) 
             VALUES (?1, ?2, 'active', 'mobile')",
            params![token, symbol],
        )?;
        Ok(())
    }

    /// Add hourly candle with mobile optimization
    pub fn add_hourly_candle(&self, token: u64, candle: &CandleData) -> TradingResult<()> {
        self.connection.execute(
            "INSERT OR REPLACE INTO hourly_candles (token, timestamp, open, high, low, close, volume)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                token,
                candle.timestamp.timestamp(),
                candle.open,
                candle.high,
                candle.low,
                candle.close,
                candle.volume
            ],
        )?;

        // Mobile optimization: Keep only last 7 days of hourly data
        self.cleanup_old_hourly_data(token)?;
        Ok(())
    }

    /// Add minute candle with mobile optimization
    pub fn add_minute_candle(&self, token: u64, candle: &CandleData) -> TradingResult<()> {
        self.connection.execute(
            "INSERT OR REPLACE INTO minute_candles (token, timestamp, open, high, low, close, volume)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                token,
                candle.timestamp.timestamp(),
                candle.open,
                candle.high,
                candle.low,
                candle.close,
                candle.volume
            ],
        )?;

        // Mobile optimization: Keep only last 24 hours of minute data
        self.cleanup_old_minute_data(token)?;
        Ok(())
    }

    /// Add live tick with mobile optimization
    pub fn add_live_tick(&self, token: u64, tick: &TickData) -> TradingResult<()> {
        self.connection.execute(
            "INSERT INTO live_ticks (token, timestamp, price, volume, bid, ask, last_trade_time)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                token,
                tick.timestamp.timestamp(),
                tick.price,
                tick.volume,
                tick.bid,
                tick.ask,
                tick.last_trade_time.map(|t| t.timestamp())
            ],
        )?;

        // Mobile optimization: Keep only last 100 ticks per token
        self.cleanup_old_ticks(token)?;
        Ok(())
    }

    /// Get hourly candles for a token (mobile-optimized)
    pub fn get_hourly_candles(&self, token: u64, limit: Option<usize>) -> TradingResult<Vec<CandleData>> {
        let limit = limit.unwrap_or(168); // Default: 1 week (7 days * 24 hours)
        
        let mut stmt = self.connection.prepare(
            "SELECT timestamp, open, high, low, close, volume 
             FROM hourly_candles 
             WHERE token = ?1 
             ORDER BY timestamp DESC 
             LIMIT ?2"
        )?;

        let rows = stmt.query_map(params![token, limit], |row| {
            Ok(CandleData {
                timestamp: DateTime::from_timestamp(row.get::<_, i64>(0)?, 0)
                    .unwrap_or_else(|| Utc::now()),
                open: row.get(1)?,
                high: row.get(2)?,
                low: row.get(3)?,
                close: row.get(4)?,
                volume: row.get(5)?,
            })
        })?;

        let mut candles = Vec::new();
        for row in rows {
            candles.push(row?);
        }
        
        candles.reverse(); // Return in chronological order
        Ok(candles)
    }

    /// Get minute candles for a token (mobile-optimized)
    pub fn get_minute_candles(&self, token: u64, limit: Option<usize>) -> TradingResult<Vec<CandleData>> {
        let limit = limit.unwrap_or(1440); // Default: 1 day (24 hours * 60 minutes)
        
        let mut stmt = self.connection.prepare(
            "SELECT timestamp, open, high, low, close, volume 
             FROM minute_candles 
             WHERE token = ?1 
             ORDER BY timestamp DESC 
             LIMIT ?2"
        )?;

        let rows = stmt.query_map(params![token, limit], |row| {
            Ok(CandleData {
                timestamp: DateTime::from_timestamp(row.get::<_, i64>(0)?, 0)
                    .unwrap_or_else(|| Utc::now()),
                open: row.get(1)?,
                high: row.get(2)?,
                low: row.get(3)?,
                close: row.get(4)?,
                volume: row.get(5)?,
            })
        })?;

        let mut candles = Vec::new();
        for row in rows {
            candles.push(row?);
        }
        
        candles.reverse(); // Return in chronological order
        Ok(candles)
    }

    /// Get recent live ticks for a token
    pub fn get_recent_ticks(&self, token: u64, limit: usize) -> TradingResult<Vec<TickData>> {
        let mut stmt = self.connection.prepare(
            "SELECT timestamp, price, volume, bid, ask, last_trade_time 
             FROM live_ticks 
             WHERE token = ?1 
             ORDER BY timestamp DESC 
             LIMIT ?2"
        )?;

        let rows = stmt.query_map(params![token, limit], |row| {
            Ok(TickData {
                timestamp: DateTime::from_timestamp(row.get::<_, i64>(0)?, 0)
                    .unwrap_or_else(|| Utc::now()),
                price: row.get(1)?,
                volume: row.get(2)?,
                bid: row.get(3)?,
                ask: row.get(4)?,
                last_trade_time: row.get::<_, Option<i64>>(5)?
                    .map(|t| DateTime::from_timestamp(t, 0))
                    .flatten(),
            })
        })?;

        let mut ticks = Vec::new();
        for row in rows {
            ticks.push(row?);
        }
        
        ticks.reverse(); // Return in chronological order
        Ok(ticks)
    }

    /// Mobile-specific cleanup methods
    fn cleanup_old_hourly_data(&self, token: u64) -> TradingResult<()> {
        // Keep only last 7 days (168 hours)
        let cutoff = Utc::now().timestamp() - (7 * 24 * 60 * 60);
        self.connection.execute(
            "DELETE FROM hourly_candles WHERE token = ?1 AND timestamp < ?2",
            params![token, cutoff],
        )?;
        Ok(())
    }

    fn cleanup_old_minute_data(&self, token: u64) -> TradingResult<()> {
        // Keep only last 24 hours (1440 minutes)
        let cutoff = Utc::now().timestamp() - (24 * 60 * 60);
        self.connection.execute(
            "DELETE FROM minute_candles WHERE token = ?1 AND timestamp < ?2",
            params![token, cutoff],
        )?;
        Ok(())
    }

    fn cleanup_old_ticks(&self, token: u64) -> TradingResult<()> {
        // Keep only last 100 ticks per token
        self.connection.execute(
            "DELETE FROM live_ticks WHERE token = ?1 AND id NOT IN (
                SELECT id FROM live_ticks WHERE token = ?1 ORDER BY timestamp DESC LIMIT 100
            )",
            params![token],
        )?;
        Ok(())
    }

    /// Get database statistics for mobile monitoring
    pub fn get_stats(&self) -> TradingResult<MobileDbStats> {
        let instrument_count: i64 = self.connection.query_row(
            "SELECT COUNT(*) FROM instruments", [], |row| row.get(0)
        )?;

        let hourly_count: i64 = self.connection.query_row(
            "SELECT COUNT(*) FROM hourly_candles", [], |row| row.get(0)
        )?;

        let minute_count: i64 = self.connection.query_row(
            "SELECT COUNT(*) FROM minute_candles", [], |row| row.get(0)
        )?;

        let ticks_count: i64 = self.connection.query_row(
            "SELECT COUNT(*) FROM live_ticks", [], |row| row.get(0)
        )?;

        let db_size = std::fs::metadata(&self.db_path)?.len();

        Ok(MobileDbStats {
            instruments: instrument_count as usize,
            hourly_candles: hourly_count as usize,
            minute_candles: minute_count as usize,
            live_ticks: ticks_count as usize,
            db_size_bytes: db_size,
        })
    }

    /// Optimize database for mobile (vacuum and analyze)
    pub fn optimize(&self) -> TradingResult<()> {
        crate::trading_info!(LogCategory::Data, "📱 Optimizing mobile database");
        
        self.connection.execute("VACUUM", [])?;
        self.connection.execute("ANALYZE", [])?;
        
        crate::trading_info!(LogCategory::Data, "✅ Mobile database optimized");
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MobileDbStats {
    pub instruments: usize,
    pub hourly_candles: usize,
    pub minute_candles: usize,
    pub live_ticks: usize,
    pub db_size_bytes: u64,
}

impl MobileDbStats {
    pub fn db_size_mb(&self) -> f64 {
        self.db_size_bytes as f64 / (1024.0 * 1024.0)
    }

    pub fn total_records(&self) -> usize {
        self.instruments + self.hourly_candles + self.minute_candles + self.live_ticks
    }
}

/// Mobile storage configuration
#[derive(Debug, Clone)]
pub struct MobileStorageConfig {
    pub db_path: String,
    pub max_hourly_days: u32,
    pub max_minute_hours: u32,
    pub max_ticks_per_token: usize,
    pub auto_optimize_interval: u64, // seconds
}

impl Default for MobileStorageConfig {
    fn default() -> Self {
        Self {
            db_path: "/data/data/com.termux/files/home/omega/trading.db".to_string(),
            max_hourly_days: 7,  // Keep 7 days of hourly data
            max_minute_hours: 24, // Keep 24 hours of minute data
            max_ticks_per_token: 100, // Keep 100 ticks per token
            auto_optimize_interval: 3600, // Optimize every hour
        }
    }
}
