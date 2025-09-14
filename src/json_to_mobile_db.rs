use crate::mobile_storage::{MobileStorage, MobileDbStats};
use crate::data_models::{DataStore, InstrumentData, CandleData, TickData};
use crate::enhanced_error::{TradingError, ErrorContext, TradingResult};
use crate::logger::LogCategory;
use serde_json;
use std::fs;
use std::path::Path;
use chrono::{DateTime, Utc};

/// Migrate from JSON files to mobile SQLite database
pub struct JsonToMobileDbMigrator {
    json_data_dir: String,
    mobile_storage: MobileStorage,
}

impl JsonToMobileDbMigrator {
    pub fn new(json_data_dir: &str, db_path: &str) -> TradingResult<Self> {
        crate::trading_info!(LogCategory::Data, "📱 Initializing JSON to Mobile DB migrator");
        crate::trading_info!(LogCategory::Data, "📂 JSON directory: {}", json_data_dir);
        crate::trading_info!(LogCategory::Data, "🗄️ Mobile DB path: {}", db_path);
        
        let mobile_storage = MobileStorage::new(db_path)?;
        
        Ok(Self {
            json_data_dir: json_data_dir.to_string(),
            mobile_storage,
        })
    }

    /// Migrate all JSON data to mobile database
    pub async fn migrate_all(&self) -> TradingResult<MigrationStats> {
        crate::trading_info!(LogCategory::Data, "🚀 Starting migration from JSON to Mobile DB");
        
        let mut stats = MigrationStats::new();
        
        // Migrate instrument metadata
        self.migrate_instruments(&mut stats).await?;
        
        // Migrate historical data (with mobile optimization)
        self.migrate_historical_data(&mut stats).await?;
        
        // Optimize database after migration
        self.mobile_storage.optimize()?;
        
        crate::trading_info!(LogCategory::Data, "✅ Migration completed successfully");
        crate::trading_info!(LogCategory::Data, "📊 Migration stats: {:?}", stats);
        
        Ok(stats)
    }

    /// Migrate instrument metadata
    async fn migrate_instruments(&self, stats: &mut MigrationStats) -> TradingResult<()> {
        crate::trading_info!(LogCategory::Data, "📋 Migrating instrument metadata");
        
        // Load tradable tokens
        let tokens_file = format!("{}/../tradable_tokens.json", self.json_data_dir);
        if Path::new(&tokens_file).exists() {
            let content = fs::read_to_string(&tokens_file)?;
            let tokens: Vec<serde_json::Value> = serde_json::from_str(&content)?;
            
            for token_data in tokens {
                if let (Some(symbol), Some(token)) = (
                    token_data["symbol"].as_str(),
                    token_data["token"].as_u64()
                ) {
                    self.mobile_storage.upsert_instrument(token, symbol)?;
                    stats.instruments_migrated += 1;
                }
            }
            
            crate::trading_info!(LogCategory::Data, "✅ Migrated {} instruments", stats.instruments_migrated);
        }
        
        Ok(())
    }

    /// Migrate historical data with mobile optimization
    async fn migrate_historical_data(&self, stats: &mut MigrationStats) -> TradingResult<()> {
        crate::trading_info!(LogCategory::Data, "📊 Migrating historical data (mobile-optimized)");
        
        // Get all metadata files
        let metadata_files = self.find_metadata_files()?;
        
        for metadata_file in metadata_files {
            if let Some(token) = self.extract_token_from_filename(&metadata_file) {
                self.migrate_token_data(token, &metadata_file, stats).await?;
            }
        }
        
        crate::trading_info!(LogCategory::Data, "✅ Migrated data for {} tokens", stats.tokens_processed);
        Ok(())
    }

    /// Migrate data for a specific token
    async fn migrate_token_data(
        &self, 
        token: u64, 
        metadata_file: &str, 
        stats: &mut MigrationStats
    ) -> TradingResult<()> {
        // Load metadata to understand what data is available
        let metadata_content = fs::read_to_string(metadata_file)?;
        let metadata: serde_json::Value = serde_json::from_str(&metadata_content)?;
        
        // Migrate hourly candles (keep only last 7 days for mobile)
        if let Some(hourly_file) = metadata["hourly_file"].as_str() {
            self.migrate_hourly_candles(token, hourly_file, stats).await?;
        }
        
        // Migrate minute candles (keep only last 24 hours for mobile)
        if let Some(minute_file) = metadata["minute_file"].as_str() {
            self.migrate_minute_candles(token, minute_file, stats).await?;
        }
        
        // Migrate live ticks (keep only last 100 for mobile)
        if let Some(ticks_file) = metadata["ticks_file"].as_str() {
            self.migrate_live_ticks(token, ticks_file, stats).await?;
        }
        
        stats.tokens_processed += 1;
        Ok(())
    }

    /// Migrate hourly candles with mobile optimization
    async fn migrate_hourly_candles(
        &self, 
        token: u64, 
        hourly_file: &str, 
        stats: &mut MigrationStats
    ) -> TradingResult<()> {
        let file_path = format!("{}/{}", self.json_data_dir, hourly_file);
        if !Path::new(&file_path).exists() {
            return Ok(());
        }
        
        let content = fs::read_to_string(&file_path)?;
        let candles: Vec<serde_json::Value> = serde_json::from_str(&content)?;
        
        let cutoff_time = Utc::now().timestamp() - (7 * 24 * 60 * 60); // 7 days ago
        
        for candle_data in candles {
            if let Some(timestamp) = candle_data["timestamp"].as_str() {
                if let Ok(dt) = DateTime::parse_from_rfc3339(timestamp) {
                    // Only migrate recent data (mobile optimization)
                    if dt.timestamp() >= cutoff_time {
                        if let Ok(candle) = self.parse_candle_data(&candle_data) {
                            self.mobile_storage.add_hourly_candle(token, &candle)?;
                            stats.hourly_candles_migrated += 1;
                        }
                    }
                }
            }
        }
        
        Ok(())
    }

