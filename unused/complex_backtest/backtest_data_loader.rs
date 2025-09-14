use crate::data_models::CandleData;
use crate::enhanced_error::{TradingError, ErrorContext, TradingResult};
use crate::logger::LogCategory;
use crate::symbol_token_sync::{get_token_to_symbol_mapping, get_symbol_for_token, get_symbol_to_token_mapping};
use serde_json;
use std::fs;
use std::path::Path;
use std::collections::HashMap;
use chrono::{DateTime, Utc, Duration};
use rayon::prelude::*;

/// Separate data loader for backtesting that doesn't interfere with normal trading flow  
/// Uses the centralized symbol_token_sync system as the single source of truth
pub struct BacktestDataLoader {
    data_directory: String,
}

impl BacktestDataLoader {
    pub fn new(data_directory: &str) -> Self {
        Self {
            data_directory: data_directory.to_string(),
        }
    }

    /// Get the data directory path
    pub fn get_data_directory(&self) -> &str {
        &self.data_directory
    }

    /// Load token mapping using the centralized symbol_token_sync system  
    pub fn load_token_mapping(&mut self) -> TradingResult<()> {
        crate::trading_info!(LogCategory::Backtest, "📂 Loading token mapping for backtest");
        
        // All token-symbol mapping is now handled by the centralized symbol_token_sync system
        // No need to store duplicate mappings in this struct
        let mapping = get_token_to_symbol_mapping();
        crate::trading_info!(LogCategory::Backtest, "✅ Using centralized mapping with {} tokens", mapping.len());
        Ok(())
    }

    /// Load all symbols that have historical 1H data
    /// Now properly uses the centralized token-symbol mapping system
    pub fn load_available_symbols(&self) -> TradingResult<Vec<String>> {
        crate::trading_info!(LogCategory::Backtest, "🔍 Scanning for symbols with 1H historical data");
        
        let mut available_symbols = Vec::new();
        
        // ✅ PRIMARY METHOD: Directly scan historical directory for 1H data files 
        // Files are stored as SYMBOL_1h_candles.json (e.g., RELIANCE_1h_candles.json)
        let historical_dir = format!("{}/historical", self.data_directory);
        
        if let Ok(entries) = fs::read_dir(&historical_dir) {
            crate::trading_info!(LogCategory::Backtest, "📂 Scanning historical directory: {}", historical_dir);
            
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_file() {
                    if let Some(filename) = path.file_name().and_then(|n| n.to_str()) {
                        if filename.ends_with("_1h_candles.json") {
                            // Extract symbol from filename (RELIANCE_1h_candles.json -> RELIANCE)
                            if let Some(symbol) = filename.strip_suffix("_1h_candles.json") {
                                // Check if this symbol is in our trading tokens
                                if get_symbol_to_token_mapping().contains_key(symbol) {
                                    // Verify the file has valid data
                                    if self.has_valid_1h_data(symbol)? {
                                        available_symbols.push(symbol.to_string());
                                        crate::trading_info!(LogCategory::Backtest, "✅ Found valid 1H data for symbol: {}", symbol);
                                    }
                                } else {
                                    crate::trading_info!(LogCategory::Backtest, "⚠️ Symbol {} has 1H data but not in trading tokens", symbol);
                                }
                            }
                        }
                    }
                }
            }
        } else {
            crate::trading_warn!(LogCategory::Backtest, "⚠️ Could not read historical directory: {}", historical_dir);
        }
        
        available_symbols.sort();
        
        // ⚡ TESTING: Limit to first 10 symbols for performance testing
        if available_symbols.len() > 10 {
            available_symbols.truncate(10);
            crate::trading_info!(LogCategory::Backtest, "⚡ TESTING MODE: Limited to first {} symbols for performance", available_symbols.len());
        }
        
