use crate::logger::LogCategory;
use std::collections::HashMap;
use chrono::Utc;
use serde::{Serialize, Deserialize};
// Enhanced ADX Strategy with Dynamic Parameters based on comprehensive analysis

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketData {
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: f64,
    pub timestamp: u64,
}

#[derive(Debug, Clone)]
pub struct SimpleADXStrategy {
    pub name: String,
    pub description: String,
    
    // Strategy instances per symbol
    strategy_instances: HashMap<String, SingleSymbolADX>,
    
    // Trading tokens configuration
    pub trading_tokens: HashMap<String, u64>, // symbol -> instrument_token
    active_symbols: Vec<String>,
    
    // Enhanced Configuration with Dynamic Parameters
    adx_period: usize,
    adx_threshold: f64,
    strong_trend_threshold: f64,  // ADX > 50
    good_trend_threshold: f64,    // ADX 25-50
    
    // Risk Management
    max_position_size: f64,       // Maximum % of capital per trade
    max_daily_trades: u32,        // Risk control
    
    // Performance tracking
    total_trades: u32,
    winning_trades: u32,
    total_pnl: f64,
    daily_trade_count: u32,
    last_reset_date: String,
}

impl SimpleADXStrategy {
    pub fn new() -> Self {
        Self {
            name: "enhanced_adx_1h".to_string(),
            description: "Enhanced ADX strategy with dynamic parameters based on trend strength analysis".to_string(),
            strategy_instances: HashMap::new(),
            trading_tokens: HashMap::new(),
            active_symbols: Vec::new(),
            
            // Enhanced ADX Configuration
            adx_period: 14,
            adx_threshold: 25.0,           // Minimum ADX for trading
            strong_trend_threshold: 50.0,  // Strong trend threshold
            good_trend_threshold: 25.0,    // Good trend threshold
            
            // Risk Management (based on analysis)
            max_position_size: 0.15,       // 15% max per trade
            max_daily_trades: 10,          // Risk control
            
            // Performance tracking
            total_trades: 0,
            winning_trades: 0,
            total_pnl: 0.0,
            daily_trade_count: 0,
            last_reset_date: Utc::now().format("%Y-%m-%d").to_string(),
        }
    }
    
    pub fn initialize_with_tokens(&mut self, tokens: HashMap<String, u64>) {
        self.trading_tokens = tokens;
        self.active_symbols = self.trading_tokens.keys().cloned().collect();
        crate::trading_info!(LogCategory::Strategy, "🚀 Initialized Simple ADX strategy with {} trading symbols", self.active_symbols.len());
    }
    
    pub fn get_active_symbols(&self) -> &[String] {
        &self.active_symbols
    }
    
    pub fn is_symbol_tradable(&self, symbol: &str) -> bool {
        self.active_symbols.contains(&symbol.to_string())
    }
    
    pub fn get_instrument_token(&self, symbol: &str) -> Option<u64> {
        self.trading_tokens.get(symbol).copied()
    }
    
    pub fn add_market_data(&mut self, symbol: &str, data: MarketData) {
        let strategy = self.strategy_instances
            .entry(symbol.to_string())
            .or_insert_with(|| SingleSymbolADX::new(symbol, self.adx_period, self.adx_threshold));
        
        strategy.add_market_data(data);
    }
    
    pub fn generate_all_signals(&mut self) -> Vec<TradingSignal> {
        let mut all_signals = Vec::new();
        
        for (_symbol, strategy) in &mut self.strategy_instances {
            if strategy.is_ready() {
                let signals = strategy.generate_signals();
                for signal in signals {
                    all_signals.push(signal);
                }
            }
        }
        
        all_signals
    }
    
    pub fn generate_signals(&mut self, symbol: &str) -> Vec<TradingSignal> {
        if let Some(strategy) = self.strategy_instances.get_mut(symbol) {
            if strategy.is_ready() {
                return strategy.generate_signals();
            }
        }
        Vec::new()
    }

    /// 🚀 PARALLEL: Generate signals without mutable state (for parallel processing)
    pub fn generate_signals_parallel(&self, market_data: &MarketData, symbol: &str) -> Result<Vec<TradingSignal>, crate::enhanced_error::TradingError> {
        if let Some(strategy) = self.strategy_instances.get(symbol) {
            if strategy.is_ready() {
                // Create a temporary clone for parallel processing
                let mut temp_strategy = strategy.clone();
                temp_strategy.add_market_data(market_data.clone());
                return Ok(temp_strategy.generate_signals());
            }
        }
        Ok(Vec::new())
    }
    
