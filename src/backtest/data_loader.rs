use crate::enhanced_error::{TradingError, TradingResult};
use crate::logger::LogCategory;
use crate::symbol_token_sync::get_symbol_to_token_mapping;
use crate::data_models::CandleData;
use super::models::BacktestConfig;
use chrono::{DateTime, Utc};
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use rayon::prelude::*;

/// Professional data loader for backtesting
#[derive(Clone)]
pub struct DataLoader {
    data_directory: String,
    cache: HashMap<String, Vec<CandleData>>,
}

impl DataLoader {
    pub fn new(data_directory: &str) -> Self {
        Self {
            data_directory: data_directory.to_string(),
            cache: HashMap::new(),
        }
    }

    /// Discover all available symbols with historical data
    pub fn discover_symbols(&self) -> TradingResult<Vec<String>> {
        crate::trading_info!(LogCategory::Backtest, "🔍 Discovering symbols with historical data...");
        
        let historical_dir = format!("{}/historical", self.data_directory);
        let mut symbols = Vec::new();
        
        if let Ok(entries) = fs::read_dir(&historical_dir) {
            for entry in entries.flatten() {
                if let Some(filename) = entry.file_name().to_str() {
                    if filename.ends_with("_1h_candles.json") {
                        if let Some(symbol) = filename.strip_suffix("_1h_candles.json") {
                            // Verify symbol is in trading tokens
                            if get_symbol_to_token_mapping().contains_key(symbol) {
                                symbols.push(symbol.to_string());
                            }
                        }
                    }
                }
            }
        }
        
        symbols.sort();
        crate::trading_info!(LogCategory::Backtest, "✅ Discovered {} symbols with historical data", symbols.len());
        
        Ok(symbols)
    }

    /// Load historical data for specified symbols with date filtering
    pub fn load_data(&mut self, config: &BacktestConfig) -> TradingResult<HashMap<String, Vec<CandleData>>> {
        crate::trading_info!(LogCategory::Backtest, "📊 Loading historical data for {} symbols...", config.symbols.len());
        
        let symbols = if config.symbols.is_empty() {
            // Auto-discover symbols if none specified
            self.discover_symbols()?
        } else {
            config.symbols.clone()
        };

        // Parallel loading of symbol data
        let data_results: Result<Vec<_>, TradingError> = symbols
            .par_iter()
            .map(|symbol| {
                let candles = self.load_symbol_data(symbol, config.start_date, config.end_date)?;
                Ok((symbol.clone(), candles))
            })
            .collect();

        let data_pairs = data_results?;
        let mut data_map = HashMap::new();
        
        for (symbol, candles) in data_pairs {
            crate::trading_info!(LogCategory::Backtest, "✅ Loaded {} candles for {}", candles.len(), symbol);
            data_map.insert(symbol, candles);
        }
        
        crate::trading_info!(LogCategory::Backtest, "🎯 Total data loaded for {} symbols", data_map.len());
        Ok(data_map)
    }