        crate::trading_info!(LogCategory::Backtest, "✅ Found {} symbols with 1H data from {} trading tokens", 
            available_symbols.len(), get_symbol_to_token_mapping().len());
        Ok(available_symbols)
    }

    /// Discover available symbols with historical data (wrapper for load_available_symbols)
    pub fn discover_available_symbols(&self) -> TradingResult<Vec<String>> {
        self.load_available_symbols()
    }

    /// Check if a token has 1H historical data by checking its metadata
    fn token_has_1h_data(&self, token_id: u64) -> TradingResult<bool> {
        let metadata_file = format!("{}/{}_metadata.json", self.data_directory, token_id);
        
        if !Path::new(&metadata_file).exists() {
            return Ok(false);
        }
        
        let content = fs::read_to_string(&metadata_file)?;
        let metadata: serde_json::Value = serde_json::from_str(&content)?;
        
        // Check if 1H data is mentioned in metadata
        let has_1h = metadata["historical_1h_count"]
            .as_u64()
            .map(|count| count > 0)
            .unwrap_or(false);
        
        Ok(has_1h)
    }

    /// Check if a symbol has valid 1H historical data by checking the actual data file
    fn has_valid_1h_data(&self, symbol: &str) -> TradingResult<bool> {
        let file_path = format!("{}/historical/{}_1h_candles.json", self.data_directory, symbol);
        
        if !Path::new(&file_path).exists() {
            return Ok(false);
        }
        
        // Check if file has content
        match fs::read_to_string(&file_path) {
            Ok(content) => {
                if content.trim().is_empty() || content.trim() == "[]" {
                    return Ok(false);
                }
                
                // Try to parse JSON to ensure it's valid
                match serde_json::from_str::<Vec<serde_json::Value>>(&content) {
                    Ok(data) => Ok(!data.is_empty()),
                    Err(_) => Ok(false),
                }
            }
            Err(_) => Ok(false),
        }
    }

    /// Load 1H historical candles for a specific symbol
    pub fn load_1h_candles(&self, symbol: &str, start_date: Option<DateTime<Utc>>, end_date: Option<DateTime<Utc>>) -> TradingResult<Vec<CandleData>> {
        crate::trading_info!(LogCategory::Backtest, "📊 Loading 1H candles for {} ({} to {})", 
            symbol,
            start_date.map(|d| d.format("%Y-%m-%d").to_string()).unwrap_or("beginning".to_string()),
            end_date.map(|d| d.format("%Y-%m-%d").to_string()).unwrap_or("end".to_string())
        );

        // Try different possible file locations for 1H data
        let possible_files = vec![
            format!("{}/historical/{}_1h_candles.json", self.data_directory, symbol),
            format!("{}/{}_1h_candles.json", self.data_directory, symbol),
        ];

        let mut candles = Vec::new();
        
        for file_path in possible_files {
            if Path::new(&file_path).exists() {
                candles = self.load_candles_from_file(&file_path, start_date, end_date)?;
                break;
            }
        }

        if candles.is_empty() {
            crate::trading_warn!(LogCategory::Backtest, "⚠️ No 1H data found for symbol: {}", symbol);
            return Ok(Vec::new());
        }

        crate::trading_info!(LogCategory::Backtest, "✅ Loaded {} 1H candles for {}", candles.len(), symbol);
        Ok(candles)
    }

    /// Load candles from a specific file with date filtering
    fn load_candles_from_file(&self, file_path: &str, start_date: Option<DateTime<Utc>>, end_date: Option<DateTime<Utc>>) -> TradingResult<Vec<CandleData>> {
        let content = fs::read_to_string(file_path)?;
        let raw_candles: Vec<serde_json::Value> = serde_json::from_str(&content)?;
        
        let mut candles = Vec::new();
        
        for candle_data in raw_candles {
            if let Ok(candle) = self.parse_candle_data(&candle_data) {
                // Apply date filtering
                let include_candle = match (start_date, end_date) {
                    (Some(start), Some(end)) => candle.timestamp >= start && candle.timestamp <= end,
                    (Some(start), None) => candle.timestamp >= start,
                    (None, Some(end)) => candle.timestamp <= end,
                    (None, None) => true,
                };
                
                if include_candle {
                    candles.push(candle);
                }
            }
        }
        
        // Sort by timestamp
        candles.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));
        Ok(candles)
    }

    /// Parse candle data from JSON
    fn parse_candle_data(&self, data: &serde_json::Value) -> TradingResult<CandleData> {
        // Handle different timestamp formats
            let timestamp = if let Some(ts_str) = data["timestamp"].as_str() {
                // Try parsing as ISO 8601
                DateTime::parse_from_rfc3339(ts_str)
                    .map(|dt| dt.with_timezone(&Utc))
                    .or_else(|_| {
                        // Try parsing as Unix timestamp
                        ts_str.parse::<i64>()
                            .map(|ts| DateTime::from_timestamp(ts, 0).unwrap_or_else(|| Utc::now()))
                    })
                    .map_err(|_| TradingError::DataError {
                        message: "Invalid timestamp format".to_string(),
                        context: ErrorContext::new("parse_candle_data", "backtest_data_loader"),
                    })?
            } else if let Some(ts_num) = data["timestamp"].as_i64() {
                DateTime::from_timestamp(ts_num, 0).unwrap_or_else(|| Utc::now())
            } else {
                return Err(TradingError::DataError {
                    message: "Invalid timestamp format".to_string(),
                    context: ErrorContext::new("parse_candle_data", "backtest_data_loader"),
                });
            };

        Ok(CandleData {
            timestamp,
            open: data["open"].as_f64().ok_or_else(|| TradingError::DataError {
                message: "Missing open price".to_string(),
                context: ErrorContext::new("parse_candle_data", "backtest_data_loader"),
            })?,
            high: data["high"].as_f64().ok_or_else(|| TradingError::DataError {
                message: "Missing high price".to_string(),
                context: ErrorContext::new("parse_candle_data", "backtest_data_loader"),
            })?,
            low: data["low"].as_f64().ok_or_else(|| TradingError::DataError {
                message: "Missing low price".to_string(),
                context: ErrorContext::new("parse_candle_data", "backtest_data_loader"),
            })?,
            close: data["close"].as_f64().ok_or_else(|| TradingError::DataError {
                message: "Missing close price".to_string(),
                context: ErrorContext::new("parse_candle_data", "backtest_data_loader"),
            })?,
            volume: data["volume"].as_u64().unwrap_or(0),
        })
    }

    // ❌ DUPLICATE METHODS REMOVED ❌
    // All token-symbol mapping now uses centralized symbol_token_sync functions:
    // - get_symbol_for_token(token_id) 
    // - get_token_to_symbol_mapping()
    // This eliminates duplicate HashMap storage and ensures consistency

    /// Load all available 1H data for backtesting
    pub fn load_all_1h_data(&self, start_date: Option<DateTime<Utc>>, end_date: Option<DateTime<Utc>>) -> TradingResult<HashMap<String, Vec<CandleData>>> {
        crate::trading_info!(LogCategory::Backtest, "📊 Loading all 1H data for backtesting");
        
        let symbols = self.load_available_symbols()?;
        let mut all_data = HashMap::new();
        
        for symbol in symbols {
            let candles = self.load_1h_candles(&symbol, start_date, end_date)?;
            if !candles.is_empty() {
                all_data.insert(symbol, candles);
            }
        }
        
        crate::trading_info!(LogCategory::Backtest, "✅ Loaded 1H data for {} symbols", all_data.len());
        Ok(all_data)
    }

    /// Get data statistics for backtesting
    pub fn get_data_stats(&self) -> TradingResult<BacktestDataStats> {
        let symbols = self.load_available_symbols()?;
        let mut total_candles = 0;
        let mut earliest_date = None;
        let mut latest_date = None;
        
        for symbol in &symbols {
            let candles = self.load_1h_candles(symbol, None, None)?;
            total_candles += candles.len();
            
            for candle in candles {
                if earliest_date.is_none() || candle.timestamp < earliest_date.unwrap() {
                    earliest_date = Some(candle.timestamp);
                }
                if latest_date.is_none() || candle.timestamp > latest_date.unwrap() {
                    latest_date = Some(candle.timestamp);
                }
            }
        }
        
        Ok(BacktestDataStats {
            symbols_count: symbols.len(),
            total_candles,
            earliest_date,
            latest_date,
            average_candles_per_symbol: if symbols.is_empty() { 0 } else { total_candles / symbols.len() },
        })
    }
}

#[derive(Debug, Clone)]
pub struct BacktestDataStats {
    pub symbols_count: usize,
    pub total_candles: usize,
    pub earliest_date: Option<DateTime<Utc>>,
    pub latest_date: Option<DateTime<Utc>>,
    pub average_candles_per_symbol: usize,
}

impl BacktestDataStats {
    pub fn print_summary(&self) {
        crate::trading_info!(LogCategory::Backtest, "📊 Backtest Data Summary:");
        crate::trading_info!(LogCategory::Backtest, "  📈 Symbols: {}", self.symbols_count);
        crate::trading_info!(LogCategory::Backtest, "  🕐 Total 1H candles: {}", self.total_candles);
        crate::trading_info!(LogCategory::Backtest, "  📅 Date range: {} to {}", 
            self.earliest_date.map(|d| d.format("%Y-%m-%d").to_string()).unwrap_or("N/A".to_string()),
            self.latest_date.map(|d| d.format("%Y-%m-%d").to_string()).unwrap_or("N/A".to_string())
        );
        crate::trading_info!(LogCategory::Backtest, "  📊 Avg candles per symbol: {}", self.average_candles_per_symbol);
    }
}
