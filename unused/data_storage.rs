use crate::data_models::{DataStore, InstrumentData, TokenMetadata, MarketStatus, DataStatus, DataSource};
use crate::enhanced_error::{TradingError, ErrorContext, TradingResult};
use crate::logger::LogCategory;
use crate::market_calendar::MarketCalendar;
use serde_json;
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use chrono::Utc;

/// Handles all data persistence and file I/O operations
pub struct DataStorage {
    data_file: String,
}

impl DataStorage {
    /// Create a new data storage instance
    pub fn new(data_file: &str) -> Self {
        Self {
            data_file: data_file.to_string(),
        }
    }

    /// Load existing data store or create a new one
    pub fn load_or_create_store(&self) -> TradingResult<DataStore> {
        if Path::new(&self.data_file).exists() {
            match fs::read_to_string(&self.data_file) {
                Ok(content) => {
                    match serde_json::from_str::<DataStore>(&content) {
                        Ok(store) => {
                            crate::trading_info!(LogCategory::Data, "📂 Loaded existing data store");
                            Ok(store)
                        }
                        Err(e) => {
                            crate::trading_warn!(LogCategory::Data, "⚠️ Failed to parse data store: {}, creating new", e);
                            Ok(self.create_empty_store())
                        }
                    }
                }
                Err(e) => {
                    crate::trading_warn!(LogCategory::Data, "⚠️ Failed to read data store: {}, creating new", e);
                    Ok(self.create_empty_store())
                }
            }
        } else {
            crate::trading_info!(LogCategory::Data, "📂 Creating new data store");
            Ok(self.create_empty_store())
        }
    }

