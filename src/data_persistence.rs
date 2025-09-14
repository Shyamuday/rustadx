use std::fs;
use std::path::Path;
use rayon::prelude::*;
use chrono::Utc;
use crate::data_models::{DataStore, MarketStatus, InstrumentData, CandleData, TickData, TokenMetadata, DataStatus, DataSource};
use crate::enhanced_error::{TradingError, ErrorContext, TradingResult};
use crate::logger::LogCategory;
use std::collections::HashMap;

/// Data persistence operations for saving and loading data
pub struct DataPersistence;

impl DataPersistence {
    /// Load or create a new data store
    pub fn load_or_create_store(data_file: &str) -> DataStore {
        if Path::new(data_file).exists() {
            match fs::read_to_string(data_file) {
                Ok(content) => {
                    match serde_json::from_str::<DataStore>(&content) {
                        Ok(store) => {
                            crate::trading_info!(LogCategory::Data, "📂 Loaded existing data store");
                            store
                        }
                        Err(e) => {
                            crate::trading_warn!(LogCategory::Data, "⚠️ Failed to parse data store: {}, creating new", e);
                            Self::create_empty_store()
                        }
                    }
                }
                Err(e) => {
                    crate::trading_warn!(LogCategory::Data, "⚠️ Failed to read data store: {}, creating new", e);
                    Self::create_empty_store()
                }
            }
        } else {
            crate::trading_info!(LogCategory::Data, "📂 Creating new data store");
            Self::create_empty_store()
        }
    }

    /// Create an empty data store
    pub fn create_empty_store() -> DataStore {
        DataStore {
            instruments: HashMap::new(),
            market_status: MarketStatus {
                trading_days: Vec::new(),
                holidays: crate::market_utils::MarketUtils::get_nse_holidays_2024(),
                last_market_close: None,
                next_market_open: None,
            },
            last_sync: Utc::now(),
        }
    }

