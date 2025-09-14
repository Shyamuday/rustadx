use crate::backtest::models::*;
use crate::simple_adx_strategy::{SimpleADXStrategy, MarketData, TradingSignal as SimpleADXTradingSignal};
use crate::enhanced_error::{TradingError, TradingResult};
use crate::logger::LogCategory;
use std::collections::HashMap;

/// Strategy interface for backtesting
pub trait BacktestStrategy {
    /// Initialize the strategy with configuration
    fn initialize(&mut self, config: &BacktestConfig) -> TradingResult<()>;
    
    /// Process market data and generate signals
    fn process_market_data(&mut self, symbol: &str, market_data: &crate::simple_adx_strategy::MarketData) -> TradingResult<Vec<Trade>>;
    
    /// Get strategy name
    fn name(&self) -> &str;
    
    /// Check if strategy is ready to generate signals
    fn is_ready(&self, symbol: &str) -> bool;
}

/// Simple ADX Strategy implementation for backtesting
pub struct SimpleADXBacktestStrategy {
    strategy: SimpleADXStrategy,
    config: Option<BacktestConfig>,
}

impl SimpleADXBacktestStrategy {
    pub fn new() -> Self {
        Self {
            strategy: SimpleADXStrategy::new(),
            config: None,
        }
    }
}

impl BacktestStrategy for SimpleADXBacktestStrategy {
    fn initialize(&mut self, config: &BacktestConfig) -> TradingResult<()> {
        crate::trading_info!(LogCategory::Backtest, "🚀 Initializing Simple ADX strategy for backtesting");
        
        // Initialize with trading tokens
        let token_mapping = crate::symbol_token_sync::get_symbol_to_token_mapping();
        self.strategy.initialize_with_tokens(token_mapping);
        
        self.config = Some(config.clone());
        Ok(())
    }
    
    fn process_market_data(&mut self, symbol: &str, market_data: &crate::simple_adx_strategy::MarketData) -> TradingResult<Vec<Trade>> {
        // Debug: Log data processing
        crate::trading_info!(LogCategory::Backtest, "🔍 Processing {} at price {:.2}", symbol, market_data.close);
        
        // Add market data to strategy
        self.strategy.add_market_data(symbol, market_data.clone());
        
        // Debug: Check if strategy is ready
        if !self.strategy.is_symbol_tradable(symbol) {
            crate::trading_info!(LogCategory::Backtest, "⚠️ Symbol {} not tradable", symbol);
            return Ok(Vec::new());
        }
        
        // Generate enhanced signals with dynamic parameters
        let adx_signals = self.strategy.generate_enhanced_signals(symbol);
        
        // Debug: Log signal generation
        if !adx_signals.is_empty() {
            crate::trading_info!(LogCategory::Backtest, "📊 Generated {} enhanced signals for {}", adx_signals.len(), symbol);
            for signal in &adx_signals {
                crate::trading_info!(LogCategory::Backtest, "🚀 Signal: {} {} at {:.2} (ADX: {:.2}, +DI: {:.2}, -DI: {:.2})", 
                    signal.action, signal.symbol, signal.price, signal.adx_value, signal.plus_di, signal.minus_di);
            }
        } else {
            crate::trading_info!(LogCategory::Backtest, "❌ No signals generated for {}", symbol);
        }
        
        // Convert to backtest trades
        let mut backtest_trades = Vec::new();
        for signal in adx_signals {
            backtest_trades.push(Trade {
                id: uuid::Uuid::new_v4().to_string(),
                symbol: signal.symbol,
                side: match signal.action.as_str() {
                    "BUY" => TradeSide::Long,
                    "SELL" => TradeSide::Short,
                    _ => continue, // Skip HOLD signals
                },
                entry_time: chrono::Utc::now(), // Will be updated by engine
                exit_time: None,
                entry_price: signal.price,
                exit_price: None,
                quantity: 0.0, // Will be calculated by engine
                commission: 0.0, // Will be calculated by engine
                slippage: 0.0, // Will be calculated by engine
                pnl: 0.0,
                pnl_percentage: 0.0,
                status: TradeStatus::Open,
                exit_reason: None,
                strategy_signals: vec![signal.strategy],
                // Enhanced parameters
                profit_target: signal.profit_target,
                stop_loss: signal.stop_loss,
                max_duration_hours: signal.max_duration_hours,
                position_size: signal.recommended_position_size,
                trend_strength: signal.trend_strength,
                adx_value: signal.adx_value,
                plus_di: signal.plus_di,
                minus_di: signal.minus_di,
            });
        }
        
        Ok(backtest_trades)
    }
    
    fn name(&self) -> &str {
        "enhanced_adx_1h"
    }
    
    fn is_ready(&self, symbol: &str) -> bool {
        self.strategy.is_symbol_tradable(symbol)
    }
}

/// Strategy factory for creating backtest strategies
pub struct StrategyFactory;

impl StrategyFactory {
    /// Create a strategy by name
    pub fn create_strategy(strategy_name: &str) -> TradingResult<Box<dyn BacktestStrategy>> {
        match strategy_name {
            "enhanced_adx_1h" | "enhanced_adx" | "simple_adx_1h" | "simple_adx" => {
                Ok(Box::new(SimpleADXBacktestStrategy::new()))
            }
            _ => Err(TradingError::DataError {
                message: format!("Unknown strategy: {}", strategy_name),
                context: crate::enhanced_error::ErrorContext::new("create_strategy", "strategy_factory"),
            })
        }
    }
    
    /// Get list of available strategies
    pub fn available_strategies() -> Vec<String> {
        vec![
            "enhanced_adx_1h".to_string(),
            "enhanced_adx".to_string(),
            "simple_adx_1h".to_string(),
            "simple_adx".to_string(),
        ]
    }
}

/// Convert SimpleADXStrategy signals to backtest trades
impl From<SimpleADXTradingSignal> for Trade {
    fn from(signal: SimpleADXTradingSignal) -> Self {
        Trade {
            id: uuid::Uuid::new_v4().to_string(),
            symbol: signal.symbol,
            side: match signal.action.as_str() {
                "BUY" => TradeSide::Long,
                "SELL" => TradeSide::Short,
                _ => TradeSide::Long, // Default to Long for HOLD
            },
            entry_time: chrono::Utc::now(),
            exit_time: None,
            entry_price: signal.price,
            exit_price: None,
            quantity: 0.0,
            commission: 0.0,
            slippage: 0.0,
            pnl: 0.0,
            pnl_percentage: 0.0,
            status: TradeStatus::Open,
            exit_reason: None,
            strategy_signals: vec![signal.strategy],
            
            // Enhanced parameters from signal
            profit_target: signal.profit_target,
            stop_loss: signal.stop_loss,
            max_duration_hours: signal.max_duration_hours,
            position_size: signal.recommended_position_size,
            trend_strength: signal.trend_strength,
            adx_value: signal.adx_value,
            plus_di: signal.plus_di,
            minus_di: signal.minus_di,
        }
    }
}