    /// Migrate minute candles with mobile optimization
    async fn migrate_minute_candles(
        &self, 
        token: u64, 
        minute_file: &str, 
        stats: &mut MigrationStats
    ) -> TradingResult<()> {
        let file_path = format!("{}/{}", self.json_data_dir, minute_file);
        if !Path::new(&file_path).exists() {
            return Ok(());
        }
        
        let content = fs::read_to_string(&file_path)?;
        let candles: Vec<serde_json::Value> = serde_json::from_str(&content)?;
        
        let cutoff_time = Utc::now().timestamp() - (24 * 60 * 60); // 24 hours ago
        
        for candle_data in candles {
            if let Some(timestamp) = candle_data["timestamp"].as_str() {
                if let Ok(dt) = DateTime::parse_from_rfc3339(timestamp) {
                    // Only migrate recent data (mobile optimization)
                    if dt.timestamp() >= cutoff_time {
                        if let Ok(candle) = self.parse_candle_data(&candle_data) {
                            self.mobile_storage.add_minute_candle(token, &candle)?;
                            stats.minute_candles_migrated += 1;
                        }
                    }
                }
            }
        }
        
        Ok(())
    }

    /// Migrate live ticks with mobile optimization
    async fn migrate_live_ticks(
        &self, 
        token: u64, 
        ticks_file: &str, 
        stats: &mut MigrationStats
    ) -> TradingResult<()> {
        let file_path = format!("{}/{}", self.json_data_dir, ticks_file);
        if !Path::new(&file_path).exists() {
            return Ok(());
        }
        
        let content = fs::read_to_string(&file_path)?;
        let ticks: Vec<serde_json::Value> = serde_json::from_str(&content)?;
        
        // Only migrate last 100 ticks (mobile optimization)
        let ticks_to_migrate = ticks.into_iter().rev().take(100).collect::<Vec<_>>();
        
        for tick_data in ticks_to_migrate {
            if let Ok(tick) = self.parse_tick_data(&tick_data) {
                self.mobile_storage.add_live_tick(token, &tick)?;
                stats.live_ticks_migrated += 1;
            }
        }
        
        Ok(())
    }

    /// Parse candle data from JSON
    fn parse_candle_data(&self, data: &serde_json::Value) -> TradingResult<CandleData> {
        Ok(CandleData {
            timestamp: DateTime::parse_from_rfc3339(
                data["timestamp"].as_str().ok_or("Missing timestamp")?
            )?.with_timezone(&Utc),
            open: data["open"].as_f64().ok_or("Missing open")?,
            high: data["high"].as_f64().ok_or("Missing high")?,
            low: data["low"].as_f64().ok_or("Missing low")?,
            close: data["close"].as_f64().ok_or("Missing close")?,
            volume: data["volume"].as_u64().ok_or("Missing volume")?,
        })
    }

    /// Parse tick data from JSON
    fn parse_tick_data(&self, data: &serde_json::Value) -> TradingResult<TickData> {
        Ok(TickData {
            timestamp: DateTime::parse_from_rfc3339(
                data["timestamp"].as_str().ok_or("Missing timestamp")?
            )?.with_timezone(&Utc),
            price: data["price"].as_f64().ok_or("Missing price")?,
            volume: data["volume"].as_u64().ok_or("Missing volume")?,
            bid: data["bid"].as_f64(),
            ask: data["ask"].as_f64(),
            last_trade_time: data["last_trade_time"]
                .as_str()
                .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
                .map(|dt| dt.with_timezone(&Utc)),
        })
    }

    /// Find all metadata files
    fn find_metadata_files(&self) -> TradingResult<Vec<String>> {
        let mut files = Vec::new();
        
        for entry in fs::read_dir(&self.json_data_dir)? {
            let entry = entry?;
            let path = entry.path();
            
            if path.is_file() {
                if let Some(filename) = path.file_name().and_then(|n| n.to_str()) {
                    if filename.ends_with("_metadata.json") {
                        files.push(path.to_string_lossy().to_string());
                    }
                }
            }
        }
        
        Ok(files)
    }

    /// Extract token from metadata filename
    fn extract_token_from_filename(&self, file_path: &str) -> Option<u64> {
        Path::new(file_path)
            .file_stem()
            .and_then(|stem| stem.to_str())
            .and_then(|stem| {
                if stem.ends_with("_metadata") {
                    stem.strip_suffix("_metadata")
                        .and_then(|token_str| token_str.parse::<u64>().ok())
                } else {
                    None
                }
            })
    }

    /// Get migration statistics
    pub fn get_migration_stats(&self) -> TradingResult<MobileDbStats> {
        self.mobile_storage.get_stats()
    }
}

#[derive(Debug, Clone)]
pub struct MigrationStats {
    pub instruments_migrated: usize,
    pub tokens_processed: usize,
    pub hourly_candles_migrated: usize,
    pub minute_candles_migrated: usize,
    pub live_ticks_migrated: usize,
    pub migration_time_seconds: u64,
}

impl MigrationStats {
    pub fn new() -> Self {
        Self {
            instruments_migrated: 0,
            tokens_processed: 0,
            hourly_candles_migrated: 0,
            minute_candles_migrated: 0,
            live_ticks_migrated: 0,
            migration_time_seconds: 0,
        }
    }

    pub fn total_records_migrated(&self) -> usize {
        self.instruments_migrated + 
        self.hourly_candles_migrated + 
        self.minute_candles_migrated + 
        self.live_ticks_migrated
    }
}
