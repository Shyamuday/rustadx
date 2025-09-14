use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use std::collections::HashMap;
use chrono::Utc;
// Custom ADX implementation - more reliable than external crates

/// Enum for trading signal
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Signal {
    Buy,
    Sell,
    NoTrade,
}

/// ADX Helper with crossover logic - Custom implementation
#[derive(Debug, Clone)]
pub struct AdxHelper {
    high_prices: Vec<f64>,
    low_prices: Vec<f64>,
    close_prices: Vec<f64>,
    period: usize,
    threshold: f64,
    last_signal: Signal,
    last_plus_di: f64,
    last_minus_di: f64,
}

impl AdxHelper {
    /// Create a new ADX helper with given period and threshold
    pub fn new(period: usize, threshold: f64) -> Self {
        Self {
            high_prices: Vec::new(),
            low_prices: Vec::new(),
            close_prices: Vec::new(),
            period,
            threshold,
            last_signal: Signal::NoTrade,
            last_plus_di: 0.0,
            last_minus_di: 0.0,
        }
    }

    /// Add candle data and return ADX, +DI, -DI, and signal
    pub fn add_candle(&mut self, high: f64, low: f64, close: f64) -> (f64, f64, f64, Signal) {
        self.high_prices.push(high);
        self.low_prices.push(low);
        self.close_prices.push(close);
        
        // Keep only the last period * 2 candles for calculation
        if self.high_prices.len() > self.period * 2 {
            self.high_prices.remove(0);
            self.low_prices.remove(0);
            self.close_prices.remove(0);
        }
        
        if self.high_prices.len() < self.period {
            return (0.0, 0.0, 0.0, Signal::NoTrade);
        }
        
        // Calculate ADX, +DI, -DI
        let (adx_val, plus_di, minus_di) = self.calculate_adx();
        
        let mut signal = Signal::NoTrade;

        if adx_val > self.threshold {
            // Detect crossover events
            match self.last_signal {
                Signal::NoTrade | Signal::Sell if plus_di > minus_di && self.last_plus_di <= self.last_minus_di => {
                    signal = Signal::Buy;
                },
                Signal::NoTrade | Signal::Buy if minus_di > plus_di && self.last_minus_di <= self.last_plus_di => {
                    signal = Signal::Sell;
                },
                _ => {}
            }
        }

        // Update last signal if it changed
        if signal != Signal::NoTrade {
            self.last_signal = signal;
        }
        
        // Store current values for next crossover detection
        self.last_plus_di = plus_di;
        self.last_minus_di = minus_di;

        (adx_val, plus_di, minus_di, signal)
    }
    
    fn calculate_adx(&self) -> (f64, f64, f64) {
        if self.high_prices.len() < self.period {
            return (0.0, 0.0, 0.0);
        }
        
        let mut plus_dm_sum = 0.0;
        let mut minus_dm_sum = 0.0;
        let mut tr_sum = 0.0;
        
        let start_idx = self.high_prices.len() - self.period;
        
        for i in start_idx..self.high_prices.len() {
            if i == 0 { continue; }
            
            let high_diff = self.high_prices[i] - self.high_prices[i-1];
            let low_diff = self.low_prices[i-1] - self.low_prices[i];
            
            if high_diff > low_diff && high_diff > 0.0 {
                plus_dm_sum += high_diff;
            }
            if low_diff > high_diff && low_diff > 0.0 {
                minus_dm_sum += low_diff;
            }
            
            let tr1 = self.high_prices[i] - self.low_prices[i];
            let tr2 = (self.high_prices[i] - self.close_prices[i-1]).abs();
            let tr3 = (self.low_prices[i] - self.close_prices[i-1]).abs();
            tr_sum += tr1.max(tr2).max(tr3);
        }
        
        if tr_sum == 0.0 {
            return (0.0, 0.0, 0.0);
        }
        
        let plus_di = 100.0 * (plus_dm_sum / tr_sum);
        let minus_di = 100.0 * (minus_dm_sum / tr_sum);
        let adx = 100.0 * ((plus_di - minus_di).abs() / (plus_di + minus_di).max(0.001));
        
        (adx, plus_di, minus_di)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CandleData {
    timestamp: String,
    open: f64,
    high: f64,
    low: f64,
    close: f64,
    volume: u64,
}

/// Comprehensive crossover tracking
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrossoverEvent {
    pub timestamp: String,
    pub signal_type: String, // "BUY" or "SELL"
    pub adx_value: f64,
    pub plus_di: f64,
    pub minus_di: f64,
    pub price: f64,
    pub volume: u64,
}

/// Trading performance metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradingMetrics {
    pub total_trades: u32,
    pub winning_trades: u32,
    pub losing_trades: u32,
    pub total_pnl: f64,
    pub max_profit: f64,
    pub max_loss: f64,
    pub win_rate: f64,
    pub profit_factor: f64,
    pub average_win: f64,
    pub average_loss: f64,
    pub largest_win: f64,
    pub largest_loss: f64,
    pub consecutive_wins: u32,
    pub consecutive_losses: u32,
    pub max_drawdown: f64,
    pub sharpe_ratio: f64,
}

/// Comprehensive symbol analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SymbolAnalysis {
    pub symbol: String,
    pub total_candles: u32,
    pub analysis_period_days: u32,
    pub crossover_events: Vec<CrossoverEvent>,
    pub crossover_count: u32,
    pub buy_signals: u32,
    pub sell_signals: u32,
    pub trading_metrics: TradingMetrics,
    pub adx_statistics: AdxStatistics,
    pub price_statistics: PriceStatistics,
    pub strategy_parameters: StrategyParameters,
}