    pub fn get_system_status(&self) -> SystemStatus {
        let mut total_strategies = 0;
        let mut ready_strategies = 0;
        
        for strategy in self.strategy_instances.values() {
            total_strategies += 1;
            if strategy.is_ready() {
                ready_strategies += 1;
            }
        }
        
        let memory_usage = total_strategies as f64 * 0.01; // ~10KB per strategy
        
        SystemStatus {
            total_symbols: self.strategy_instances.len(),
            total_strategies,
            memory_usage,
            ready_strategies,
        }
    }
    
    pub fn cleanup(&mut self) {
        self.strategy_instances.retain(|_, strategy| strategy.has_recent_activity());
    }
    
    /// Enhanced signal generation with dynamic parameters
    pub fn generate_enhanced_signals(&mut self, symbol: &str) -> Vec<TradingSignal> {
        if let Some(strategy) = self.strategy_instances.get_mut(symbol) {
            if strategy.is_ready() {
                return strategy.generate_enhanced_signals(
                    self.strong_trend_threshold,
                    self.good_trend_threshold,
                    self.max_position_size,
                    self.max_daily_trades,
                );
            }
        }
        Vec::new()
    }
    
    /// Classify trend strength based on ADX value
    fn classify_trend_strength(&self, adx: f64) -> String {
        if adx >= self.strong_trend_threshold {
            "Strong".to_string()
        } else if adx >= self.good_trend_threshold {
            "Good".to_string()
        } else {
            "Weak".to_string()
        }
    }
    
    /// Get dynamic parameters based on trend strength
    fn get_dynamic_parameters(&self, trend_strength: &str) -> (f64, f64, f64, u32) {
        match trend_strength {
            "Strong" => (0.12, 0.07, 0.025, 6),  // 12% position, 7% profit, 2.5% stop, 6h max
            "Good" => (0.08, 0.05, 0.035, 12),   // 8% position, 5% profit, 3.5% stop, 12h max
            _ => (0.05, 0.03, 0.05, 24),         // 5% position, 3% profit, 5% stop, 24h max
        }
    }
    
    /// Calculate confidence score based on ADX and DI values
    fn calculate_confidence(&self, adx: f64, plus_di: f64, minus_di: f64, price: f64) -> f64 {
        let mut confidence = 0.0;
        
        // ADX strength factor (0.0 to 0.4)
        confidence += (adx / 100.0).min(0.4);
        
        // DI separation factor (0.0 to 0.3)
        let di_separation = (plus_di - minus_di).abs();
        confidence += (di_separation / 50.0).min(0.3);
        
        // Price range factor (0.0 to 0.2) - avoid penny stocks
        if price > 5.0 {
            confidence += 0.2;
        }
        
        // Volume factor (0.0 to 0.1) - placeholder for now
        confidence += 0.1;
        
        confidence.min(1.0)
    }
    
    /// Reset daily trade count if new day
    fn reset_daily_count_if_needed(&mut self) {
        let current_date = Utc::now().format("%Y-%m-%d").to_string();
        if current_date != self.last_reset_date {
            self.daily_trade_count = 0;
            self.last_reset_date = current_date;
        }
    }
    
    /// Get performance metrics
    pub fn get_performance_metrics(&self) -> (u32, u32, f64, f64) {
        let win_rate = if self.total_trades > 0 {
            self.winning_trades as f64 / self.total_trades as f64
        } else {
            0.0
        };
        (self.total_trades, self.winning_trades, self.total_pnl, win_rate)
    }
}

#[derive(Debug, Clone)]
pub struct SystemStatus {
    pub total_symbols: usize,
    pub total_strategies: usize,
    pub memory_usage: f64,
    pub ready_strategies: usize,
}

#[derive(Debug, Clone)]
pub struct SingleSymbolADX {
    symbol: String,
    high_prices: Vec<f64>,
    low_prices: Vec<f64>,
    close_prices: Vec<f64>,
    volume_data: Vec<f64>,
    last_activity: u64,
    
    // ADX Configuration
    adx_period: usize,
    adx_threshold: f64,
    
    // ADX calculation data
    true_ranges: Vec<f64>,
    plus_dm: Vec<f64>,
    minus_dm: Vec<f64>,
    plus_di: Vec<f64>,
    minus_di: Vec<f64>,
    adx_values: Vec<f64>,
    
