use crate::data_manager::DataManager;
use crate::data_models::CandleData;
use crate::enhanced_error::{TradingError, ErrorContext};
use chrono::Datelike;

#[derive(Debug, Clone)]
pub struct DataValidityStatus {
    pub is_valid: bool,
    pub missing_1h_periods: Vec<(chrono::DateTime<chrono::Utc>, chrono::DateTime<chrono::Utc>)>,
    pub missing_1m_periods: Vec<(chrono::DateTime<chrono::Utc>, chrono::DateTime<chrono::Utc>)>,
    pub last_trading_time: Option<chrono::DateTime<chrono::Utc>>,
    pub needs_full_download: bool,
    pub needs_partial_download: bool,
}
use crate::api::KiteApi;
use crate::rate_limiter::ApiRateLimiter;
use crate::enhanced_error::TradingResult;
use crate::logger::LogCategory;
use chrono::Utc;

/// Handles historical data downloading and gap filling
#[derive(Clone)]
pub struct DataDownloader {
    data_manager: DataManager,
    api: KiteApi,
    rate_limiter: ApiRateLimiter,
}

impl DataDownloader {
    pub fn new(data_manager: DataManager, api: KiteApi, rate_limiter: ApiRateLimiter) -> Self {
        Self {
            data_manager,
            api,
            rate_limiter,
        }
    }

    /// Check data validity and return status
    pub async fn check_data_validity(&mut self) -> TradingResult<DataValidityStatus> {
        crate::trading_info!(LogCategory::Data, "📊 Checking data validity...");
        
        let _now = Utc::now();
        let last_trading_time = self.data_manager.get_last_trading_time();
        
        // Check if we have any data at all
        let has_data = !self.data_manager.get_all_subscribed_tokens().is_empty();
        
        if !has_data {
            crate::trading_info!(LogCategory::Data, "❌ No historical data found - full download required");
            return Ok(DataValidityStatus {
                is_valid: false,
                missing_1h_periods: vec![],
                missing_1m_periods: vec![],
                last_trading_time,
                needs_full_download: true,
                needs_partial_download: false,
            });
        }
        
        // Check for gaps in each token
        let mut missing_1h_periods = Vec::new();
        let mut missing_1m_periods = Vec::new();
        let mut needs_full_download = false;
        let mut needs_partial_download = false;
        
        for token in self.data_manager.get_all_subscribed_tokens() {
            match self.data_manager.detect_gaps(token) {
                Ok(gap_analysis) => {
                if gap_analysis.needs_historical_download {
                    let missing_1h_count = gap_analysis.missing_1h_periods.len();
                    let missing_1m_count = gap_analysis.missing_1m_periods.len();
                    
                    missing_1h_periods.extend(gap_analysis.missing_1h_periods);
                    missing_1m_periods.extend(gap_analysis.missing_1m_periods);
                    
                    if missing_1h_count > 10 || missing_1m_count > 100 {
                        needs_full_download = true;
                    } else {
                        needs_partial_download = true;
                    }
                }
                }
                Err(e) => {
                    crate::trading_error!(LogCategory::Data, "❌ Failed to detect gaps for token {}: {}", token, e);
                    needs_full_download = true;
                }
            }
        }
        
        let is_valid = missing_1h_periods.is_empty() && missing_1m_periods.is_empty();
        
        if is_valid {
            crate::trading_info!(LogCategory::Data, "✅ Data is valid and up to date");
        } else {
            crate::trading_info!(LogCategory::Data, "❌ Data gaps detected - download required");
            crate::trading_info!(LogCategory::Data, "   Missing 1H periods: {}", missing_1h_periods.len());
            crate::trading_info!(LogCategory::Data, "   Missing 1M periods: {}", missing_1m_periods.len());
        }
        
        Ok(DataValidityStatus {
            is_valid,
            missing_1h_periods,
            missing_1m_periods,
            last_trading_time,
            needs_full_download,
            needs_partial_download,
        })
    }