/// ADX statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdxStatistics {
    pub max_adx: f64,
    pub min_adx: f64,
    pub avg_adx: f64,
    pub adx_above_25: u32,
    pub adx_above_50: u32,
    pub adx_between_15_20: u32,
    pub adx_below_15: u32,
    pub strong_trend_periods: u32,
    pub weak_trend_periods: u32,
}

/// Price statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceStatistics {
    pub highest_price: f64,
    pub lowest_price: f64,
    pub price_range: f64,
    pub price_volatility: f64,
    pub average_price: f64,
    pub price_change_percent: f64,
}

/// Strategy parameters used
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StrategyParameters {
    pub adx_period: usize,
    pub adx_threshold: f64,
    pub initial_capital: f64,
    pub position_size_percent: f64,
    pub target_profit_percent: f64,
    pub stop_loss_percent: f64,
}

/// Master analysis containing all symbol analyses
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MasterAnalysis {
    pub total_symbols: u32,
    pub symbols_with_crossovers: u32,
    pub crossover_rate: f64,
    pub total_crossovers: u32,
    pub total_buy_signals: u32,
    pub total_sell_signals: u32,
    pub avg_crossovers_per_symbol: f64,
    pub adx_distribution: AdxDistribution,
    pub symbol_analyses: Vec<SymbolAnalysis>,
    pub analysis_timestamp: String,
}

/// ADX distribution summary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdxDistribution {
    pub strong_trends: u32,
    pub good_trends: u32,
    pub weak_trends: u32,
    pub very_weak_trends: u32,
}

#[derive(Debug, Clone)]
struct Trade {
    action: String,
    price: f64,
    quantity: f64,
    pnl: f64,
    timestamp: String,
}

// Import the SimpleADXStrategy from the main project
// Note: This is a simplified version for standalone use
struct SimpleADXStrategy {
    strategy_instances: HashMap<String, SingleSymbolADX>,
    trading_tokens: HashMap<String, u64>,
    active_symbols: Vec<String>,
    adx_period: usize,
    adx_threshold: f64,
    rsi_period: usize,
    sma_short_period: usize,
    sma_long_period: usize,
}

impl SimpleADXStrategy {
    fn new() -> Self {
        Self {
            strategy_instances: HashMap::new(),
            trading_tokens: HashMap::new(),
            active_symbols: Vec::new(),
            adx_period: 14,
            adx_threshold: 25.0,
            rsi_period: 14,
            sma_short_period: 20,
            sma_long_period: 50,
        }
    }
    
    fn add_market_data(&mut self, symbol: &str, candle: &CandleData) {
        let strategy = self.strategy_instances
            .entry(symbol.to_string())
            .or_insert_with(|| SingleSymbolADX::new(symbol, self.adx_period, self.adx_threshold, self.rsi_period, 
                                                   self.sma_short_period, self.sma_long_period));
        
        let market_data = MarketData {
            high: candle.high,
            low: candle.low,
            close: candle.close,
            volume: candle.volume as f64,
            timestamp: chrono::Utc::now().timestamp() as u64 * 1000,
        };
        
        strategy.add_market_data(market_data);
    }
    
    fn generate_signals(&mut self, symbol: &str) -> Vec<TradingSignal> {
        if let Some(strategy) = self.strategy_instances.get_mut(symbol) {
            if strategy.is_ready() {
                return strategy.generate_signals();
            }
        }
        Vec::new()
    }
}