    // Entry criteria tracking
    last_signal_time: u64,
    last_signal_action: Option<String>,
    signal_cooldown: u64, // 5 minutes in milliseconds
}

impl SingleSymbolADX {
    pub fn new(symbol: &str, adx_period: usize, adx_threshold: f64) -> Self {
        Self {
            symbol: symbol.to_string(),
            high_prices: Vec::new(),
            low_prices: Vec::new(),
            close_prices: Vec::new(),
            volume_data: Vec::new(),
            last_activity: chrono::Utc::now().timestamp() as u64 * 1000,
            adx_period,
            adx_threshold,
            true_ranges: Vec::new(),
            plus_dm: Vec::new(),
            minus_dm: Vec::new(),
            plus_di: Vec::new(),
            minus_di: Vec::new(),
            adx_values: Vec::new(),
            last_signal_time: 0,
            last_signal_action: None,
            signal_cooldown: 5 * 60 * 1000, // 5 minutes
        }
    }
    
    pub fn add_market_data(&mut self, data: MarketData) {
        // Data quality validation
        if !self.is_valid_market_data(&data) {
            crate::trading_warn!(LogCategory::Strategy, "⚠️ Invalid market data for {}: {:?}", self.symbol, data);
            return;
        }
        
        // Check if this is sequential data
        if !self.is_sequential_data(&data) {
            crate::trading_warn!(LogCategory::Strategy, "⚠️ Non-sequential data for {}, skipping: {:?}", self.symbol, data);
            return;
        }
        
        self.high_prices.push(data.high);
        self.low_prices.push(data.low);
        self.close_prices.push(data.close);
        self.volume_data.push(data.volume);
        
        // Maintain buffer size (keep last 200 hours = ~8 days)
        const BUFFER_SIZE: usize = 200;
        if self.high_prices.len() > BUFFER_SIZE {
            self.high_prices.remove(0);
            self.low_prices.remove(0);
            self.close_prices.remove(0);
            self.volume_data.remove(0);
        }
        
        self.last_activity = data.timestamp;
    }
    
    fn is_sequential_data(&self, data: &MarketData) -> bool {
        if self.close_prices.is_empty() {
            return true; // First data point
        }
        
        // For backtesting, we don't check data age - historical data is always valid
        // Only check for reasonable price progression
        if let Some(last_price) = self.close_prices.last() {
            let price_change = (data.close - last_price).abs() / last_price;
            if price_change > 0.50 { // 50% change threshold (more lenient for historical data)
                crate::trading_warn!(LogCategory::Strategy, "⚠️ Extreme price change for {}: {:.2}%", 
                      self.symbol, price_change * 100.0);
                return false;
            }
        }
        
        true
    }
    
    fn is_valid_market_data(&self, data: &MarketData) -> bool {
        // Check for valid values
        if data.high <= 0.0 || data.low <= 0.0 || data.close <= 0.0 || data.volume < 0.0 {
            return false;
        }
        
        // Check for invalid price relationships
        if data.high < data.low || data.close < data.low || data.close > data.high {
            return false;
        }
        
        // Check for extreme price movements
        if let Some(last_close) = self.close_prices.last() {
            let price_change = (data.close - last_close).abs() / last_close;
            if price_change > 0.20 { // 20% change threshold
                crate::trading_warn!(LogCategory::Strategy, "⚠️ Extreme price movement for {}: {:.2}%", 
                      self.symbol, price_change * 100.0);
                return false;
            }
        }
        
        true
    }
    
    pub fn is_ready(&self) -> bool {
        // Check minimum data points (need at least 50 hours for reliable indicators)
        if self.close_prices.len() < 50 {
            return false;
        }
        
        // Check for recent activity (within 2 hours for 1H data)
        let now = chrono::Utc::now().timestamp() as u64 * 1000;
        let time_since_last_activity = now.saturating_sub(self.last_activity);
        let max_inactivity = 2 * 60 * 60 * 1000; // 2 hours
        
        if time_since_last_activity > max_inactivity {
            crate::trading_warn!(LogCategory::Strategy, "⚠️ No recent activity for {}: {} minutes ago", 
                  self.symbol, time_since_last_activity / (60 * 1000));
            return false;
        }
        
        true
    }
    
    pub fn has_recent_activity(&self) -> bool {
        let now = chrono::Utc::now().timestamp() as u64 * 1000;
        let two_hours = 2 * 60 * 60 * 1000;
        now.saturating_sub(self.last_activity) < two_hours
    }
    