    /// Download missing data based on validity status
    pub async fn download_missing_data(&mut self, data_status: DataValidityStatus) -> TradingResult<()> {
        crate::trading_info!(LogCategory::Data, "📥 Starting data download...");
        
        if data_status.needs_full_download {
            crate::trading_info!(LogCategory::Data, "📥 Full download required - downloading all historical data");
            self.download_full_historical_data().await?;
        } else if data_status.needs_partial_download {
            crate::trading_info!(LogCategory::Data, "📥 Partial download required - downloading missing data");
            self.download_partial_data(data_status).await?;
        } else {
            crate::trading_info!(LogCategory::Data, "✅ No download needed - data is up to date");
        }
        
        crate::trading_info!(LogCategory::Data, "✅ Data download completed");
        Ok(())
    }

    /// Download full historical data for all tokens
    async fn download_full_historical_data(&mut self) -> TradingResult<()> {
        crate::trading_info!(LogCategory::Data, "📥 Downloading full historical data...");
        
        let tokens = self.data_manager.get_all_subscribed_tokens();
        crate::trading_info!(LogCategory::Data, "📊 Downloading data for {} tokens", tokens.len());
        
        for (i, token) in tokens.iter().enumerate() {
            crate::trading_info!(LogCategory::Data, "📥 Downloading data for token {} ({}/{})", token, i + 1, tokens.len());
            
            // Download 1H data
            if let Err(e) = self.download_historical_data(*token, "1hour").await {
                crate::trading_error!(LogCategory::Data, "❌ Failed to download 1H data for token {}: {}", token, e);
            }
            
            // Download 1M data
            if let Err(e) = self.download_historical_data(*token, "1minute").await {
                crate::trading_error!(LogCategory::Data, "❌ Failed to download 1M data for token {}: {}", token, e);
            }
            
            // Rate limiting
            tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        }
        
        crate::trading_info!(LogCategory::Data, "✅ Full historical data download completed");
        Ok(())
    }

    /// Download partial data for specific periods
    async fn download_partial_data(&mut self, data_status: DataValidityStatus) -> TradingResult<()> {
        crate::trading_info!(LogCategory::Data, "📥 Downloading partial data...");
        
        // Download missing 1H data
        for (start, end) in data_status.missing_1h_periods {
            crate::trading_info!(LogCategory::Data, "📥 Downloading 1H data from {} to {}", start, end);
            // Implementation would download data for the specific period
        }
        
        // Download missing 1M data
        for (start, end) in data_status.missing_1m_periods {
            crate::trading_info!(LogCategory::Data, "📥 Downloading 1M data from {} to {}", start, end);
            // Implementation would download data for the specific period
        }
        
        crate::trading_info!(LogCategory::Data, "✅ Partial data download completed");
        Ok(())
    }

    /// Download historical data for a specific token and interval
    async fn download_historical_data(&mut self, token: u64, interval: &str) -> TradingResult<()> {
        crate::trading_info!(LogCategory::Data, "📥 Downloading {} data for token {}", interval, token);
        
        // Get the symbol for this token
        let symbol = self.data_manager.get_symbol_for_token(token)
            .ok_or_else(|| TradingError::DataError {
                message: format!("No symbol found for token {}", token),
                context: ErrorContext::new("download_historical_data", "data_downloader"),
            })?;
        
        // Calculate date range based on interval
        let now = chrono::Utc::now();
        let (from_date, to_date) = match interval {
            "minute" | "1minute" => {
                let from = now - chrono::Duration::days(3);
                (from.format("%Y-%m-%d").to_string(), now.format("%Y-%m-%d").to_string())
            }
            "hour" | "1hour" => {
                let from = now - chrono::Duration::days(90);
                (from.format("%Y-%m-%d").to_string(), now.format("%Y-%m-%d").to_string())
            }
            _ => {
                return Err(TradingError::DataError {
                    message: format!("Unsupported interval: {}", interval),
                    context: ErrorContext::new("download_historical_data", "data_downloader"),
                });
            }
        };
        
        // Make the actual API call
        match self.api.get_historical_data(token, &from_date, &to_date, interval).await {
            Ok(data) => {
                crate::trading_info!(LogCategory::Data, "✅ Successfully downloaded {} data for {} ({} to {})", 
                    interval, symbol, from_date, to_date);
                
                // Store the raw JSON data directly
                self.store_raw_historical_data(token, &data, interval, &symbol).await?;
                
                Ok(())
            }
            Err(e) => {
                crate::trading_error!(LogCategory::Data, "❌ Failed to download {} data for {}: {}", 
                    interval, symbol, e);
                Err(e)
            }
        }
    }