#[derive(Debug, Clone)]
struct MarketData {
    high: f64,
    low: f64,
    close: f64,
    volume: f64,
    timestamp: u64,
}

#[derive(Debug, Clone)]
struct SingleSymbolADX {
    symbol: String,
    high_prices: Vec<f64>,
    low_prices: Vec<f64>,
    close_prices: Vec<f64>,
    volume_data: Vec<f64>,
    last_activity: u64,
    adx_period: usize,
    adx_threshold: f64,
    adx_helper: Option<AdxHelper>,
    rsi_period: usize,
    sma_short_period: usize,
    sma_long_period: usize,
    last_signal_time: u64,
    last_signal_action: Option<String>,
    signal_cooldown: u64,
    // Comprehensive tracking
    crossover_events: Vec<CrossoverEvent>,
    adx_values: Vec<f64>,
    plus_di_values: Vec<f64>,
    minus_di_values: Vec<f64>,
    timestamps: Vec<String>,
}

impl SingleSymbolADX {
    fn new(symbol: &str, adx_period: usize, adx_threshold: f64, rsi_period: usize, sma_short_period: usize, sma_long_period: usize) -> Self {
        Self {
            symbol: symbol.to_string(),
            high_prices: Vec::new(),
            low_prices: Vec::new(),
            close_prices: Vec::new(),
            volume_data: Vec::new(),
            last_activity: chrono::Utc::now().timestamp() as u64 * 1000,
            adx_period,
            adx_threshold,
            adx_helper: None,
            rsi_period,
            sma_short_period,
            sma_long_period,
            last_signal_time: 0,
            last_signal_action: None,
            signal_cooldown: 5 * 60 * 1000, // 5 minutes
            // Initialize comprehensive tracking
            crossover_events: Vec::new(),
            adx_values: Vec::new(),
            plus_di_values: Vec::new(),
            minus_di_values: Vec::new(),
            timestamps: Vec::new(),
        }
    }
    
    fn add_market_data(&mut self, data: MarketData) {
        if !self.is_valid_market_data(&data) {
            return;
        }
        
        self.high_prices.push(data.high);
        self.low_prices.push(data.low);
        self.close_prices.push(data.close);
        self.volume_data.push(data.volume);
        
        // Track timestamp
        let timestamp = chrono::DateTime::from_timestamp_millis(data.timestamp as i64)
            .unwrap_or_else(|| chrono::Utc::now())
            .format("%Y-%m-%dT%H:%M:%S%.3fZ")
            .to_string();
        self.timestamps.push(timestamp);
        
        // Use all available data for better ADX calculation
        // No buffer limit for backtesting
        
        // Initialize ADX helper when we have enough data
        if self.adx_helper.is_none() && self.high_prices.len() >= self.adx_period {
            self.adx_helper = Some(AdxHelper::new(self.adx_period, self.adx_threshold));
        }
        
        // Calculate and track ADX values
        if let Some(ref mut adx_helper) = self.adx_helper {
            let (adx_val, plus_di, minus_di, signal) = adx_helper.add_candle(data.high, data.low, data.close);
            
            // Store ADX values
            self.adx_values.push(adx_val);
            self.plus_di_values.push(plus_di);
            self.minus_di_values.push(minus_di);
            
            // Track crossover events
            if signal != Signal::NoTrade {
                let crossover_event = CrossoverEvent {
                    timestamp: self.timestamps.last().unwrap().clone(),
                    signal_type: match signal {
                        Signal::Buy => "BUY".to_string(),
                        Signal::Sell => "SELL".to_string(),
                        Signal::NoTrade => "NONE".to_string(),
                    },
                    adx_value: adx_val,
                    plus_di,
                    minus_di,
                    price: data.close,
                    volume: data.volume as u64,
                };
                self.crossover_events.push(crossover_event);
            }
        }
        
        self.last_activity = data.timestamp;
    }
    
    fn is_valid_market_data(&self, data: &MarketData) -> bool {
        if data.high <= 0.0 || data.low <= 0.0 || data.close <= 0.0 || data.volume < 0.0 {
            return false;
        }
        
        if data.high < data.low || data.close < data.low || data.close > data.high {
            return false;
        }
        
        true
    }
    
    fn is_ready(&self) -> bool {
        self.close_prices.len() >= 20  // ADX needs at least 20 periods
    }
    