    /// Load data for a single symbol with date filtering
    pub fn load_symbol_data(&self, symbol: &str, start_date: DateTime<Utc>, end_date: DateTime<Utc>) -> TradingResult<Vec<CandleData>> {
        let file_path = format!("{}/historical/{}_1h_candles.json", self.data_directory, symbol);
        
        if !Path::new(&file_path).exists() {
            return Err(TradingError::DataError {
                message: format!("No data file found for symbol: {}", symbol),
                context: crate::enhanced_error::ErrorContext::new("load_symbol_data", "data_loader"),
            });
        }
        
        let content = fs::read_to_string(&file_path)
            .map_err(|e| TradingError::DataError {
                message: format!("Failed to read data file for {}: {}", symbol, e),
                context: crate::enhanced_error::ErrorContext::new("load_symbol_data", "data_loader"),
            })?;
        
        let mut candles: Vec<CandleData> = serde_json::from_str(&content)
            .map_err(|e| TradingError::DataError {
                message: format!("Failed to parse data for {}: {}", symbol, e),
                context: crate::enhanced_error::ErrorContext::new("load_symbol_data", "data_loader"),
            })?;
        
        // Filter by date range
        candles.retain(|candle| candle.timestamp >= start_date && candle.timestamp <= end_date);
        
        // Sort by timestamp to ensure chronological order
        candles.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));
        
        Ok(candles)
    }

    /// Get the next candle for a symbol at a specific time
    pub fn get_candle_at_time<'a>(&self, _symbol: &str, candles: &'a [CandleData], target_time: DateTime<Utc>) -> Option<&'a CandleData> {
        candles.iter().find(|candle| candle.timestamp >= target_time)
    }

    /// Convert CandleData to Simple ADX Strategy's MarketData
    pub fn to_market_data(symbol: &str, candle: &CandleData) -> crate::simple_adx_strategy::MarketData {
        crate::simple_adx_strategy::MarketData {
            high: candle.high,
            low: candle.low,
            close: candle.close,
            volume: candle.volume as f64,
            timestamp: candle.timestamp.timestamp() as u64 * 1000,
        }
    }

    /// Validate data quality for backtesting
    pub fn validate_data(&self, data: &HashMap<String, Vec<CandleData>>) -> TradingResult<()> {
        crate::trading_info!(LogCategory::Backtest, "🔍 Validating data quality...");
        
        for (symbol, candles) in data {
            if candles.is_empty() {
                crate::trading_warn!(LogCategory::Backtest, "⚠️ No data for symbol: {}", symbol);
                continue;
            }
            
            // Check for data gaps (more than 2 hours between candles)
            let mut gap_count = 0;
            for window in candles.windows(2) {
                let time_diff = window[1].timestamp - window[0].timestamp;
                if time_diff.num_hours() > 2 {
                    gap_count += 1;
                }
            }
            
            if gap_count > 0 {
                crate::trading_warn!(LogCategory::Backtest, "⚠️ Found {} data gaps in {}", gap_count, symbol);
            }
            
            // Check for invalid prices
            let invalid_count = candles.iter()
                .filter(|c| c.open <= 0.0 || c.high <= 0.0 || c.low <= 0.0 || c.close <= 0.0)
                .count();
            
            if invalid_count > 0 {
                crate::trading_warn!(LogCategory::Backtest, "⚠️ Found {} invalid price candles in {}", invalid_count, symbol);
            }
        }
        
        crate::trading_info!(LogCategory::Backtest, "✅ Data validation completed");
        Ok(())
    }

    /// Get data statistics
    pub fn get_data_stats(&self, data: &HashMap<String, Vec<CandleData>>) -> DataStats {
        let total_candles: usize = data.values().map(|candles| candles.len()).sum();
        let symbol_count = data.len();
        
        let date_ranges: Vec<_> = data.values()
            .filter_map(|candles| {
                if candles.is_empty() {
                    None
                } else {
                    Some((candles.first().unwrap().timestamp, candles.last().unwrap().timestamp))
                }
            })
            .collect();
        
        let (earliest_date, latest_date) = if date_ranges.is_empty() {
            (Utc::now(), Utc::now())
        } else {
            let earliest = date_ranges.iter().map(|(start, _)| *start).min().unwrap();
            let latest = date_ranges.iter().map(|(_, end)| *end).max().unwrap();
            (earliest, latest)
        };
        
        DataStats {
            symbol_count,
            total_candles,
            earliest_date,
            latest_date,
            duration_days: (latest_date - earliest_date).num_days(),
        }
    }
}

#[derive(Debug)]
pub struct DataStats {
    pub symbol_count: usize,
    pub total_candles: usize,
    pub earliest_date: DateTime<Utc>,
    pub latest_date: DateTime<Utc>,
    pub duration_days: i64,
}

impl DataStats {
    pub fn print_summary(&self) {
        crate::trading_info!(LogCategory::Backtest, "📊 Data Summary:");
        crate::trading_info!(LogCategory::Backtest, "   • Symbols: {}", self.symbol_count);
        crate::trading_info!(LogCategory::Backtest, "   • Total Candles: {}", self.total_candles);
        crate::trading_info!(LogCategory::Backtest, "   • Date Range: {} to {}", 
                          self.earliest_date.format("%Y-%m-%d"), 
                          self.latest_date.format("%Y-%m-%d"));
        crate::trading_info!(LogCategory::Backtest, "   • Duration: {} days", self.duration_days);
    }
}