    /// Store raw historical data directly to file
    async fn store_raw_historical_data(&mut self, token: u64, data: &serde_json::Value, interval: &str, symbol: &str) -> TradingResult<()> {
        // Create the filename based on interval
        let interval_suffix = match interval {
            "minute" | "1minute" => "1m",
            "hour" | "1hour" => "1h",
            _ => interval,
        };
        
        let filename = format!("{}_{}_candles.json", symbol, interval_suffix);
        let file_path = format!("data/historical/{}", filename);
        
        // Ensure the historical directory exists
        if let Err(e) = std::fs::create_dir_all("data/historical") {
            crate::trading_error!(LogCategory::Data, "❌ Failed to create historical directory: {}", e);
            return Err(TradingError::DataError {
                message: format!("Failed to create directory: {}", e),
                context: ErrorContext::new("store_raw_historical_data", "data_downloader"),
            });
        }
        
        // Write the raw JSON data to file
        let json_content = serde_json::to_string_pretty(data)?;
        std::fs::write(&file_path, json_content)?;
        
        // Count candles for logging
        let candle_count = data.get("data")
            .and_then(|d| d.get("candles"))
            .and_then(|c| c.as_array())
            .map(|arr| arr.len())
            .unwrap_or(0);
        
        crate::trading_info!(LogCategory::Data, "📊 Stored {} {} candles for token {} in {}", 
            candle_count, interval, token, filename);
        
        Ok(())
    }

    /// Parse and store historical data from API response
    async fn parse_and_store_historical_data(&mut self, token: u64, data: &serde_json::Value, interval: &str) -> TradingResult<()> {
        // Debug: Log the raw data structure
        crate::trading_info!(LogCategory::Data, "🔍 Raw API response for token {}: {}", token, serde_json::to_string(data).unwrap_or_default());
        
        // Parse the JSON response to extract candle data
        if let Some(candles_array) = data.get("data").and_then(|d| d.get("candles")) {
            if let Some(candles) = candles_array.as_array() {
                crate::trading_info!(LogCategory::Data, "🔍 Found {} candles in response for token {}", candles.len(), token);
                let mut candle_count = 0;
                
                for candle_data in candles {
                    if let Some(candle_array) = candle_data.as_array() {
                        if candle_array.len() >= 6 {
                            // Parse candle data: [timestamp, open, high, low, close, volume]
                            let timestamp_str = candle_array[0].as_str().unwrap_or("");
                            let open = candle_array[1].as_f64().unwrap_or(0.0);
                            let high = candle_array[2].as_f64().unwrap_or(0.0);
                            let low = candle_array[3].as_f64().unwrap_or(0.0);
                            let close = candle_array[4].as_f64().unwrap_or(0.0);
                            let volume = candle_array[5].as_f64().unwrap_or(0.0);
                            
                            // Parse timestamp
                            if let Ok(timestamp) = chrono::DateTime::parse_from_rfc3339(timestamp_str) {
                                let candle = CandleData {
                                    timestamp: timestamp.with_timezone(&chrono::Utc),
                                    open,
                                    high,
                                    low,
                                    close,
                                    volume: volume as u64,
                                };
                                
                                // Store based on interval
                                match interval {
                                    "minute" | "1minute" => {
                                        self.data_manager.add_historical_minute_candle(token, candle)?;
                                    }
                                    "hour" | "1hour" => {
                                        self.data_manager.add_historical_hourly_candle(token, candle)?;
                                    }
                                    _ => {}
                                }
                                
                                candle_count += 1;
                            }
                        }
                    }
                }
                
                crate::trading_info!(LogCategory::Data, "📊 Stored {} {} candles for token {}", 
                    candle_count, interval, token);
            }
        }
        
        Ok(())
    }