    pub fn generate_signals(&mut self) -> Vec<TradingSignal> {
        if !self.is_ready() {
            return Vec::new();
        }
        
        let mut signals = Vec::new();
        let now = chrono::Utc::now().timestamp() as u64 * 1000;
        
        // Check cooldown period
        if now.saturating_sub(self.last_signal_time) < self.signal_cooldown {
            return signals; // Still in cooldown
        }
        
        // Calculate ADX only
        let adx_currents = self.calculate_adx();
        
        if adx_currents.is_empty() {
            return signals;
        }
        
        let latest_index = self.close_prices.len() - 1;
        let adx_current = adx_currents[adx_currents.len() - 1];
        
        let mut action = "HOLD";
        let mut confidence = 0.0;
        let mut signal_reason = String::new();
        
        // Simple ADX-only strategy logic
        if adx_current > 25.0 {
            // ADX indicates strong trend - simple momentum strategy
            if latest_index > 0 {
                let price_change = self.close_prices[latest_index] - self.close_prices[latest_index - 1];
                if price_change > 0.0 {
                    action = "BUY";
                    confidence = 0.7;
                    signal_reason = "ADX_STRONG_TREND_UP".to_string();
                } else if price_change < 0.0 {
                    action = "SELL";
                    confidence = 0.7;
                    signal_reason = "ADX_STRONG_TREND_DOWN".to_string();
                }
            }
        }
        
        // FINAL VALIDATION: Only generate signal if conditions are met
        if action != "HOLD" && confidence > 0.5 {
            // Prevent duplicate signals for same action
            if self.last_signal_action.as_ref().map_or(false, |a| a == action) {
                return signals;
            }
            
            // Update tracking variables
            self.last_signal_time = now;
            self.last_signal_action = Some(action.to_string());
            
            let mut metadata = HashMap::new();
            metadata.insert("adx".to_string(), serde_json::Value::Number(serde_json::Number::from_f64(adx_current).unwrap()));
            metadata.insert("volume".to_string(), serde_json::Value::Number(serde_json::Number::from_f64(self.volume_data[latest_index]).unwrap()));
            metadata.insert("trend_strength".to_string(), serde_json::Value::String(if adx_current > 25.0 { "strong".to_string() } else { "weak".to_string() }));
            metadata.insert("signal_reason".to_string(), serde_json::Value::String(signal_reason.clone()));
            
            signals.push(TradingSignal {
                symbol: self.symbol.clone(),
                action: action.to_string(),
                price: self.close_prices[latest_index],
                timestamp: now,
                confidence,
                strategy: "adx_only_1h".to_string(),
                metadata,
                
                // Enhanced parameters - default values for basic signals
                recommended_position_size: 0.08,
                profit_target: 0.05,
                stop_loss: 0.035,
                max_duration_hours: 12,
                trend_strength: "Good".to_string(),
                adx_value: adx_current,
                plus_di: 0.0,
                minus_di: 0.0,
            });
        }
        
        signals
    }
    
    fn calculate_adx(&self) -> Vec<f64> {
        if self.high_prices.len() < self.adx_period + 1 {
            return Vec::new();
        }
        
        let mut adx_currents = Vec::new();
        
        for i in self.adx_period..self.high_prices.len() {
            let mut plus_dm = 0.0;
            let mut minus_dm = 0.0;
            let mut tr = 0.0;
            
            for j in (i-self.adx_period+1)..i {
                let high_diff = self.high_prices[j] - self.high_prices[j-1];
                let low_diff = self.low_prices[j-1] - self.low_prices[j];
                
                if high_diff > low_diff && high_diff > 0.0 {
                    plus_dm += high_diff;
                }
                if low_diff > high_diff && low_diff > 0.0 {
                    minus_dm += low_diff;
                }
                
                let tr1 = self.high_prices[j] - self.low_prices[j];
                let tr2 = (self.high_prices[j] - self.close_prices[j-1]).abs();
                let tr3 = (self.low_prices[j] - self.close_prices[j-1]).abs();
                tr += tr1.max(tr2).max(tr3);
            }
            
            if tr > 0.0 {
                let plus_di = 100.0 * (plus_dm / tr);
                let minus_di = 100.0 * (minus_dm / tr);
                let dx = 100.0 * ((plus_di - minus_di).abs() / (plus_di + minus_di).max(0.001));
                adx_currents.push(dx);
            }
        }
        
        adx_currents
    }
    