    /// Create an empty data store
    pub fn create_empty_store(&self) -> DataStore {
        DataStore {
            instruments: HashMap::new(),
            market_status: MarketStatus {
                trading_days: Vec::new(),
                holidays: MarketCalendar::get_nse_holidays_2024(),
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

    /// Save the complete data store in organized structure
    pub fn save_store(&self, store: &DataStore, token_to_symbol: &HashMap<u64, String>) -> TradingResult<()> {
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
        
        // Save each token's data in organized structure
        for (token, instrument_data) in &store.instruments {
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
            let metadata_content = serde_json::to_string_pretty(&metadata)?;
            fs::write(&metadata_file, metadata_content)?;
        }
        
        crate::trading_info!(LogCategory::Data, "💾 Data saved in organized structure:");
        crate::trading_info!(LogCategory::Data, "  📁 Historical data: {}/", historical_dir);
        crate::trading_info!(LogCategory::Data, "  📁 Live data: {}/", live_dir);
        crate::trading_info!(LogCategory::Data, "  📁 Market data: {}/", market_dir);
        crate::trading_info!(LogCategory::Data, "  📊 Total tokens: {}", store.instruments.len());
        Ok(())
    }

    /// Save WebSocket data per token with symbol-based filenames
    pub fn save_websocket_data_per_token(&self, store: &DataStore, token_to_symbol: &HashMap<u64, String>) -> TradingResult<()> {
        let websocket_dir = "data/websocket";
        std::fs::create_dir_all(websocket_dir)?;

        for (token, instrument_data) in &store.instruments {
            // Get symbol for this token
            let symbol = token_to_symbol.get(token)
                .map(|s| s.clone())
                .unwrap_or_else(|| format!("TOKEN_{}", token));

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
    pub fn save_individual_tick_file(&self, symbol_name: &str, tick_data: &[crate::data_models::TickData]) -> TradingResult<()> {
        let live_dir = "data/live";
        std::fs::create_dir_all(live_dir)?;

        // Create file path with symbol name
        let file_path = format!("{}/{}_ticks.json", live_dir, symbol_name);
        
        // Save tick data
        let content = serde_json::to_string_pretty(tick_data)?;
        std::fs::write(&file_path, content)?;
        
        Ok(())
    }

    /// Load hourly candles for a specific symbol from historical files
    pub fn load_hourly_candles_by_symbol(&self, symbol: &str) -> TradingResult<Vec<crate::data_models::CandleData>> {
        let file_path = format!("data/historical/{}_1h_candles.json", symbol);
        
        if let Ok(content) = fs::read_to_string(&file_path) {
            if let Ok(candles) = serde_json::from_str::<Vec<crate::data_models::CandleData>>(&content) {
                Ok(candles)
            } else {
                crate::trading_warn!(LogCategory::Data, "⚠️ Failed to parse hourly candles for symbol: {}", symbol);
                Ok(vec![])
            }
        } else {
            Ok(vec![])
        }
    }

    /// Load minute candles for a specific symbol from historical files
    pub fn load_minute_candles_by_symbol(&self, symbol: &str) -> TradingResult<Vec<crate::data_models::CandleData>> {
        let file_path = format!("data/historical/{}_1m_candles.json", symbol);
        
        if let Ok(content) = fs::read_to_string(&file_path) {
            if let Ok(candles) = serde_json::from_str::<Vec<crate::data_models::CandleData>>(&content) {
                Ok(candles)
            } else {
                crate::trading_warn!(LogCategory::Data, "⚠️ Failed to parse minute candles for symbol: {}", symbol);
                Ok(vec![])
            }
        } else {
            Ok(vec![])
        }
    }

    /// Load live candles for a specific symbol from live files
    pub fn load_live_candles_by_symbol(&self, symbol: &str) -> TradingResult<Vec<crate::data_models::CandleData>> {
        let file_path = format!("data/live/{}_1m_candles.json", symbol);
        
        if let Ok(content) = fs::read_to_string(&file_path) {
            if let Ok(candles) = serde_json::from_str::<Vec<crate::data_models::CandleData>>(&content) {
                Ok(candles)
            } else {
                crate::trading_warn!(LogCategory::Data, "⚠️ Failed to parse live candles for symbol: {}", symbol);
                Ok(vec![])
            }
        } else {
            Ok(vec![])
        }
    }

    /// Load live ticks for a specific symbol from live files
    pub fn load_live_ticks_by_symbol(&self, symbol: &str) -> TradingResult<Vec<crate::data_models::TickData>> {
        let file_path = format!("data/live/{}_ticks.json", symbol);
        
        if let Ok(content) = fs::read_to_string(&file_path) {
            if let Ok(ticks) = serde_json::from_str::<Vec<crate::data_models::TickData>>(&content) {
                Ok(ticks)
            } else {
                crate::trading_warn!(LogCategory::Data, "⚠️ Failed to parse live ticks for symbol: {}", symbol);
                Ok(vec![])
            }
        } else {
            Ok(vec![])
        }
    }

    /// Load metadata for a specific symbol
    pub fn load_metadata_by_symbol(&self, symbol: &str) -> TradingResult<Option<TokenMetadata>> {
        let file_path = format!("data/{}_metadata.json", symbol);
        
        if let Ok(content) = fs::read_to_string(&file_path) {
            if let Ok(metadata) = serde_json::from_str::<TokenMetadata>(&content) {
                Ok(Some(metadata))
            } else {
                crate::trading_warn!(LogCategory::Data, "⚠️ Failed to parse metadata for symbol: {}", symbol);
                Ok(None)
            }
        } else {
            Ok(None)
        }
    }

    /// Get all available symbols from historical data directory
    pub fn get_available_symbols(&self) -> TradingResult<Vec<String>> {
        let historical_dir = "data/historical";
        let mut symbols = Vec::new();
        
        if let Ok(entries) = fs::read_dir(historical_dir) {
            for entry in entries.flatten() {
                if let Some(file_name) = entry.file_name().to_str() {
                    if file_name.ends_with("_1h_candles.json") {
                        let symbol = file_name.replace("_1h_candles.json", "");
                        symbols.push(symbol);
                    }
                }
            }
        }
        
        Ok(symbols)
    }

    /// Clean up old data files (older than specified days)
    pub fn cleanup_old_data(&self, days: u64) -> TradingResult<()> {
        let cutoff_time = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|e| TradingError::SystemError {
                message: format!("Failed to get system time: {}", e),
                context: ErrorContext::new("cleanup_old_data", "data_storage"),
            })?
            .as_secs() - (days * 24 * 60 * 60);
        
        let data_dirs = vec!["data/historical", "data/live", "data/websocket"];
        
        for dir in data_dirs {
            if let Ok(entries) = fs::read_dir(dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.is_file() {
                        if let Ok(metadata) = entry.metadata() {
                            if let Ok(modified) = metadata.modified() {
                                if let Ok(modified_secs) = modified.duration_since(std::time::UNIX_EPOCH) {
                                    if modified_secs.as_secs() < cutoff_time {
                                        if let Err(e) = fs::remove_file(&path) {
                                            crate::trading_warn!(LogCategory::Data, "⚠️ Failed to remove old file {:?}: {}", path, e);
                                        } else {
                                            crate::trading_info!(LogCategory::Data, "🗑️ Cleaned up old file: {:?}", path);
                                        }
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

    /// Backup data store to a timestamped file
    pub fn backup_data_store(&self, store: &DataStore) -> TradingResult<String> {
        let timestamp = Utc::now().format("%Y%m%d_%H%M%S").to_string();
        let backup_file = format!("data_backup_{}.json", timestamp);
        
        let content = serde_json::to_string_pretty(store)?;
        fs::write(&backup_file, content)?;
        
        crate::trading_info!(LogCategory::Data, "💾 Data store backed up to: {}", backup_file);
        Ok(backup_file)
    }

    /// Restore data store from a backup file
    pub fn restore_data_store(&self, backup_file: &str) -> TradingResult<DataStore> {
        let content = fs::read_to_string(backup_file)?;
        let store = serde_json::from_str::<DataStore>(&content)?;
        
        crate::trading_info!(LogCategory::Data, "📂 Data store restored from: {}", backup_file);
        Ok(store)
    }

    /// Get data file path
    pub fn get_data_file_path(&self) -> &str {
        &self.data_file
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn test_create_empty_store() {
        let storage = DataStorage::new("test_data.json");
        let store = storage.create_empty_store();
        
        assert!(store.instruments.is_empty());
        assert!(!store.market_status.holidays.is_empty());
    }

    #[test]
    fn test_create_empty_instrument_data() {
        let data = DataStorage::create_empty_instrument_data();
        
        assert!(data.historical_1h_candles.is_empty());
        assert!(data.historical_1m_candles.is_empty());
        assert!(data.live_1m_candles.is_empty());
        assert!(data.live_ticks.is_empty());
    }
}