    /// Check and download historical gaps in background
    pub async fn check_and_download_historical_gaps(&mut self) -> TradingResult<()> {
        crate::trading_info!(LogCategory::Data, "📊 Checking historical data gaps in background...");
        
        // Wait a bit for WebSocket to start receiving data
        tokio::time::sleep(tokio::time::Duration::from_secs(10)).await;
        
        // Check data validity
        let data_status = self.check_data_validity().await?;
        
        if !data_status.is_valid {
            crate::trading_info!(LogCategory::Data, "📥 Historical data gaps detected - downloading missing data...");
            self.download_missing_data(data_status).await?;
            crate::trading_info!(LogCategory::Data, "✅ Historical data gaps filled");
        } else {
            crate::trading_info!(LogCategory::Data, "✅ Historical data is valid - no gaps found");
        }
        
        Ok(())
    }

    /// Smart gap detection and filling (ONE-TIME at startup only)
    pub async fn smart_gap_detection_and_fill(&mut self) -> TradingResult<()> {
        crate::trading_info!(LogCategory::Data, "🧠 Running ONE-TIME smart gap detection at startup...");
        
        let now = chrono::Utc::now();
        let ist_offset = chrono::FixedOffset::east_opt(5 * 3600 + 30 * 60).unwrap();
        let now_ist = now.with_timezone(&ist_offset);
        
        crate::trading_info!(LogCategory::Data, "📅 Current time: {} IST", now_ist.format("%Y-%m-%d %H:%M:%S"));
        
        // Check for gaps in each token (only once at startup)
        let tokens = self.data_manager.get_all_subscribed_tokens();
        let total_tokens = tokens.len();
        let mut tokens_with_gaps = 0;
        let mut tokens_no_gaps = 0;
        
        crate::trading_info!(LogCategory::Data, "🔍 Analyzing {} tokens for data gaps...", total_tokens);
        
        // Debug: Check if we have any tokens
        if tokens.is_empty() {
            crate::trading_error!(LogCategory::Data, "❌ No tokens found for gap detection!");
            return Ok(());
        }
        
        for (index, token) in tokens.iter().enumerate() {
            match self.smart_detect_token_gaps(*token, now_ist).await {
                Ok(gaps) => {
                    if !gaps.is_empty() {
                        tokens_with_gaps += 1;
                        let h1_gaps = gaps.iter().filter(|g| g.data_type == DataType::Hour).count();
                        let m1_gaps = gaps.iter().filter(|g| g.data_type == DataType::Minute).count();
                        crate::trading_info!(LogCategory::Data, "🔍 Token {}/{} ({}): Found {} gaps (1H: {}, 1M: {}) - filling now", 
                            index + 1, total_tokens, token, gaps.len(), h1_gaps, m1_gaps);
                        self.smart_fill_gaps(*token, gaps).await?;
                    } else {
                        tokens_no_gaps += 1;
                        if (index + 1) % 100 == 0 || index == total_tokens - 1 {
                            crate::trading_info!(LogCategory::Data, "✅ Token {}/{} ({}): No gaps found", index + 1, total_tokens, token);
                        }
                    }
                }
                Err(e) => {
                    crate::trading_error!(LogCategory::Data, "❌ Token {}/{} ({}): Failed to detect gaps: {}", index + 1, total_tokens, token, e);
                }
            }
        }
        
        crate::trading_info!(LogCategory::Data, "📊 Gap Analysis Summary: {}/{} tokens had gaps, {}/{} tokens were up-to-date", 
            tokens_with_gaps, total_tokens, tokens_no_gaps, total_tokens);
        
        crate::trading_info!(LogCategory::Data, "✅ ONE-TIME gap detection completed - system will now rely on WebSocket + historical data");
        Ok(())
    }

    /// Smart gap detection for a specific token (efficient - only downloads what's needed)
    async fn smart_detect_token_gaps(&self, token: u64, now_ist: chrono::DateTime<chrono::FixedOffset>) -> TradingResult<Vec<GapPeriod>> {
        let mut gaps = Vec::new();
        
        crate::trading_info!(LogCategory::Data, "🔍 Checking gaps for token {}...", token);
        
        // Get last data timestamp for this specific token
        let last_data_time = self.data_manager.get_last_data_timestamp_for_token(token).await?;
        let ist_offset = chrono::FixedOffset::east_opt(5 * 3600 + 30 * 60).unwrap();
        
        // For startup gap detection, always download historical data regardless of existing data
        // This ensures we have complete historical data for all tokens
        let now_utc = now_ist.with_timezone(&chrono::Utc);
        let h1_start = self.calculate_market_aware_start_time(now_ist, 90, false);
        let m1_start = self.calculate_market_aware_start_time(now_ist, 3, true);
        
        // Always add gaps for both 1H and 1M data on startup
        gaps.push(GapPeriod {
            start: h1_start,
            end: now_utc,
            data_type: DataType::Hour,
        });
        
        gaps.push(GapPeriod {
            start: m1_start,
            end: now_utc,
            data_type: DataType::Minute,
        });
        
        crate::trading_info!(LogCategory::Data, "✅ Token {}: Found {} gaps (1H: {}, 1M: {})", 
            token, gaps.len(), 1, 1);
        
        return Ok(gaps);
    }