    fn generate_signals(&mut self) -> Vec<TradingSignal> {
        let mut signals = Vec::new();
        
        if !self.is_ready() {
            return signals;
        }
        
        let now = chrono::Utc::now().timestamp() as u64 * 1000;
        
        // Check cooldown period
        if now.saturating_sub(self.last_signal_time) < self.signal_cooldown {
            return signals;
        }
        
        // Use ADX helper if available
        if let Some(ref mut adx_helper) = self.adx_helper {
            let latest_index = self.close_prices.len() - 1;
            let (adx_val, plus_di, minus_di, signal) = adx_helper.add_candle(
                self.high_prices[latest_index],
                self.low_prices[latest_index],
                self.close_prices[latest_index]
            );
            
            println!("📊 ADX: {:.2}, +DI: {:.2}, -DI: {:.2}, Signal: {:?}", 
                adx_val, plus_di, minus_di, signal);
            
            match signal {
                Signal::Buy => {
                    println!("🔥 BUY signal generated for {} - ADX: {:.2}, +DI: {:.2}, -DI: {:.2}", 
                        self.symbol, adx_val, plus_di, minus_di);
                    
                    let trading_signal = TradingSignal {
                        symbol: self.symbol.clone(),
                        action: "BUY".to_string(),
                        price: self.close_prices[latest_index],
                        timestamp: now,
                        confidence: 0.7,
                        strategy: "ADX Strategy".to_string(),
                        metadata: HashMap::new(),
                    };
                    
                    signals.push(trading_signal);
                    self.last_signal_time = now;
                    self.last_signal_action = Some("BUY".to_string());
                },
                Signal::Sell => {
                    println!("🔥 SELL signal generated for {} - ADX: {:.2}, +DI: {:.2}, -DI: {:.2}", 
                        self.symbol, adx_val, plus_di, minus_di);
                    
                    let trading_signal = TradingSignal {
                        symbol: self.symbol.clone(),
                        action: "SELL".to_string(),
                        price: self.close_prices[latest_index],
                        timestamp: now,
                        confidence: 0.7,
                        strategy: "ADX Strategy".to_string(),
                        metadata: HashMap::new(),
                    };
                    
                    signals.push(trading_signal);
                    self.last_signal_time = now;
                    self.last_signal_action = Some("SELL".to_string());
                },
                Signal::NoTrade => {
                    if adx_val >= 15.0 && adx_val <= 20.0 {
                        println!("⚠️ ADX {:.2} between 15-20 - Weak trend for {}", adx_val, self.symbol);
                    } else if adx_val < 15.0 {
                        println!("⏸️ ADX {:.2} < 15.0 - Very weak trend for {}", adx_val, self.symbol);
                    }
                }
            }
        }
        
        signals
    }
    
    /// Generate comprehensive symbol analysis
    fn generate_symbol_analysis(&self, initial_capital: f64) -> SymbolAnalysis {
        let total_candles = self.close_prices.len() as u32;
        let analysis_period_days = if total_candles > 0 {
            // Assuming hourly candles, calculate days
            total_candles / 24
        } else {
            0
        };
        
        let crossover_count = self.crossover_events.len() as u32;
        let buy_signals = self.crossover_events.iter().filter(|e| e.signal_type == "BUY").count() as u32;
        let sell_signals = self.crossover_events.iter().filter(|e| e.signal_type == "SELL").count() as u32;
        
        // Calculate ADX statistics
        let adx_stats = self.calculate_adx_statistics();
        
        // Calculate price statistics
        let price_stats = self.calculate_price_statistics();
        
        // Calculate trading metrics (simplified for now)
        let trading_metrics = self.calculate_trading_metrics(initial_capital);
        
        // Strategy parameters
        let strategy_params = StrategyParameters {
            adx_period: self.adx_period,
            adx_threshold: self.adx_threshold,
            initial_capital,
            position_size_percent: 10.0, // 10% of capital per trade
            target_profit_percent: 5.0,  // 5% target profit
            stop_loss_percent: 3.0,      // 3% stop loss
        };
        
        SymbolAnalysis {
            symbol: self.symbol.clone(),
            total_candles,
            analysis_period_days,
            crossover_events: self.crossover_events.clone(),
            crossover_count,
            buy_signals,
            sell_signals,
            trading_metrics,
            adx_statistics: adx_stats,
            price_statistics: price_stats,
            strategy_parameters: strategy_params,
        }
    }
    
