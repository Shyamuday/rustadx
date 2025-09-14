use crate::data_models::{GapAnalysis, InstrumentData};
use crate::enhanced_error::TradingResult;
// use crate::market_calendar::MarketCalendar; // Moved to unused/, use market_utils instead
use chrono::{Utc, DateTime, FixedOffset, Weekday, Duration, Timelike, Datelike};

/// Analyzes data gaps and determines what data needs to be downloaded
pub struct GapAnalyzer;

impl GapAnalyzer {
    /// Detect 1H data gaps intelligently
    pub fn detect_1h_gaps(data: &InstrumentData, last_update_ist: DateTime<FixedOffset>, now_ist: DateTime<FixedOffset>) -> Option<Vec<(DateTime<Utc>, DateTime<Utc>)>> {
        if data.historical_1h_candles.is_empty() {
            return Some(vec![(last_update_ist.with_timezone(&Utc), now_ist.with_timezone(&Utc))]);
        }
        
        let last_candle = data.historical_1h_candles.last().unwrap();
        let last_candle_ist = last_candle.timestamp.with_timezone(&chrono::FixedOffset::east_opt(5 * 3600 + 30 * 60).unwrap());
        
        // Calculate expected next 1H candle time based on actual candle pattern
        let next_expected = Self::calculate_next_1h_candle_dynamic(data, last_candle_ist);
        
        if next_expected < now_ist {
            // There should be more 1H candles
            let gap_start = next_expected.with_timezone(&Utc);
            let gap_end = now_ist.with_timezone(&Utc);
            return Some(vec![(gap_start, gap_end)]);
        }
        
        None
    }
    
    /// Detect 1M data gaps intelligently (only when market is closed)
    pub fn detect_1m_gaps(data: &InstrumentData, _last_update_ist: DateTime<FixedOffset>, now_ist: DateTime<FixedOffset>) -> Option<Vec<(DateTime<Utc>, DateTime<Utc>)>> {
        if data.historical_1m_candles.is_empty() {
            let three_days_ago = now_ist - chrono::Duration::days(3);
            return Some(vec![(three_days_ago.with_timezone(&Utc), now_ist.with_timezone(&Utc))]);
        }
        
        let last_candle = data.historical_1m_candles.last().unwrap();
        let last_candle_ist = last_candle.timestamp.with_timezone(&chrono::FixedOffset::east_opt(5 * 3600 + 30 * 60).unwrap());
        
        // Only check for gaps if market is closed and it's been more than 5 minutes
        let time_diff = now_ist.signed_duration_since(last_candle_ist);
        if time_diff.num_minutes() > 5 {
            let gap_start = last_candle_ist.with_timezone(&Utc);
            let gap_end = now_ist.with_timezone(&Utc);
            return Some(vec![(gap_start, gap_end)]);
        }
        
        None
    }
    
    /// Calculate next 1H candle time dynamically based on actual candle intervals
    pub fn calculate_next_1h_candle_dynamic(data: &InstrumentData, last_candle_ist: DateTime<FixedOffset>) -> DateTime<FixedOffset> {
        let ist_offset = chrono::FixedOffset::east_opt(5 * 3600 + 30 * 60).unwrap();
        
        // If we have at least 2 candles, calculate the actual interval
        if data.historical_1h_candles.len() >= 2 {
            let last_candle = &data.historical_1h_candles[data.historical_1h_candles.len() - 1];
            let prev_candle = &data.historical_1h_candles[data.historical_1h_candles.len() - 2];
            
            let last_ist = last_candle.timestamp.with_timezone(&ist_offset);
            let prev_ist = prev_candle.timestamp.with_timezone(&ist_offset);
            
            // Calculate the actual interval between candles
            let interval = last_ist.signed_duration_since(prev_ist);
            
            // Use the actual interval to predict next candle
            let next_candle = last_ist + interval;
            
            // Ensure it's within market hours
            let market_start = last_candle_ist.date_naive().and_hms_opt(9, 15, 0).unwrap();
            let market_end = last_candle_ist.date_naive().and_hms_opt(15, 30, 0).unwrap();
            
            if next_candle.date_naive() == last_candle_ist.date_naive() {
                // Same day - check if within market hours
                let next_time = next_candle.time();
                if next_time >= market_start.time() && next_time <= market_end.time() {
                    return next_candle;
                }
            }
        }
        
        // Fallback: Use the last candle time + 1 hour, but align to market hours
        let last_hour = last_candle_ist.hour();
        let last_minute = last_candle_ist.minute();
        
        // Calculate next hour based on actual last candle time
        let next_hour = if last_minute >= 15 {
            // If last candle was at or after 15 minutes past hour, next should be next hour
            if last_hour >= 15 {
                // After 3:15 PM, next candle is next trading day at 9:15 AM
                last_candle_ist.date_naive().succ_opt().unwrap().and_hms_opt(9, 15, 0).unwrap()
            } else {
                last_candle_ist.date_naive().and_hms_opt(last_hour + 1, 15, 0).unwrap()
            }
        } else {
            // If last candle was before 15 minutes past hour, next should be same hour at 15 minutes
            last_candle_ist.date_naive().and_hms_opt(last_hour, 15, 0).unwrap()
        };
        
        next_hour.and_local_timezone(ist_offset).unwrap()
    }