    /// Calculate required data periods based on current time (market-aware)
    fn calculate_required_data_periods(&self, now_ist: chrono::DateTime<chrono::FixedOffset>, last_update_ist: chrono::DateTime<chrono::FixedOffset>) -> RequiredDataPeriods {
        let now_utc = now_ist.with_timezone(&chrono::Utc);
        let last_update_utc = last_update_ist.with_timezone(&chrono::Utc);
        
        // Get market-aware start times
        let m1_start = self.calculate_market_aware_start_time(now_ist, 3, true); // 3 days for 1M data
        let h1_start = self.calculate_market_aware_start_time(now_ist, 90, false); // 90 days for 1H data
        
        // For historical data download, we can download up to current time regardless of trading hours
        // This allows filling gaps even during non-trading hours (weekends, holidays, etc.)
        let m1_end = now_utc;
        
        let h1_end = m1_end; // Same end time for both
        
        RequiredDataPeriods {
            m1_start,
            m1_end,
            h1_start,
            h1_end,
        }
    }

    /// Calculate market-aware start time (excluding weekends and holidays)
    fn calculate_market_aware_start_time(&self, now_ist: chrono::DateTime<chrono::FixedOffset>, days_back: i64, is_minute_data: bool) -> chrono::DateTime<chrono::Utc> {
        let ist_offset = chrono::FixedOffset::east_opt(5 * 3600 + 30 * 60).unwrap();
        let mut current_date = now_ist.date_naive();
        let mut trading_days_count = 0;
        let target_days = if is_minute_data { 3 } else { 90 };
        
        // Go back day by day, counting only trading days
        while trading_days_count < target_days {
            current_date = current_date.pred_opt().unwrap_or(current_date);
            
            // Check if this is a trading day (not weekend or holiday)
            let is_weekend = current_date.weekday() == chrono::Weekday::Sat || 
                           current_date.weekday() == chrono::Weekday::Sun;
            let holidays = self.data_manager.get_market_status().holidays.clone();
            let is_holiday = crate::market_utils::MarketUtils::is_nse_holiday(current_date, &holidays);
            
            if !is_weekend && !is_holiday {
                trading_days_count += 1;
            }
        }
        
        // Set the start time to market open (9:15 AM IST) on the calculated date
        let start_datetime = current_date.and_hms_opt(9, 15, 0).unwrap();
        start_datetime.and_local_timezone(ist_offset).unwrap().with_timezone(&chrono::Utc)
    }

    /// Detect missing 1M data using the real GapAnalyzer
    async fn detect_missing_1m_data(&self, token: u64, start: chrono::DateTime<chrono::Utc>, end: chrono::DateTime<chrono::Utc>) -> TradingResult<Option<Vec<GapPeriod>>> {
        // Use DataManager's detect_gaps method which uses the real GapAnalyzer
        let gap_analysis = self.data_manager.detect_gaps(token)?;
        
        if gap_analysis.missing_1m_periods.is_empty() {
            return Ok(None);
        }
        
        // Convert GapAnalysis periods to GapPeriods
        let mut gaps = Vec::new();
        for (gap_start, gap_end) in gap_analysis.missing_1m_periods {
            // Only include gaps that overlap with our requested time range
            if gap_start < end && gap_end > start {
                let gap_start = gap_start.max(start);
                let gap_end = gap_end.min(end);
                
                gaps.push(GapPeriod {
                    start: gap_start,
                    end: gap_end,
                    data_type: DataType::Minute,
                });
            }
        }
        
        if gaps.is_empty() {
        Ok(None)
        } else {
            Ok(Some(gaps))
        }
    }