    // Mathematical functions removed - use crate::core_utils::MathUtils directly
    
    // RSI and SMA confidence methods removed - using ADX only
    
    fn calculate_volume_confidence(&self) -> f64 {
        if self.volume_data.len() < 20 {
            return 0.0;
        }
        
        let recent_volumes = &self.volume_data[self.volume_data.len()-20..];
        let avg_volume = recent_volumes.iter().sum::<f64>() / recent_volumes.len() as f64;
        let current_volume = self.volume_data[self.volume_data.len() - 1];
        
        let volume_ratio = current_volume / avg_volume;
        
        if volume_ratio >= 2.0 {
            0.1 // High volume spike
        } else if volume_ratio >= 1.5 {
            0.05 // Above average volume
        } else if volume_ratio >= 1.0 {
            0.02 // Average volume
        } else {
            -0.05 // Below average volume
        }
    }
    
    /// Enhanced signal generation with dynamic parameters based on trend strength
    pub fn generate_enhanced_signals(&mut self, strong_threshold: f64, good_threshold: f64, _max_position_size: f64, _max_daily_trades: u32) -> Vec<TradingSignal> {
        if !self.is_ready() {
            return Vec::new();
        }
        
        let mut signals = Vec::new();
        let now = chrono::Utc::now().timestamp() as u64 * 1000;
        
        // Check cooldown period
        if now.saturating_sub(self.last_signal_time) < self.signal_cooldown {
            return signals; // Still in cooldown
        }
        
        // Calculate ADX and DI values
        let adx_values = self.calculate_adx();
        if adx_values.is_empty() {
            return signals;
        }
        
        let latest_index = self.close_prices.len() - 1;
        let current_adx = adx_values[adx_values.len() - 1];
        
        // Only trade if ADX meets minimum threshold
        if current_adx < good_threshold {
            return signals;
        }
        
        // Calculate DI values for crossover detection
        let (plus_di, minus_di) = self.calculate_di_values();
        if plus_di.is_none() || minus_di.is_none() {
            return signals;
        }
        
        let plus_di_val = plus_di.unwrap();
        let minus_di_val = minus_di.unwrap();
        
        // Detect crossover
        let action = if plus_di_val > minus_di_val && (plus_di_val - minus_di_val) > 5.0 {
            "BUY"
        } else if minus_di_val > plus_di_val && (minus_di_val - plus_di_val) > 5.0 {
            "SELL"
        } else {
            return signals; // No clear crossover
        };
        
        // Classify trend strength
        let trend_strength = if current_adx >= strong_threshold {
            "Strong"
        } else if current_adx >= good_threshold {
            "Good"
        } else {
            "Weak"
        };
        
        // Get dynamic parameters based on trend strength
        let (position_size, profit_target, stop_loss, max_duration_hours) = match trend_strength {
            "Strong" => (0.12, 0.07, 0.025, 6),  // 12% position, 7% profit, 2.5% stop, 6h max
            "Good" => (0.08, 0.05, 0.035, 12),   // 8% position, 5% profit, 3.5% stop, 12h max
            _ => (0.05, 0.03, 0.05, 24),         // 5% position, 3% profit, 5% stop, 24h max
        };
        
        // Calculate confidence score
        let confidence = self.calculate_enhanced_confidence(current_adx, plus_di_val, minus_di_val, self.close_prices[latest_index]);
        
        // Only trade if confidence is high enough
        if confidence < 0.6 {
            return signals;
        }
        
        // Create enhanced trading signal
        let mut metadata = HashMap::new();
        metadata.insert("signal_reason".to_string(), serde_json::Value::String(format!("ADX crossover: {:.2}", current_adx)));
        metadata.insert("trend_strength".to_string(), serde_json::Value::String(trend_strength.to_string()));
        metadata.insert("di_separation".to_string(), serde_json::Value::Number(serde_json::Number::from_f64((plus_di_val - minus_di_val).abs()).unwrap()));
        
        signals.push(TradingSignal {
            symbol: self.symbol.clone(),
            action: action.to_string(),
            price: self.close_prices[latest_index],
            timestamp: now,
            confidence,
            strategy: "enhanced_adx_1h".to_string(),
            metadata,
            
            // Enhanced parameters
            recommended_position_size: position_size,
            profit_target,
            stop_loss,
            max_duration_hours,
            trend_strength: trend_strength.to_string(),
            adx_value: current_adx,
            plus_di: plus_di_val,
            minus_di: minus_di_val,
        });
        
        // Update signal tracking
        self.last_signal_time = now;
        self.last_signal_action = Some(action.to_string());
        
        signals
    }
    