    /// Detect gaps in data for a specific instrument
    pub fn detect_gaps(
        instrument_data: Option<&InstrumentData>,
        holidays: &[String],
    ) -> TradingResult<GapAnalysis> {
        let now = Utc::now();
        
        if instrument_data.is_none() {
            // No data at all - need full download
            let start_time = crate::market_utils::MarketUtils::get_last_trading_time(holidays).unwrap_or(now - Duration::days(90));
            return Ok(GapAnalysis {
                missing_1h_periods: vec![(start_time, now)],
                missing_1m_periods: vec![(now - Duration::days(3), now)],
                needs_historical_download: true,
                needs_live_recovery: false,
            });
        }
        
        let data = instrument_data.unwrap();
        
        // Get the actual last data timestamp from candles, not file update time
        let last_data_time = Self::get_last_data_timestamp(data);
        let last_update = last_data_time.unwrap_or(data.last_historical_update);
        
        // Convert to IST for market hours calculation
        let ist_offset = FixedOffset::east_opt(5 * 3600 + 30 * 60).unwrap(); // +05:30
        let now_ist = now.with_timezone(&ist_offset);
        let last_update_ist = last_update.with_timezone(&ist_offset);
        
        let mut missing_1h_periods = Vec::new();
        let mut missing_1m_periods = Vec::new();
        
        // Check if we're currently in trading hours (for 1M data)
        let is_trading_hours = crate::market_utils::MarketUtils::is_trading_hours(now_ist);
        let is_weekend = now_ist.weekday() == Weekday::Sat || now_ist.weekday() == Weekday::Sun;
        let is_holiday = crate::market_utils::MarketUtils::is_nse_holiday(now_ist.date_naive(), holidays);
        
        // 1H Data Gap Detection (always check for historical data download)
        // This allows filling gaps even during non-trading hours (weekends, holidays, etc.)
        if let Some(gap_periods) = Self::detect_1h_gaps(data, last_update_ist, now_ist) {
            missing_1h_periods.extend(gap_periods);
        }
        
        // 1M Data Gap Detection (always check for historical data download)
        // This allows filling gaps even during non-trading hours (weekends, holidays, etc.)
        if let Some(gap_periods) = Self::detect_1m_gaps(data, last_update_ist, now_ist) {
            missing_1m_periods.extend(gap_periods);
        }
        
        Ok(GapAnalysis {
            missing_1h_periods: missing_1h_periods.clone(),
            missing_1m_periods: missing_1m_periods.clone(),
            needs_historical_download: !missing_1h_periods.is_empty(),
            needs_live_recovery: !missing_1m_periods.is_empty(),
        })
    }


    /// Get the actual last data timestamp from candle data, not file update time
    fn get_last_data_timestamp(data: &InstrumentData) -> Option<DateTime<Utc>> {
        let mut last_timestamp = None;
        
        // Check 1H candles for the most recent timestamp
        if let Some(last_1h) = data.historical_1h_candles.last() {
            last_timestamp = Some(last_1h.timestamp);
        }
        
        // Check 1M candles for potentially more recent timestamp
        if let Some(last_1m) = data.historical_1m_candles.last() {
            if last_timestamp.is_none() || last_1m.timestamp > last_timestamp.unwrap() {
                last_timestamp = Some(last_1m.timestamp);
            }
        }
        
        // Check live candles for the most recent timestamp
        if let Some(last_live_1m) = data.live_1m_candles.last() {
            if last_timestamp.is_none() || last_live_1m.timestamp > last_timestamp.unwrap() {
                last_timestamp = Some(last_live_1m.timestamp);
            }
        }
        
        last_timestamp
    }

    /// Check if historical data download is needed
    pub fn needs_historical_download(gap_analysis: &GapAnalysis) -> bool {
        gap_analysis.needs_historical_download
    }

    /// Check if live data recovery is needed
    pub fn needs_live_recovery(gap_analysis: &GapAnalysis) -> bool {
        gap_analysis.needs_live_recovery
    }

    /// Get total number of missing periods
    pub fn get_total_missing_periods(gap_analysis: &GapAnalysis) -> usize {
        gap_analysis.missing_1h_periods.len() + gap_analysis.missing_1m_periods.len()
    }