    /// Create empty instrument data
    pub fn create_empty_instrument_data() -> InstrumentData {
        InstrumentData {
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

    /// Save data store in organized structure
    pub fn save_store(store: &DataStore, token_to_symbol: &HashMap<u64, String>) -> TradingResult<()> {
        // Create organized data directory structure
        let data_dir = "data";
        let historical_dir = format!("{}/historical", data_dir);
        let live_dir = format!("{}/live", data_dir);
        let market_dir = format!("{}/market", data_dir);
        
        // Create directories
        fs::create_dir_all(&historical_dir)?;
        fs::create_dir_all(&live_dir)?;
        fs::create_dir_all(&market_dir)?;
        
        // Save market status
        let market_status_file = format!("{}/market_status.json", market_dir);
        let market_content = serde_json::to_string_pretty(&store.market_status)?;
        fs::write(&market_status_file, market_content)?;
        
        // 🚀 PARALLEL: Save each token's data in organized structure
        let save_results: Result<Vec<_>, TradingError> = store.instruments.par_iter().map(|(token, instrument_data)| {
            // Use symbol if available, otherwise fall back to token
            let file_identifier = if let Some(symbol) = token_to_symbol.get(token) {
                symbol.clone()
            } else {
                token.to_string()
            };
            
            // Save historical data
            if !instrument_data.historical_1h_candles.is_empty() {
                let hist_1h_file = format!("{}/{}_1h_candles.json", historical_dir, file_identifier);
                let hist_1h_content = serde_json::to_string_pretty(&instrument_data.historical_1h_candles)?;
                fs::write(&hist_1h_file, hist_1h_content)?;
            }
            
            if !instrument_data.historical_1m_candles.is_empty() {
                let hist_1m_file = format!("{}/{}_1m_candles.json", historical_dir, file_identifier);
                let hist_1m_content = serde_json::to_string_pretty(&instrument_data.historical_1m_candles)?;
                fs::write(&hist_1m_file, hist_1m_content)?;
            }
            
            // Save live data
            if !instrument_data.live_1m_candles.is_empty() {
                let live_1m_file = format!("{}/{}_1m_candles.json", live_dir, file_identifier);
                let live_1m_content = serde_json::to_string_pretty(&instrument_data.live_1m_candles)?;
                fs::write(&live_1m_file, live_1m_content)?;
            }
            
            if !instrument_data.live_ticks.is_empty() {
                let live_ticks_file = format!("{}/{}_ticks.json", live_dir, file_identifier);
                let live_ticks_content = serde_json::to_string_pretty(&instrument_data.live_ticks)?;
                fs::write(&live_ticks_file, live_ticks_content)?;
            }
            
            // Save metadata
            let metadata = TokenMetadata {
                token: *token,
                last_historical_update: instrument_data.last_historical_update,
                last_live_update: instrument_data.last_live_update,
                data_status: instrument_data.data_status.clone(),
                data_source: instrument_data.data_source.clone(),
                historical_1h_count: instrument_data.historical_1h_candles.len(),
                historical_1m_count: instrument_data.historical_1m_candles.len(),
                live_1m_count: instrument_data.live_1m_candles.len(),
                live_ticks_count: instrument_data.live_ticks.len(),
            };
            
            let metadata_file = format!("{}/{}_metadata.json", data_dir, file_identifier);
            let metadata_content = serde_json::to_string_pretty(&metadata)
                .map_err(|e| TradingError::DataError {
                    message: format!("Failed to serialize metadata: {}", e),
                    context: ErrorContext::new("save_store", "data_persistence"),
                })?;
            fs::write(&metadata_file, metadata_content)
                .map_err(|e| TradingError::DataError {
                    message: format!("Failed to write metadata file: {}", e),
                    context: ErrorContext::new("save_store", "data_persistence"),
                })?;
            
            Ok(())
        }).collect();
        
        // Handle any errors from parallel processing
        save_results?;
        
        crate::trading_info!(LogCategory::Data, "💾 Data saved in organized structure:");
        crate::trading_info!(LogCategory::Data, "  📁 Historical data: {}/", historical_dir);
        crate::trading_info!(LogCategory::Data, "  📁 Live data: {}/", live_dir);
        crate::trading_info!(LogCategory::Data, "  📁 Market data: {}/", market_dir);
        crate::trading_info!(LogCategory::Data, "  📊 Total tokens: {}", store.instruments.len());
        Ok(())
    }

    /// Save WebSocket data per token with symbol-based filenames
    pub fn save_websocket_data_per_token(
        instruments: &HashMap<u64, InstrumentData>,
        token_to_symbol: &HashMap<u64, String>
    ) -> TradingResult<()> {
        let websocket_dir = "data/websocket";
        fs::create_dir_all(websocket_dir)?;

        for (token, instrument_data) in instruments {
            // Get symbol for this token
            let symbol = token_to_symbol.get(token)
                .map(|s| s.as_str())
                .unwrap_or("UNKNOWN");

            // Save live 1-minute candles
            if !instrument_data.live_1m_candles.is_empty() {
                let file_path = format!("{}/{}_1m_candles.json", websocket_dir, symbol);
                let content = serde_json::to_string_pretty(&instrument_data.live_1m_candles)?;
                fs::write(&file_path, content)?;
                crate::trading_info!(LogCategory::Data, "💾 Saved {} live 1M candles to {}", instrument_data.live_1m_candles.len(), file_path);
            }

            // Save live ticks
            if !instrument_data.live_ticks.is_empty() {
                let file_path = format!("{}/{}_ticks.json", websocket_dir, symbol);
                let content = serde_json::to_string_pretty(&instrument_data.live_ticks)?;
                fs::write(&file_path, content)?;
                crate::trading_info!(LogCategory::Data, "💾 Saved {} live ticks to {}", instrument_data.live_ticks.len(), file_path);
            }

            // Save metadata
            let metadata = TokenMetadata {
                token: *token,
                last_historical_update: instrument_data.last_historical_update,
                last_live_update: instrument_data.last_live_update,
                data_status: instrument_data.data_status.clone(),
                data_source: instrument_data.data_source.clone(),
                historical_1h_count: instrument_data.historical_1h_candles.len(),
                historical_1m_count: instrument_data.historical_1m_candles.len(),
                live_1m_count: instrument_data.live_1m_candles.len(),
                live_ticks_count: instrument_data.live_ticks.len(),
            };

            let metadata_path = format!("{}/{}_metadata.json", websocket_dir, symbol);
            let metadata_content = serde_json::to_string_pretty(&metadata)?;
            fs::write(&metadata_path, metadata_content)?;
        }

        crate::trading_info!(LogCategory::Data, "💾 WebSocket data saved per token in {}/", websocket_dir);
        Ok(())
    }

    /// Save individual tick file with symbol name
    pub fn save_individual_tick_file(_token: u64, symbol_name: &str, tick: &TickData) -> TradingResult<()> {
        let live_dir = "data/live";
        fs::create_dir_all(live_dir)?;

        // Create file path with symbol name
        let file_path = format!("{}/{}_ticks.json", live_dir, symbol_name);
        
        // Read existing ticks or create new vector
        let mut ticks = if Path::new(&file_path).exists() {
            let content = fs::read_to_string(&file_path)?;
            serde_json::from_str::<Vec<TickData>>(&content).unwrap_or_default()
        } else {
            Vec::new()
        };
        
        // Add new tick
        ticks.push(tick.clone());
        
        // Keep only last 1 hour of tick data
        let one_hour_ago = Utc::now() - chrono::Duration::hours(1);
        ticks.retain(|t| t.timestamp >= one_hour_ago);
        
        // Save to file
        let content = serde_json::to_string_pretty(&ticks)?;
        fs::write(&file_path, content)?;
        
        Ok(())
    }

    /// Load hourly candles for a specific symbol from historical files
    pub fn get_hourly_candles_by_symbol(symbol: &str) -> Vec<CandleData> {
        let file_path = format!("data/historical/{}_1h_candles.json", symbol);
        
        if let Ok(content) = fs::read_to_string(&file_path) {
            if let Ok(candles) = serde_json::from_str::<Vec<CandleData>>(&content) {
                return candles;
            }
        }
        
        Vec::new()
    }

    /// Load minute candles for a specific symbol from historical files
    pub fn get_minute_candles_by_symbol(symbol: &str) -> Vec<CandleData> {
        let file_path = format!("data/historical/{}_1m_candles.json", symbol);
        
        if let Ok(content) = fs::read_to_string(&file_path) {
            if let Ok(candles) = serde_json::from_str::<Vec<CandleData>>(&content) {
                return candles;
            }
        }
        
        Vec::new()
    }

    /// Load ticks for a specific symbol from live files
    pub fn get_ticks_by_symbol(symbol: &str) -> Vec<TickData> {
        let file_path = format!("data/live/{}_ticks.json", symbol);
        
        if let Ok(content) = fs::read_to_string(&file_path) {
            if let Ok(ticks) = serde_json::from_str::<Vec<TickData>>(&content) {
                return ticks;
            }
        }
        
        Vec::new()
    }

    /// Load metadata for a specific symbol
    pub fn get_metadata_by_symbol(symbol: &str) -> Option<TokenMetadata> {
        let file_path = format!("data/{}_metadata.json", symbol);
        
        if let Ok(content) = fs::read_to_string(&file_path) {
            if let Ok(metadata) = serde_json::from_str::<TokenMetadata>(&content) {
                return Some(metadata);
            }
        }
        
        None
    }

    /// Get ticks for a specific minute from individual tick files
    pub fn get_ticks_for_minute(symbol: &str, minute_timestamp: chrono::DateTime<chrono::Utc>) -> TradingResult<Vec<TickData>> {
        let file_path = format!("data/live/{}_ticks.json", symbol);
        
        if let Ok(content) = fs::read_to_string(&file_path) {
            if let Ok(ticks) = serde_json::from_str::<Vec<TickData>>(&content) {
                // Filter ticks for the specific minute
                let minute_start = minute_timestamp;
                let minute_end = minute_timestamp + chrono::Duration::minutes(1);
                
                let filtered_ticks: Vec<TickData> = ticks.into_iter()
                    .filter(|tick| tick.timestamp >= minute_start && tick.timestamp < minute_end)
                    .collect();
                
                return Ok(filtered_ticks);
            }
        }
        
        Ok(vec![])
    }

    /// Backup data store
    pub fn backup_data_store(data_file: &str) -> TradingResult<()> {
        if Path::new(data_file).exists() {
            let backup_file = format!("{}.backup.{}", data_file, Utc::now().timestamp());
            fs::copy(data_file, &backup_file)?;
            crate::trading_info!(LogCategory::Data, "💾 Data store backed up to {}", backup_file);
        }
        Ok(())
    }

    /// Clean up old backup files
    pub fn cleanup_old_backups(data_file: &str, keep_days: u64) -> TradingResult<()> {
        let data_dir = Path::new(data_file).parent().unwrap_or(Path::new("."));
        let cutoff_time = Utc::now() - chrono::Duration::days(keep_days as i64);
        
        if let Ok(entries) = fs::read_dir(data_dir) {
            for entry in entries.flatten() {
                if let Some(file_name) = entry.file_name().to_str() {
                    if file_name.starts_with("trading_data.json.backup.") {
                        if let Ok(metadata) = entry.metadata() {
                            if let Ok(modified) = metadata.modified() {
                                let modified_time = chrono::DateTime::<Utc>::from(modified);
                                if modified_time < cutoff_time {
                                    if let Err(e) = fs::remove_file(entry.path()) {
                                        crate::trading_warn!(LogCategory::Data, "⚠️ Failed to remove old backup {}: {}", file_name, e);
                                    } else {
                                        crate::trading_info!(LogCategory::Data, "🗑️ Removed old backup: {}", file_name);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        
        Ok(())
    }

    /// Load hourly candles from JSON file
    pub fn load_hourly_candles_from_json(data_file: &str, instrument_token: u64) -> Vec<CandleData> {
        // First try the consolidated trading_data.json
        if let Ok(content) = std::fs::read_to_string(data_file) {
            if let Ok(json_data) = serde_json::from_str::<serde_json::Value>(&content) {
                if let Some(instruments) = json_data.get("instruments") {
                    if let Some(instrument) = instruments.get(&instrument_token.to_string()) {
                        if let Some(hourly_candles) = instrument.get("hourly_candles") {
                            if let Ok(candles) = serde_json::from_value::<Vec<CandleData>>(hourly_candles.clone()) {
                                return candles;
                            }
                        }
                    }
                }
            }
        }
        
        // If not found, try to load from individual historical files
        Self::load_hourly_candles_from_historical_files(instrument_token)
    }
    
    /// Load hourly candles from historical files
    pub fn load_hourly_candles_from_historical_files(_instrument_token: u64) -> Vec<CandleData> {
        // For now, we'll implement a simple approach that loads from symbol-based files
        // In a real implementation, you'd need proper token-to-symbol mapping
        let historical_dir = "data/historical";
        
        // Try to find files that might match this token
        if let Ok(entries) = std::fs::read_dir(historical_dir) {
            for entry in entries.flatten() {
                if let Some(file_name) = entry.file_name().to_str() {
                    if file_name.ends_with("_1h_candles.json") {
                        // Try to load this file and check if it has data
                        if let Ok(content) = std::fs::read_to_string(entry.path()) {
                            if let Ok(candles) = serde_json::from_str::<Vec<CandleData>>(&content) {
                                if !candles.is_empty() {
                                    // For now, return the first file we find with data
                                    // In a real implementation, you'd need proper token-to-symbol mapping
                                    return candles;
                                }
                            }
                        }
                    }
                }
            }
        }
        
        Vec::new()
    }
}