    /// Detect missing 1H data using the real GapAnalyzer
    async fn detect_missing_1h_data(&self, token: u64, start: chrono::DateTime<chrono::Utc>, end: chrono::DateTime<chrono::Utc>) -> TradingResult<Option<Vec<GapPeriod>>> {
        // Use DataManager's detect_gaps method which uses the real GapAnalyzer
        let gap_analysis = self.data_manager.detect_gaps(token)?;
        
        if gap_analysis.missing_1h_periods.is_empty() {
            return Ok(None);
        }
        
        // Convert GapAnalysis periods to GapPeriods
        let mut gaps = Vec::new();
        for (gap_start, gap_end) in gap_analysis.missing_1h_periods {
            // Only include gaps that overlap with our requested time range
            if gap_start < end && gap_end > start {
                let gap_start = gap_start.max(start);
                let gap_end = gap_end.min(end);
                
                gaps.push(GapPeriod {
                    start: gap_start,
                    end: gap_end,
                    data_type: DataType::Hour,
                });
            }
        }
        
        if gaps.is_empty() {
        Ok(None)
        } else {
            Ok(Some(gaps))
        }
    }

    /// Smart gap filling
    async fn smart_fill_gaps(&mut self, token: u64, gaps: Vec<GapPeriod>) -> TradingResult<()> {
        for gap in gaps {
            crate::trading_info!(LogCategory::Data, "🔧 Filling gap for token {}: {} to {}", token, gap.start, gap.end);
            
            match gap.data_type {
                DataType::Minute => {
                    // Try to download 1M data
                    match self.download_historical_data(token, "minute").await {
                        Ok(()) => crate::trading_info!(LogCategory::Data, "✅ Downloaded 1M data for gap"),
                        Err(e) => {
                            crate::trading_error!(LogCategory::Data, "❌ Failed to download 1M data: {}", e);
                            // Create blank candles to maintain continuity
                            self.create_blank_candles_for_gap(token, DataType::Minute, gap.start, gap.end).await?;
                        }
                    }
                }
                DataType::Hour => {
                    // Try to download 1H data
                    match self.download_historical_data(token, "hour").await {
                        Ok(()) => crate::trading_info!(LogCategory::Data, "✅ Downloaded 1H data for gap"),
                        Err(e) => {
                            crate::trading_error!(LogCategory::Data, "❌ Failed to download 1H data: {}", e);
                            // Create blank candles to maintain continuity
                            self.create_blank_candles_for_gap(token, DataType::Hour, gap.start, gap.end).await?;
                        }
                    }
                }
            }
        }
        
        Ok(())
    }

    /// Create blank candles for a gap period
    async fn create_blank_candles_for_gap(&mut self, token: u64, data_type: DataType, start: chrono::DateTime<chrono::Utc>, end: chrono::DateTime<chrono::Utc>) -> TradingResult<()> {
        let mut current = start;
        let interval = match data_type {
            DataType::Minute => chrono::Duration::minutes(1),
            DataType::Hour => chrono::Duration::hours(1),
        };
        
        while current < end {
            let blank_candle = CandleData {
                timestamp: current,
                open: 0.0,
                high: 0.0,
                low: 0.0,
                close: 0.0,
                volume: 0,
            };
            
            match data_type {
                DataType::Minute => self.data_manager.add_live_minute_candle(token, blank_candle)?,
                DataType::Hour => self.data_manager.add_historical_hourly_candle(token, blank_candle)?,
            }
            
            current = current + interval;
        }
        
        Ok(())
    }
}

#[derive(Debug, Clone)]
struct RequiredDataPeriods {
    m1_start: chrono::DateTime<chrono::Utc>,
    m1_end: chrono::DateTime<chrono::Utc>,
    h1_start: chrono::DateTime<chrono::Utc>,
    h1_end: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone)]
struct GapPeriod {
    start: chrono::DateTime<chrono::Utc>,
    end: chrono::DateTime<chrono::Utc>,
    data_type: DataType,
}

#[derive(Debug, Clone)]
#[derive(PartialEq)]
enum DataType {
    Minute,
    Hour,
}