    /// Check if there are any gaps that need attention
    pub fn has_gaps(gap_analysis: &GapAnalysis) -> bool {
        gap_analysis.needs_historical_download || gap_analysis.needs_live_recovery
    }

    /// Get gap summary for logging
    pub fn get_gap_summary(gap_analysis: &GapAnalysis) -> String {
        format!(
            "Gaps: 1H={}, 1M={}, Historical={}, Live={}",
            gap_analysis.missing_1h_periods.len(),
            gap_analysis.missing_1m_periods.len(),
            gap_analysis.needs_historical_download,
            gap_analysis.needs_live_recovery
        )
    }

    /// Analyze data quality and completeness
    pub fn analyze_data_quality(data: &InstrumentData) -> DataQualityReport {
        let mut issues = Vec::new();
        let mut score: f64 = 100.0;

        // Check data freshnesś
        let now = Utc::now();
        let time_since_historical = now.signed_duration_since(data.last_historical_update);
        let time_since_live = now.signed_duration_since(data.last_live_update);

        if time_since_historical.num_hours() > 24 {
            issues.push("Historical data is more than 24 hours old".to_string());
            score -= 20.0;
        }

        if time_since_live.num_minutes() > 60 {
            issues.push("Live data is more than 1 hour old".to_string());
            score -= 30.0;
        }

        // Check data completeness
        if data.historical_1h_candles.is_empty() {
            issues.push("No historical hourly data".to_string());
            score -= 25.0;
        }

        if data.historical_1m_candles.is_empty() {
            issues.push("No historical minute data".to_string());
            score -= 15.0;
        }

        // Check data consistency
        if data.historical_1h_candles.len() > 0 && data.historical_1m_candles.len() > 0 {
            let hourly_count = data.historical_1h_candles.len();
            let minute_count = data.historical_1m_candles.len();
            
            // Rough check: minute candles should be much more than hourly
            if minute_count < hourly_count * 30 {
                issues.push("Minute data seems incomplete compared to hourly data".to_string());
                score -= 10.0;
            }
        }

        DataQualityReport {
            score: score.max(0.0),
            issues,
            is_healthy: score >= 70.0,
        }
    }

    /// Suggest data download priorities based on gaps
    pub fn suggest_download_priorities(gap_analysis: &GapAnalysis) -> Vec<DownloadPriority> {
        let mut priorities = Vec::new();

        if gap_analysis.needs_historical_download {
            priorities.push(DownloadPriority {
                data_type: "1H Historical".to_string(),
                priority: 1,
                reason: "Critical for strategy execution".to_string(),
                estimated_size: gap_analysis.missing_1h_periods.len(),
            });
        }

        if gap_analysis.needs_live_recovery {
            priorities.push(DownloadPriority {
                data_type: "1M Historical".to_string(),
                priority: 2,
                reason: "Important for detailed analysis".to_string(),
                estimated_size: gap_analysis.missing_1m_periods.len(),
            });
        }

        // Sort by priority
        priorities.sort_by(|a, b| a.priority.cmp(&b.priority));
        priorities
    }
}

/// Data quality analysis report
#[derive(Debug, Clone)]
pub struct DataQualityReport {
    pub score: f64,
    pub issues: Vec<String>,
    pub is_healthy: bool,
}

/// Download priority suggestion
#[derive(Debug, Clone)]
pub struct DownloadPriority {
    pub data_type: String,
    pub priority: u8,
    pub reason: String,
    pub estimated_size: usize,
}

impl DataQualityReport {
    /// Get quality level description
    pub fn get_quality_level(&self) -> &'static str {
        match self.score {
            score if score >= 90.0 => "Excellent",
            score if score >= 80.0 => "Good",
            score if score >= 70.0 => "Fair",
            score if score >= 50.0 => "Poor",
            _ => "Critical",
        }
    }

    /// Get summary for logging
    pub fn get_summary(&self) -> String {
        format!(
            "Data Quality: {} (Score: {:.1}/100) - {} issues",
            self.get_quality_level(),
            self.score,
            self.issues.len()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    #[test]
    fn test_detect_gaps_no_data() {
        let holidays = crate::market_utils::MarketUtils::get_nse_holidays_2024();
        let gap_analysis = GapAnalyzer::detect_gaps(None, &holidays).unwrap();
        
        assert!(gap_analysis.needs_historical_download);
        assert!(!gap_analysis.missing_1h_periods.is_empty());
    }

    #[test]
    fn test_data_quality_analysis() {
        let data = InstrumentData::default();
        let report = GapAnalyzer::analyze_data_quality(&data);
        
        assert!(!report.is_healthy);
        assert!(report.score < 70.0);
    }

    #[test]
    fn test_gap_summary() {
        let gap_analysis = GapAnalysis::new();
        let summary = GapAnalyzer::get_gap_summary(&gap_analysis);
        
        assert!(summary.contains("Gaps:"));
    }
}