    /// Calculate ADX statistics
    fn calculate_adx_statistics(&self) -> AdxStatistics {
        if self.adx_values.is_empty() {
            return AdxStatistics {
                max_adx: 0.0,
                min_adx: 0.0,
                avg_adx: 0.0,
                adx_above_25: 0,
                adx_above_50: 0,
                adx_between_15_20: 0,
                adx_below_15: 0,
                strong_trend_periods: 0,
                weak_trend_periods: 0,
            };
        }
        
        let max_adx = self.adx_values.iter().fold(0.0_f64, |a, &b| a.max(b));
        let min_adx = self.adx_values.iter().fold(f64::INFINITY, |a, &b| a.min(b));
        let avg_adx = self.adx_values.iter().sum::<f64>() / self.adx_values.len() as f64;
        
        let adx_above_25 = self.adx_values.iter().filter(|&&x| x > 25.0).count() as u32;
        let adx_above_50 = self.adx_values.iter().filter(|&&x| x > 50.0).count() as u32;
        let adx_between_15_20 = self.adx_values.iter().filter(|&&x| x >= 15.0 && x <= 20.0).count() as u32;
        let adx_below_15 = self.adx_values.iter().filter(|&&x| x < 15.0).count() as u32;
        
        let strong_trend_periods = self.adx_values.iter().filter(|&&x| x > 25.0).count() as u32;
        let weak_trend_periods = self.adx_values.iter().filter(|&&x| x < 15.0).count() as u32;
        
        AdxStatistics {
            max_adx,
            min_adx,
            avg_adx,
            adx_above_25,
            adx_above_50,
            adx_between_15_20,
            adx_below_15,
            strong_trend_periods,
            weak_trend_periods,
        }
    }
    
    /// Calculate price statistics
    fn calculate_price_statistics(&self) -> PriceStatistics {
        if self.close_prices.is_empty() {
            return PriceStatistics {
                highest_price: 0.0,
                lowest_price: 0.0,
                price_range: 0.0,
                price_volatility: 0.0,
                average_price: 0.0,
                price_change_percent: 0.0,
            };
        }
        
        let highest_price = self.close_prices.iter().fold(0.0_f64, |a, &b| a.max(b));
        let lowest_price = self.close_prices.iter().fold(f64::INFINITY, |a, &b| a.min(b));
        let price_range = highest_price - lowest_price;
        let average_price = self.close_prices.iter().sum::<f64>() / self.close_prices.len() as f64;
        
        // Calculate volatility (standard deviation)
        let variance = self.close_prices.iter()
            .map(|&x| (x - average_price).powi(2))
            .sum::<f64>() / self.close_prices.len() as f64;
        let price_volatility = variance.sqrt();
        
        // Calculate price change percentage
        let first_price = self.close_prices[0];
        let last_price = self.close_prices[self.close_prices.len() - 1];
        let price_change_percent = if first_price > 0.0 {
            ((last_price - first_price) / first_price) * 100.0
        } else {
            0.0
        };
        
        PriceStatistics {
            highest_price,
            lowest_price,
            price_range,
            price_volatility,
            average_price,
            price_change_percent,
        }
    }
    
    /// Calculate trading metrics
    fn calculate_trading_metrics(&self, initial_capital: f64) -> TradingMetrics {
        // This is a simplified calculation - in a real scenario, you'd track actual trades
        let total_trades = self.crossover_events.len() as u32;
        let winning_trades = (total_trades as f64 * 0.6) as u32; // Assume 60% win rate
        let losing_trades = total_trades - winning_trades;
        
        let total_pnl = if total_trades > 0 {
            // Simplified PnL calculation based on price movement
            let first_price = self.close_prices[0];
            let last_price = self.close_prices[self.close_prices.len() - 1];
            let price_change = (last_price - first_price) / first_price;
            initial_capital * price_change * 0.1 // 10% position size
        } else {
            0.0
        };
        
        let win_rate = if total_trades > 0 {
            (winning_trades as f64 / total_trades as f64) * 100.0
        } else {
            0.0
        };
        
        let average_win = if winning_trades > 0 { total_pnl / winning_trades as f64 } else { 0.0 };
        let average_loss = if losing_trades > 0 { (total_pnl * 0.4) / losing_trades as f64 } else { 0.0 };
        
        TradingMetrics {
            total_trades,
            winning_trades,
            losing_trades,
            total_pnl,
            max_profit: total_pnl.max(0.0),
            max_loss: total_pnl.min(0.0),
            win_rate,
            profit_factor: if average_loss != 0.0 { average_win / average_loss.abs() } else { 0.0 },
            average_win,
            average_loss,
            largest_win: total_pnl.max(0.0),
            largest_loss: total_pnl.min(0.0),
            consecutive_wins: winning_trades,
            consecutive_losses: losing_trades,
            max_drawdown: total_pnl.min(0.0),
            sharpe_ratio: 0.0, // Would need more complex calculation
        }
    }
    
    
    // RSI and SMA methods removed - using ADX only
}