    /// Calculate DI values for crossover detection
    fn calculate_di_values(&self) -> (Option<f64>, Option<f64>) {
        if self.high_prices.len() < self.adx_period + 1 {
            return (None, None);
        }
        
        let mut plus_dm = 0.0;
        let mut minus_dm = 0.0;
        let mut tr = 0.0;
        
        let start_idx = self.high_prices.len() - self.adx_period;
        
        for j in start_idx..self.high_prices.len() {
            if j == 0 { continue; }
            
            let high_diff = self.high_prices[j] - self.high_prices[j-1];
            let low_diff = self.low_prices[j-1] - self.low_prices[j];
            
            if high_diff > low_diff && high_diff > 0.0 {
                plus_dm += high_diff;
            }
            if low_diff > high_diff && low_diff > 0.0 {
                minus_dm += low_diff;
            }
            
            let tr1 = self.high_prices[j] - self.low_prices[j];
            let tr2 = (self.high_prices[j] - self.close_prices[j-1]).abs();
            let tr3 = (self.low_prices[j] - self.close_prices[j-1]).abs();
            tr += tr1.max(tr2).max(tr3);
        }
        
        if tr > 0.0 {
            let plus_di = 100.0 * (plus_dm / tr);
            let minus_di = 100.0 * (minus_dm / tr);
            (Some(plus_di), Some(minus_di))
        } else {
            (None, None)
        }
    }
    
    /// Calculate enhanced confidence score
    fn calculate_enhanced_confidence(&self, adx: f64, plus_di: f64, minus_di: f64, price: f64) -> f64 {
        let mut confidence = 0.0;
        
        // ADX strength factor (0.0 to 0.4)
        confidence += (adx / 100.0).min(0.4);
        
        // DI separation factor (0.0 to 0.3)
        let di_separation = (plus_di - minus_di).abs();
        confidence += (di_separation / 50.0).min(0.3);
        
        // Price range factor (0.0 to 0.2) - avoid penny stocks
        if price > 5.0 {
            confidence += 0.2;
        }
        
        // Volume factor (0.0 to 0.1)
        confidence += self.calculate_volume_confidence();
        
        confidence.min(1.0)
    }
}

// Convert CandleData to MarketData for compatibility
impl From<&crate::data_models::CandleData> for MarketData {
    fn from(candle: &crate::data_models::CandleData) -> Self {
        MarketData {
            high: candle.high,
            low: candle.low,
            close: candle.close,
            volume: candle.volume as f64,
            timestamp: candle.timestamp.timestamp() as u64 * 1000,
        }
    }
}

// Convert TradeSignal to TradingSignal for compatibility
impl From<TradingSignal> for crate::models::TradingSignal {
    fn from(signal: TradingSignal) -> Self {
        let reason = signal.metadata.get("signal_reason")
            .and_then(|v| v.as_str())
            .unwrap_or("Unknown");
        
        match signal.action.as_str() {
            "BUY" => crate::models::TradingSignal::Buy {
                instrument_token: 0, // Will be set by caller
                quantity: 1,
                price: Some(signal.price),
                reason: format!("ADX Strategy: {} (confidence: {:.2})", reason, signal.confidence),
            },
            "SELL" => crate::models::TradingSignal::Sell {
                instrument_token: 0, // Will be set by caller
                quantity: 1,
                price: Some(signal.price),
                reason: format!("ADX Strategy: {} (confidence: {:.2})", reason, signal.confidence),
            },
            _ => crate::models::TradingSignal::Hold {
                instrument_token: 0,
                reason: "No signal generated".to_string(),
            },
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradingSignal {
    pub symbol: String,
    pub action: String, // "BUY", "SELL", "HOLD"
    pub price: f64,
    pub timestamp: u64,
    pub confidence: f64,
    pub strategy: String,
    pub metadata: HashMap<String, serde_json::Value>,
    
    // Enhanced parameters based on trend strength
    pub recommended_position_size: f64,
    pub profit_target: f64,
    pub stop_loss: f64,
    pub max_duration_hours: u32,
    pub trend_strength: String, // "Strong", "Good", "Weak"
    pub adx_value: f64,
    pub plus_di: f64,
    pub minus_di: f64,
}
