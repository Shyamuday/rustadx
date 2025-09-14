/// Core utilities module - consolidating common functionality
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::collections::HashMap;
use chrono::{DateTime, Utc, Timelike};
use crate::data_models::CandleData;
use ta::Next; // Import the Next trait for technical analysis

/// ==================== TOKEN MANAGEMENT ====================

/// Single source of truth for token structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradableToken {
    pub symbol: String,
    pub token: u32,
    pub price: f64,
    pub name: String,
}

/// Token utilities - centralized token operations
pub struct TokenUtils;

impl TokenUtils {
    /// Load tokens from JSON file
    pub fn load_tokens_from_file(file_path: &str) -> Result<Vec<TradableToken>> {
        let file = File::open(file_path)?;
        let tokens: Vec<TradableToken> = serde_json::from_reader(file)?;
        Ok(tokens)
    }

    /// Create token mapping (token_id -> symbol)
    pub fn create_token_mapping(tokens: &[TradableToken]) -> HashMap<u64, String> {
        tokens.iter()
            .map(|token| (token.token as u64, token.symbol.clone()))
            .collect()
    }

    /// Create reverse mapping (symbol -> token_id)
    pub fn create_symbol_mapping(tokens: &[TradableToken]) -> HashMap<String, u64> {
        tokens.iter()
            .map(|token| (token.symbol.clone(), token.token as u64))
            .collect()
    }

    /// Filter tokens by price range
    pub fn filter_by_price_range(tokens: &[TradableToken], min_price: f64, max_price: f64) -> Vec<TradableToken> {
        tokens.iter()
            .filter(|token| token.price >= min_price && token.price <= max_price)
            .cloned()
            .collect()
    }
}

/// ==================== MATHEMATICAL CALCULATIONS ====================
/// Using professional `ta` library for accurate technical analysis

use ta::{indicators::*, DataItem};

/// Mathematical utilities - using professional TA library
pub struct MathUtils;

impl MathUtils {
    /// Simple Moving Average using ta library
    pub fn calculate_sma(values: &[f64], period: usize) -> Result<f64> {
        if values.len() < period {
            return Err(anyhow::anyhow!("Not enough data for SMA calculation: need {} values, got {}", period, values.len()));
        }

        let mut sma = SimpleMovingAverage::new(period)?;
        let mut result = 0.0;
        
        for &value in values {
            result = sma.next(value);
        }
        
        Ok(result)
    }

    /// Relative Strength Index using ta library
    pub fn calculate_rsi(prices: &[f64], period: usize) -> Result<f64> {
        if prices.len() < period + 1 {
            return Err(anyhow::anyhow!("Not enough data for RSI calculation: need {} values, got {}", period + 1, prices.len()));
        }

        let mut rsi = RelativeStrengthIndex::new(period)?;
        let mut result = 0.0;
        
        for &price in prices {
            result = rsi.next(price);
        }
        
        Ok(result)
    }

    /// Average True Range using ta library with CandleData
    pub fn calculate_atr(candles: &[CandleData], period: usize) -> Result<f64> {
        if candles.len() < period {
            return Err(anyhow::anyhow!("Not enough data for ATR calculation: need {} candles, got {}", period, candles.len()));
        }

        let mut atr = AverageTrueRange::new(period)?;
        let mut result = 0.0;
        
        for candle in candles {
            let data_item = DataItem::builder()
                .high(candle.high)
                .low(candle.low)
                .close(candle.close)
                .volume(candle.volume as f64)
                .build()?;
            result = atr.next(&data_item);
        }
        
        Ok(result)
    }

    /// Standard Deviation using ta library
    pub fn calculate_std_dev(values: &[f64], period: usize) -> Result<f64> {
        if values.len() < period {
            return Err(anyhow::anyhow!("Not enough data for Standard Deviation: need {} values, got {}", period, values.len()));
        }

        let mut std_dev = StandardDeviation::new(period)?;
        let mut result = 0.0;
        
        for &value in values {
            result = std_dev.next(value);
        }
        
        Ok(result)
    }

    /// Bollinger Bands using ta library
    pub fn calculate_bollinger_bands(prices: &[f64], period: usize, std_dev_multiplier: f64) -> Result<(f64, f64, f64)> {
        if prices.len() < period {
            return Err(anyhow::anyhow!("Not enough data for Bollinger Bands: need {} values, got {}", period, prices.len()));
        }

        let mut bb = BollingerBands::new(period, std_dev_multiplier)?;
        let mut result = (0.0, 0.0, 0.0);
        
        for &price in prices {
            let bb_result = bb.next(price);
            result = (bb_result.upper, bb_result.average, bb_result.lower);
        }
        
        Ok(result)
    }