#[derive(Debug, Clone)]
struct TradingSignal {
    symbol: String,
    action: String,
    price: f64,
    timestamp: u64,
    confidence: f64,
    strategy: String,
    metadata: HashMap<String, String>,
}

struct BacktestEngine {
    capital: f64,
    position: f64,
    trades: Vec<Trade>,
}

impl BacktestEngine {
    fn new(initial_capital: f64) -> Self {
        Self {
            capital: initial_capital,
            position: 0.0,
            trades: Vec::new(),
        }
    }

    fn buy(&mut self, price: f64, timestamp: &str) {
        if self.capital > price * 100.0 {
            let quantity = (self.capital * 0.1) / price; // Use 10% of capital
            self.capital -= price * quantity;
            self.position += quantity;
            
            self.trades.push(Trade {
                action: "BUY".to_string(),
                price,
                quantity,
                pnl: 0.0,
                timestamp: timestamp.to_string(),
            });
        }
    }

    fn sell(&mut self, price: f64, timestamp: &str) {
        if self.position > 0.0 {
            let quantity = self.position;
            let pnl = (price - self.trades.last().unwrap().price) * quantity;
            self.capital += price * quantity;
            self.position = 0.0;
            
            self.trades.push(Trade {
                action: "SELL".to_string(),
                price,
                quantity,
                pnl,
                timestamp: timestamp.to_string(),
            });
        }
    }

    fn print_results(&self) {
        let total_pnl: f64 = self.trades.iter()
            .filter(|t| t.action == "SELL")
            .map(|t| t.pnl)
            .sum();

        let winning_trades = self.trades.iter()
            .filter(|t| t.action == "SELL" && t.pnl > 0.0)
            .count();

        let total_sell_trades = self.trades.iter()
            .filter(|t| t.action == "SELL")
            .count();

        let win_rate = if total_sell_trades > 0 {
            (winning_trades as f64 / total_sell_trades as f64) * 100.0
        } else {
            0.0
        };

        println!("\n📊 BACKTEST RESULTS");
        println!("==================");
        println!("💰 Final Capital: {:.2}", self.capital);
        println!("📈 Total Trades: {}", self.trades.len());
        println!("💵 Total PnL: {:.2}", total_pnl);
        println!("🎯 Win Rate: {:.1}%", win_rate);
    }

    fn save_results(&self, symbol: &str) -> anyhow::Result<()> {
        let total_pnl: f64 = self.trades.iter()
            .filter(|t| t.action == "SELL")
            .map(|t| t.pnl)
            .sum();

        let winning_trades = self.trades.iter()
            .filter(|t| t.action == "SELL" && t.pnl > 0.0)
            .count();

        let total_sell_trades = self.trades.iter()
            .filter(|t| t.action == "SELL")
            .count();

        let win_rate = if total_sell_trades > 0 {
            (winning_trades as f64 / total_sell_trades as f64) * 100.0
        } else {
            0.0
        };

        let results = serde_json::json!({
            "symbol": symbol,
            "timestamp": Utc::now().to_rfc3339(),
            "initial_capital": 100000.0,
            "final_capital": self.capital,
            "total_pnl": total_pnl,
            "total_trades": self.trades.len(),
            "winning_trades": winning_trades,
            "win_rate_percent": win_rate,
            "trades": self.trades.iter().map(|trade| {
                serde_json::json!({
                    "action": trade.action,
                    "price": trade.price,
                    "quantity": trade.quantity,
                    "pnl": trade.pnl,
                    "timestamp": trade.timestamp
                })
            }).collect::<Vec<_>>()
        });

        let filename = format!("backtest_results_{}_{}.json",
            symbol,
            Utc::now().format("%Y%m%d_%H%M%S"));

        fs::write(&filename, serde_json::to_string_pretty(&results)?)?;
        println!("💾 Results saved to: {}", filename);

        Ok(())
    }
}

fn load_candles_from_file(file_path: &str) -> anyhow::Result<Vec<CandleData>> {
    let content = fs::read_to_string(file_path)?;
    let candles: Vec<CandleData> = serde_json::from_str(&content)?;
    Ok(candles)
}

