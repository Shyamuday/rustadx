use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use chrono::{DateTime, Utc};

/// Enhanced ADX Trading Strategy with Dynamic Parameters
/// Based on comprehensive analysis of 827 symbols and 1,611 crossovers
#[derive(Debug, Clone)]
pub struct EnhancedADXStrategy {
    // Core ADX parameters
    adx_period: usize,
    adx_threshold: f64,
    
    // Dynamic parameters based on ADX strength
    strong_trend_threshold: f64,  // ADX > 50
    good_trend_threshold: f64,    // ADX 25-50
    
    // Risk management
    max_position_size: f64,       // Maximum % of capital per trade
    max_daily_trades: u32,        // Risk control
    
    // Strategy state
    active_positions: HashMap<String, Position>,
    daily_trade_count: u32,
    last_reset_date: String,
    
    // Performance tracking
    total_trades: u32,
    winning_trades: u32,
    total_pnl: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Position {
    pub symbol: String,
    pub entry_price: f64,
    pub entry_time: DateTime<Utc>,
    pub quantity: f64,
    pub position_type: PositionType,
    pub adx_at_entry: f64,
    pub profit_target: f64,
    pub stop_loss: f64,
    pub max_duration_hours: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PositionType {
    Long,
    Short,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradingSignal {
    pub symbol: String,
    pub signal_type: SignalType,
    pub price: f64,
    pub timestamp: DateTime<Utc>,
    pub adx_value: f64,
    pub plus_di: f64,
    pub minus_di: f64,
    pub confidence: f64,           // 0.0 to 1.0
    pub recommended_position_size: f64,
    pub profit_target: f64,
    pub stop_loss: f64,
    pub max_duration_hours: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SignalType {
    Buy,
    Sell,
    NoTrade,
}

#[derive(Debug, Clone)]
pub struct MarketData {
    pub symbol: String,
    pub timestamp: DateTime<Utc>,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: u64,
}

impl EnhancedADXStrategy {
    /// Create new enhanced ADX strategy with optimal parameters
    pub fn new() -> Self {
        Self {
            adx_period: 14,
            adx_threshold: 25.0,           // Minimum ADX for trading
            strong_trend_threshold: 50.0,  // Strong trend threshold
            good_trend_threshold: 25.0,    // Good trend threshold
            
            max_position_size: 0.15,       // 15% max per trade
            max_daily_trades: 10,          // Risk control
            
            active_positions: HashMap::new(),
            daily_trade_count: 0,
            last_reset_date: Utc::now().format("%Y-%m-%d").to_string(),
            
            total_trades: 0,
            winning_trades: 0,
            total_pnl: 0.0,
        }
    }
    
    /// Process market data and generate trading signals
    pub fn process_market_data(&mut self, data: &MarketData) -> Option<TradingSignal> {
        // Reset daily trade count if new day
        self.reset_daily_count_if_needed();
        
        // Check if we can take new positions
        if self.daily_trade_count >= self.max_daily_trades {
            return None;
        }
        
        // Calculate ADX values
        let adx_calculation = self.calculate_adx_values(data);
        
        if adx_calculation.is_none() {
            return None;
        }
        
        let (adx, plus_di, minus_di) = adx_calculation.unwrap();
        
        // Check if ADX meets minimum threshold
        if adx < self.adx_threshold {
            return None;
        }
        
        // Generate signal based on crossover
        let signal_type = self.detect_crossover(plus_di, minus_di);
        
        if matches!(signal_type, SignalType::NoTrade) {
            return None;
        }
        
        // Calculate dynamic parameters based on ADX strength
        let trend_strength = self.classify_trend_strength(adx);
        let parameters = self.get_dynamic_parameters(trend_strength, data);
        
        // Check if we already have a position in this symbol
        if self.active_positions.contains_key(&data.symbol) {
            return None;
        }
        
        // Calculate confidence score
        let confidence = self.calculate_confidence(adx, plus_di, minus_di, data);
        
        // Only trade if confidence is high enough
        if confidence < 0.6 {
            return None;
        }
        
        // Create trading signal
        Some(TradingSignal {
            symbol: data.symbol.clone(),
            signal_type,
            price: data.close,
            timestamp: data.timestamp,
            adx_value: adx,
            plus_di,
            minus_di,
            confidence,
            recommended_position_size: parameters.position_size,
            profit_target: parameters.profit_target,
            stop_loss: parameters.stop_loss,
            max_duration_hours: parameters.max_duration_hours,
        })
    }
    
    /// Execute a trading signal
    pub fn execute_signal(&mut self, signal: &TradingSignal, available_capital: f64) -> Option<Position> {
        // Calculate position size
        let position_value = available_capital * signal.recommended_position_size;
        let quantity = position_value / signal.price;
        
        // Create position
        let position = Position {
            symbol: signal.symbol.clone(),
            entry_price: signal.price,
            entry_time: signal.timestamp,
            quantity,
            position_type: match signal.signal_type {
                SignalType::Buy => PositionType::Long,
                SignalType::Sell => PositionType::Short,
                SignalType::NoTrade => return None,
            },
            adx_at_entry: signal.adx_value,
            profit_target: signal.profit_target,
            stop_loss: signal.stop_loss,
            max_duration_hours: signal.max_duration_hours,
        };
        
        // Add to active positions
        self.active_positions.insert(signal.symbol.clone(), position.clone());
        self.daily_trade_count += 1;
        self.total_trades += 1;
        
        Some(position)
    }
    
    /// Check if any positions should be closed
    pub fn check_exit_conditions(&mut self, data: &MarketData) -> Vec<String> {
        let mut positions_to_close = Vec::new();
        
        if let Some(position) = self.active_positions.get(&data.symbol) {
            let current_price = data.close;
            let pnl_percent = self.calculate_pnl_percent(position, current_price);
            let hours_held = self.calculate_hours_held(position);
            
            // Check exit conditions
            let should_exit = 
                // Profit target hit
                pnl_percent >= position.profit_target ||
                // Stop loss hit
                pnl_percent <= -position.stop_loss ||
                // Time-based exit
                hours_held >= position.max_duration_hours ||
                // ADX weakening (for strong trends)
                (position.adx_at_entry > 50.0 && self.is_adx_weakening(data));
            
            if should_exit {
                positions_to_close.push(data.symbol.clone());
            }
        }
        
        positions_to_close
    }
    
    /// Close a position and update performance metrics
    pub fn close_position(&mut self, symbol: &str, exit_price: f64, exit_time: DateTime<Utc>) -> Option<f64> {
        if let Some(position) = self.active_positions.remove(symbol) {
            let pnl = self.calculate_pnl(&position, exit_price);
            self.total_pnl += pnl;
            
            if pnl > 0.0 {
                self.winning_trades += 1;
            }
            
            Some(pnl)
        } else {
            None
        }
    }
    
    // Private helper methods
    
    fn calculate_adx_values(&self, data: &MarketData) -> Option<(f64, f64, f64)> {
        // This would integrate with your existing ADX calculation
        // For now, returning placeholder values
        // In practice, you'd maintain price history and calculate ADX
        Some((45.0, 30.0, 20.0)) // Placeholder
    }
    
    fn detect_crossover(&self, plus_di: f64, minus_di: f64) -> SignalType {
        // Detect +DI crossing above -DI (BUY) or -DI crossing above +DI (SELL)
        // This is a simplified version - you'd need to track previous values
        if plus_di > minus_di && (plus_di - minus_di) > 5.0 {
            SignalType::Buy
        } else if minus_di > plus_di && (minus_di - plus_di) > 5.0 {
            SignalType::Sell
        } else {
            SignalType::NoTrade
        }
    }
    
    fn classify_trend_strength(&self, adx: f64) -> TrendStrength {
        if adx >= self.strong_trend_threshold {
            TrendStrength::Strong
        } else if adx >= self.good_trend_threshold {
            TrendStrength::Good
        } else {
            TrendStrength::Weak
        }
    }
    
    fn get_dynamic_parameters(&self, trend_strength: TrendStrength, data: &MarketData) -> DynamicParameters {
        match trend_strength {
            TrendStrength::Strong => DynamicParameters {
                position_size: 0.12,           // 12% for strong trends
                profit_target: 0.07,           // 7% profit target
                stop_loss: 0.025,              // 2.5% stop loss
                max_duration_hours: 6,         // 6 hours max
            },
            TrendStrength::Good => DynamicParameters {
                position_size: 0.08,           // 8% for good trends
                profit_target: 0.05,           // 5% profit target
                stop_loss: 0.035,              // 3.5% stop loss
                max_duration_hours: 12,        // 12 hours max
            },
            TrendStrength::Weak => DynamicParameters {
                position_size: 0.05,           // 5% for weak trends
                profit_target: 0.03,           // 3% profit target
                stop_loss: 0.05,               // 5% stop loss
                max_duration_hours: 24,        // 24 hours max
            },
        }
    }
    
    fn calculate_confidence(&self, adx: f64, plus_di: f64, minus_di: f64, data: &MarketData) -> f64 {
        let mut confidence = 0.0;
        
        // ADX strength factor (0.0 to 0.4)
        confidence += (adx / 100.0).min(0.4);
        
        // DI separation factor (0.0 to 0.3)
        let di_separation = (plus_di - minus_di).abs();
        confidence += (di_separation / 50.0).min(0.3);
        
        // Volume factor (0.0 to 0.2)
        // Assuming higher volume = higher confidence
        confidence += 0.2; // Placeholder
        
        // Price range factor (0.0 to 0.1)
        // Avoid penny stocks
        if data.close > 5.0 {
            confidence += 0.1;
        }
        
        confidence.min(1.0)
    }
    
    fn calculate_pnl_percent(&self, position: &Position, current_price: f64) -> f64 {
        match position.position_type {
            PositionType::Long => (current_price - position.entry_price) / position.entry_price,
            PositionType::Short => (position.entry_price - current_price) / position.entry_price,
        }
    }
    
    fn calculate_pnl(&self, position: &Position, exit_price: f64) -> f64 {
        match position.position_type {
            PositionType::Long => (exit_price - position.entry_price) * position.quantity,
            PositionType::Short => (position.entry_price - exit_price) * position.quantity,
        }
    }
    
    fn calculate_hours_held(&self, position: &Position) -> u32 {
        let duration = Utc::now() - position.entry_time;
        duration.num_hours() as u32
    }
    
    fn is_adx_weakening(&self, data: &MarketData) -> bool {
        // Check if ADX is decreasing significantly
        // This would require maintaining ADX history
        false // Placeholder
    }
    
    fn reset_daily_count_if_needed(&mut self) {
        let current_date = Utc::now().format("%Y-%m-%d").to_string();
        if current_date != self.last_reset_date {
            self.daily_trade_count = 0;
            self.last_reset_date = current_date;
        }
    }
    
    // Public getters for monitoring
    pub fn get_active_positions(&self) -> &HashMap<String, Position> {
        &self.active_positions
    }
    
    pub fn get_performance_metrics(&self) -> PerformanceMetrics {
        PerformanceMetrics {
            total_trades: self.total_trades,
            winning_trades: self.winning_trades,
            total_pnl: self.total_pnl,
            win_rate: if self.total_trades > 0 {
                self.winning_trades as f64 / self.total_trades as f64
            } else {
                0.0
            },
            active_positions: self.active_positions.len() as u32,
            daily_trades: self.daily_trade_count,
        }
    }
}

#[derive(Debug, Clone)]
enum TrendStrength {
    Strong,  // ADX > 50
    Good,    // ADX 25-50
    Weak,    // ADX < 25
}

#[derive(Debug, Clone)]
struct DynamicParameters {
    position_size: f64,
    profit_target: f64,
    stop_loss: f64,
    max_duration_hours: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceMetrics {
    pub total_trades: u32,
    pub winning_trades: u32,
    pub total_pnl: f64,
    pub win_rate: f64,
    pub active_positions: u32,
    pub daily_trades: u32,
}

impl Default for EnhancedADXStrategy {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_strategy_creation() {
        let strategy = EnhancedADXStrategy::new();
        assert_eq!(strategy.adx_threshold, 25.0);
        assert_eq!(strategy.max_position_size, 0.15);
    }
    
    #[test]
    fn test_trend_classification() {
        let strategy = EnhancedADXStrategy::new();
        
        // Test strong trend
        let strong_trend = strategy.classify_trend_strength(60.0);
        assert!(matches!(strong_trend, TrendStrength::Strong));
        
        // Test good trend
        let good_trend = strategy.classify_trend_strength(35.0);
        assert!(matches!(good_trend, TrendStrength::Good));
        
        // Test weak trend
        let weak_trend = strategy.classify_trend_strength(20.0);
        assert!(matches!(weak_trend, TrendStrength::Weak));
    }
}