    /// Exponential Moving Average using ta library
    pub fn calculate_ema(values: &[f64], period: usize) -> Result<f64> {
        if values.len() < period {
            return Err(anyhow::anyhow!("Not enough data for EMA calculation: need {} values, got {}", period, values.len()));
        }

        let mut ema = ExponentialMovingAverage::new(period)?;
        let mut result = 0.0;
        
        for &value in values {
            result = ema.next(value);
        }
        
        Ok(result)
    }

    /// MACD using ta library
    pub fn calculate_macd(prices: &[f64], fast_period: usize, slow_period: usize, signal_period: usize) -> Result<(f64, f64, f64)> {
        if prices.len() < slow_period.max(signal_period) {
            return Err(anyhow::anyhow!("Not enough data for MACD calculation"));
        }

        let mut macd = MovingAverageConvergenceDivergence::new(fast_period, slow_period, signal_period)?;
        let mut result = (0.0, 0.0, 0.0);
        
        for &price in prices {
            let macd_result = macd.next(price);
            result = (macd_result.macd, macd_result.signal, macd_result.histogram);
        }
        
        Ok(result)
    }

    /// Stochastic Oscillator using ta library
    pub fn calculate_stochastic(candles: &[CandleData], k_period: usize, d_period: usize) -> Result<(f64, f64)> {
        if candles.len() < k_period.max(d_period) {
            return Err(anyhow::anyhow!("Not enough data for Stochastic calculation"));
        }

        let mut stochastic = SlowStochastic::new(k_period, d_period)?;
        let mut result = (0.0, 0.0);
        
        for candle in candles {
            let data_item = DataItem::builder()
                .high(candle.high)
                .low(candle.low)
                .close(candle.close)
                .volume(candle.volume as f64)
                .build()?;
            let stoch_result = stochastic.next(&data_item);
            // The stochastic result is a single f64 representing %K
            // For a proper implementation, we'd need to maintain separate %K and %D calculations
            result = (stoch_result, 0.0); // For now, just return %K and 0 for %D
        }
        
        Ok(result)
    }

    // === TIMESTAMP UTILITIES ===
    // These functions were moved from timestamp_utils.rs

    /// Normalize timestamp to trading time format
    /// This ensures both historical and live data use the same timestamp format
    pub fn normalize_to_trading_time(timestamp: DateTime<Utc>) -> DateTime<Utc> {
        // Check if this looks like a settlement timestamp (15:45 UTC pattern)
        if timestamp.hour() == 15 && timestamp.minute() == 45 {
            // This is a settlement timestamp, convert to trading time
            Self::settlement_to_trading_time(timestamp)
        } else {
            // This is already trading time or real-time, keep as is
            timestamp
        }
    }

    /// Convert settlement timestamp to trading time
    fn settlement_to_trading_time(settlement_timestamp: DateTime<Utc>) -> DateTime<Utc> {
        // Settlement time 15:45 UTC corresponds to 3:45 UTC for trading
        settlement_timestamp
            .with_hour(3)
            .and_then(|t| t.with_minute(45))
            .and_then(|t| t.with_second(0))
            .and_then(|t| t.with_nanosecond(0))
            .unwrap_or(settlement_timestamp)
    }
}

/// ==================== CANDLE OPERATIONS ====================

/// Candle utilities - single place for all candle operations
pub struct CandleUtils;

impl CandleUtils {
    /// Create a blank candle with given timestamp
    pub fn create_blank_candle(timestamp: DateTime<Utc>) -> CandleData {
        CandleData {
            timestamp,
            open: 0.0,
            high: 0.0,
            low: 0.0,
            close: 0.0,
            volume: 0,
        }
    }

    /// Aggregate minute candles into hourly candle
    pub fn aggregate_to_hourly(minute_candles: &[CandleData]) -> Option<CandleData> {
        if minute_candles.is_empty() {
            return None;
        }

        let open = minute_candles.first().unwrap().open;
        let close = minute_candles.last().unwrap().close;
        let high = minute_candles.iter().map(|c| c.high).fold(0.0, f64::max);
        let low = minute_candles.iter().map(|c| c.low).fold(f64::INFINITY, f64::min);
        let volume = minute_candles.iter().map(|c| c.volume).sum();
        let timestamp = minute_candles.first().unwrap().timestamp;

        Some(CandleData {
            timestamp,
            open,
            high,
            low,
            close,
            volume,
        })
    }