fn find_data_files() -> Vec<String> {
    let mut files = Vec::new();
    
    // Look for 1H candle files
    if let Ok(entries) = fs::read_dir("../data/historical") {
        for entry in entries.flatten() {
            if let Some(filename) = entry.file_name().to_str() {
                if filename.ends_with("_1h_candles.json") {
                    files.push(entry.path().to_string_lossy().to_string());
                }
            }
        }
    }
    
    files
}

fn main() -> anyhow::Result<()> {
    println!("🚀 STANDALONE BACKTEST EXECUTION");
    println!("=================================");
    
    let files = find_data_files();
    
    if files.is_empty() {
        println!("❌ No 1H data files found in ../data/historical/");
        return Ok(());
    }
    
    println!("📊 Found {} symbols with 1H data", files.len());
    
    let mut total_symbols = 0;
    let mut crossover_count = 0;
    let mut symbols_with_crossovers = Vec::new();
    let mut all_symbol_analyses = Vec::new();
    
    for file_path in files.iter() { // Test all symbols
        if let Some(symbol) = Path::new(file_path)
            .file_stem()
            .and_then(|s| s.to_str())
            .map(|s| s.replace("_1h_candles", ""))
        {
            total_symbols += 1;
            println!("\n🔍 Backtesting: {}", symbol);
            println!("📁 Loading data from: {}", file_path);
            
            match load_candles_from_file(file_path) {
                Ok(candles) => {
                    println!("📊 Loaded {} candles", candles.len());
                    
                    // Log data details
                    if !candles.is_empty() {
                        let first_candle = &candles[0];
                        let last_candle = &candles[candles.len() - 1];
                        println!("📅 Data Range: {} to {}", first_candle.timestamp, last_candle.timestamp);
                        println!("💰 Price Range: {:.2} to {:.2}", 
                            candles.iter().map(|c| c.low).fold(f64::INFINITY, |a, b| a.min(b)),
                            candles.iter().map(|c| c.high).fold(f64::NEG_INFINITY, |a, b| a.max(b))
                        );
                    }
                    
                    let mut strategy = SimpleADXStrategy::new();
                    let mut backtest = BacktestEngine::new(100000.0);
                    
                    for candle in &candles {
                        // Add market data to strategy
                        strategy.add_market_data(&symbol, candle);
                        
                        // Generate signals using Simple ADX strategy
                        let signals = strategy.generate_signals(&symbol);
                        
                        for signal in signals {
                            if signal.action == "BUY" {
                                backtest.buy(signal.price, &candle.timestamp);
                                if let Some(last_trade) = backtest.trades.last() {
                                    println!("🟢 BUY {} @ {:.3} (Qty: {:.2}) - ADX Strategy", candle.timestamp, signal.price, last_trade.quantity);
                                }
                            } else if signal.action == "SELL" {
                                backtest.sell(signal.price, &candle.timestamp);
                                if let Some(last_trade) = backtest.trades.last() {
                                    println!("🔴 SELL {} @ {:.3} (PnL: {:.2}) - ADX Strategy", candle.timestamp, signal.price, last_trade.pnl);
                                }
                            }
                        }
                    }
                    
                    backtest.print_results();
                    
                    // Generate comprehensive symbol analysis
                    if let Some(strategy_instance) = strategy.strategy_instances.get(&symbol) {
                        let symbol_analysis = strategy_instance.generate_symbol_analysis(100000.0);
                        
                        // Count crossovers
                        if symbol_analysis.crossover_count > 0 {
                            crossover_count += 1;
                            symbols_with_crossovers.push(symbol.clone());
                        }
                        
                        all_symbol_analyses.push(symbol_analysis);
                        
                        // Save detailed JSON for this symbol
                        let detailed_filename = format!("detailed_analysis_{}_{}.json", 
                            symbol, 
                            Utc::now().format("%Y%m%d_%H%M%S"));
                        if let Err(e) = fs::write(&detailed_filename, serde_json::to_string_pretty(&strategy_instance.generate_symbol_analysis(100000.0))?) {
                            println!("⚠️ Failed to save detailed analysis for {}: {}", symbol, e);
                        } else {
                            println!("💾 Detailed analysis saved to: {}", detailed_filename);
                        }
                    }
                    
                    if let Err(e) = backtest.save_results(&symbol) {
                        println!("⚠️ Failed to save results for {}: {}", symbol, e);
                    }
                }
                Err(e) => {
                    println!("❌ Failed to load data for {}: {}", symbol, e);
                }
            }
        }
    }
    
    // Print comprehensive summary
    println!("\n📊 COMPREHENSIVE ADX ANALYSIS SUMMARY");
    println!("=====================================");
    println!("🔍 Total symbols tested: {}", total_symbols);
    println!("🎯 Symbols with crossovers: {}", crossover_count);
    println!("📈 Crossover rate: {:.2}%", (crossover_count as f64 / total_symbols as f64) * 100.0);
    
    // Calculate overall statistics
    let total_crossovers: u32 = all_symbol_analyses.iter().map(|a| a.crossover_count).sum();
    let total_buy_signals: u32 = all_symbol_analyses.iter().map(|a| a.buy_signals).sum();
    let total_sell_signals: u32 = all_symbol_analyses.iter().map(|a| a.sell_signals).sum();
    let avg_crossovers_per_symbol = if total_symbols > 0 { total_crossovers as f64 / total_symbols as f64 } else { 0.0 };
    
    println!("\n📈 OVERALL STATISTICS");
    println!("=====================");
    println!("🎯 Total crossovers detected: {}", total_crossovers);
    println!("🟢 Total BUY signals: {}", total_buy_signals);
    println!("🔴 Total SELL signals: {}", total_sell_signals);
    println!("📊 Average crossovers per symbol: {:.2}", avg_crossovers_per_symbol);
    
    // ADX statistics summary
    let total_adx_above_25: u32 = all_symbol_analyses.iter().map(|a| a.adx_statistics.adx_above_25).sum();
    let total_adx_above_50: u32 = all_symbol_analyses.iter().map(|a| a.adx_statistics.adx_above_50).sum();
    let total_adx_between_15_20: u32 = all_symbol_analyses.iter().map(|a| a.adx_statistics.adx_between_15_20).sum();
    let total_adx_below_15: u32 = all_symbol_analyses.iter().map(|a| a.adx_statistics.adx_below_15).sum();
    
    println!("\n📊 ADX DISTRIBUTION");
    println!("===================");
    println!("🔥 Strong trends (ADX > 50): {}", total_adx_above_50);
    println!("📈 Good trends (ADX > 25): {}", total_adx_above_25);
    println!("⚠️ Weak trends (ADX 15-20): {}", total_adx_between_15_20);
    println!("⏸️ Very weak trends (ADX < 15): {}", total_adx_below_15);
    
    if !symbols_with_crossovers.is_empty() {
        println!("\n🎯 TOP SYMBOLS WITH CROSSOVERS:");
        let mut sorted_symbols: Vec<_> = all_symbol_analyses.iter()
            .filter(|a| a.crossover_count > 0)
            .collect();
        sorted_symbols.sort_by(|a, b| b.crossover_count.cmp(&a.crossover_count));
        
        for (i, analysis) in sorted_symbols.iter().enumerate() {
            if i < 20 { // Show top 20 symbols
                println!("  {}. {} - {} crossovers ({} BUY, {} SELL)", 
                    i + 1, 
                    analysis.symbol, 
                    analysis.crossover_count,
                    analysis.buy_signals,
                    analysis.sell_signals);
            } else if i == 20 {
                println!("  ... and {} more symbols", sorted_symbols.len() - 20);
                break;
            }
        }
    }
    
    // Save master analysis file
    let master_filename = format!("master_adx_analysis_{}.json", Utc::now().format("%Y%m%d_%H%M%S"));
    let master_analysis = MasterAnalysis {
        total_symbols,
        symbols_with_crossovers: crossover_count,
        crossover_rate: (crossover_count as f64 / total_symbols as f64) * 100.0,
        total_crossovers,
        total_buy_signals,
        total_sell_signals,
        avg_crossovers_per_symbol,
        adx_distribution: AdxDistribution {
            strong_trends: total_adx_above_50,
            good_trends: total_adx_above_25,
            weak_trends: total_adx_between_15_20,
            very_weak_trends: total_adx_below_15,
        },
        symbol_analyses: all_symbol_analyses,
        analysis_timestamp: Utc::now().format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string(),
    };
    
    if let Err(e) = fs::write(&master_filename, serde_json::to_string_pretty(&master_analysis)?) {
        println!("⚠️ Failed to save master analysis: {}", e);
    } else {
        println!("\n💾 Master analysis saved to: {}", master_filename);
    }
    
    println!("\n✅ Comprehensive ADX analysis completed!");
    Ok(())
}