    /// Validate candle data
    pub fn validate_candle(candle: &CandleData) -> bool {
        candle.high >= candle.open.max(candle.close) &&
        candle.low <= candle.open.min(candle.close) &&
        candle.volume >= 0
    }

    /// Calculate candle change percentage
    pub fn calculate_change_percentage(candle: &CandleData) -> f64 {
        if candle.open == 0.0 {
            return 0.0;
        }
        ((candle.close - candle.open) / candle.open) * 100.0
    }

    /// Check if candle is bullish
    pub fn is_bullish(candle: &CandleData) -> bool {
        candle.close > candle.open
    }

    /// Check if candle is bearish
    pub fn is_bearish(candle: &CandleData) -> bool {
        candle.close < candle.open
    }
}

/// ==================== FILE OPERATIONS ====================

/// File utilities - centralized file operations
pub struct FileUtils;

impl FileUtils {
    /// Load JSON from file with error handling
    pub fn load_json<T: for<'de> Deserialize<'de>>(file_path: &str) -> Result<T> {
        let file = File::open(file_path)
            .map_err(|e| anyhow::anyhow!("Failed to open file {}: {}", file_path, e))?;
        
        serde_json::from_reader(file)
            .map_err(|e| anyhow::anyhow!("Failed to parse JSON from {}: {}", file_path, e))
    }

    /// Save JSON to file with error handling
    pub fn save_json<T: Serialize>(data: &T, file_path: &str) -> Result<()> {
        let json_string = serde_json::to_string_pretty(data)
            .map_err(|e| anyhow::anyhow!("Failed to serialize data: {}", e))?;
        
        std::fs::write(file_path, json_string)
            .map_err(|e| anyhow::anyhow!("Failed to write file {}: {}", file_path, e))?;
        
        Ok(())
    }

    /// Check if file exists
    pub fn file_exists(file_path: &str) -> bool {
        std::path::Path::new(file_path).exists()
    }

    /// Get file size
    pub fn get_file_size(file_path: &str) -> Result<u64> {
        let metadata = std::fs::metadata(file_path)?;
        Ok(metadata.len())
    }
}

/// ==================== VALIDATION UTILITIES ====================

/// Validation utilities
pub struct ValidationUtils;

impl ValidationUtils {
    /// Validate token ID
    pub fn is_valid_token(token: u32) -> bool {
        token > 0 && token < 100_000_000 // Reasonable range for NSE tokens
    }

    /// Validate price
    pub fn is_valid_price(price: f64) -> bool {
        price > 0.0 && price < 1_000_000.0 && price.is_finite()
    }

    /// Validate symbol
    pub fn is_valid_symbol(symbol: &str) -> bool {
        !symbol.is_empty() && 
        symbol.len() <= 20 && 
        symbol.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '&')
    }

    /// Validate timestamp
    pub fn is_valid_timestamp(timestamp: DateTime<Utc>) -> bool {
        let now = Utc::now();
        let min_date = DateTime::parse_from_rfc3339("2020-01-01T00:00:00Z").unwrap().with_timezone(&Utc);
        
        timestamp >= min_date && timestamp <= now
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_math_utils_sma() {
        let values = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let sma = MathUtils::calculate_sma(&values, 3).unwrap();
        // Using ta library, the result will be calculated correctly
        assert!(sma > 0.0);
    }

    #[test]
    fn test_candle_utils() {
        let candle = CandleData {
            timestamp: Utc::now(),
            open: 100.0,
            high: 105.0,
            low: 99.0,
            close: 103.0,
            volume: 1000,
        };

        assert!(CandleUtils::validate_candle(&candle));
        assert!(CandleUtils::is_bullish(&candle));
        assert!(!CandleUtils::is_bearish(&candle));
        assert_eq!(CandleUtils::calculate_change_percentage(&candle), 3.0);
    }

    #[test]
    fn test_validation_utils() {
        assert!(ValidationUtils::is_valid_token(12345));
        assert!(!ValidationUtils::is_valid_token(0));
        assert!(ValidationUtils::is_valid_price(100.50));
        assert!(!ValidationUtils::is_valid_price(-10.0));
        assert!(ValidationUtils::is_valid_symbol("RELIANCE"));
        assert!(!ValidationUtils::is_valid_symbol(""));
    }
}
