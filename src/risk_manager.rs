use crate::models::{TradingSignal, TradingConfig, Position, Order};
use crate::enhanced_error::{TradingError, ErrorContext, TradingResult};
use crate::logger::LogCategory;
use std::collections::HashMap;

pub struct RiskManager {
    config: TradingConfig,
    daily_trades: u32,
    daily_pnl: f64,
    positions: HashMap<u64, Position>,
    orders_today: Vec<Order>,
}

impl RiskManager {
    pub fn new(config: TradingConfig) -> Self {
        Self {
            config,
            daily_trades: 0,
            daily_pnl: 0.0,
            positions: HashMap::new(),
            orders_today: Vec::new(),
        }
    }

    pub fn validate_signal(&self, signal: &TradingSignal) -> TradingResult<bool> {
        if !self.config.trading_enabled {
            crate::trading_warn!(LogCategory::Risk, "Trading is disabled");
            return Ok(false);
        }

        // Check daily trade limit
        if self.daily_trades >= self.config.max_daily_trades {
            crate::trading_warn!(LogCategory::Risk, "Daily trade limit reached: {}/{}", self.daily_trades, self.config.max_daily_trades);
            return Ok(false);
        }

        // Check daily loss limit
        if self.daily_pnl <= -self.config.max_daily_loss {
            crate::trading_warn!(LogCategory::Risk, "Daily loss limit reached: {:.2}", self.daily_pnl);
            return Ok(false);
        }

        match signal {
            TradingSignal::Buy { instrument_token, quantity, .. } => {
                self.validate_buy_signal(*instrument_token, *quantity)?;
            }
            TradingSignal::Sell { instrument_token, quantity, .. } => {
                self.validate_sell_signal(*instrument_token, *quantity)?;
            }
            TradingSignal::Hold { .. } => {
                // Hold signals are always valid
            }
        }

        Ok(true)
    }

    fn validate_buy_signal(&self, instrument_token: u64, quantity: u64) -> TradingResult<()> {
        // Check if we already have a position
        if let Some(position) = self.positions.get(&instrument_token) {
            if position.quantity > 0 {
            crate::trading_warn!(LogCategory::Risk, "Already have long position in token {}", instrument_token);
            return Err(TradingError::RiskError {
                message: "Already have long position".to_string(),
                context: ErrorContext::new("validate_buy_signal", "risk_manager"),
            });
            }
        }

        // Calculate position size
        let position_value = quantity as f64 * 100.0; // Assuming 100 is the price per unit
        if position_value > self.config.max_position_size {
            crate::trading_warn!(LogCategory::Risk, "Position size too large: {:.2} > {:.2}", position_value, self.config.max_position_size);
            return Err(TradingError::RiskError {
                message: "Position size exceeds limit".to_string(),
                context: ErrorContext::new("validate_buy_signal", "risk_manager"),
            });
        }

        Ok(())
    }

    fn validate_sell_signal(&self, instrument_token: u64, quantity: u64) -> TradingResult<()> {
        // Check if we have a position to sell
        if let Some(position) = self.positions.get(&instrument_token) {
            if position.quantity < quantity as u64 {
                crate::trading_warn!(LogCategory::Risk, "Insufficient position to sell: have {}, trying to sell {}", position.quantity, quantity);
                return Err(TradingError::RiskError {
                    message: "Insufficient position to sell".to_string(),
                    context: ErrorContext::new("validate_sell_signal", "risk_manager"),
                });
            }
        } else {
            crate::trading_warn!(LogCategory::Risk, "No position found for token {}", instrument_token);
            return Err(TradingError::RiskError {
                message: "No position to sell".to_string(),
                context: ErrorContext::new("validate_sell_signal", "risk_manager"),
            });
        }

        Ok(())
    }

    pub fn calculate_position_size(&self, signal: &TradingSignal, current_price: f64) -> u64 {
        let base_quantity = match signal {
            TradingSignal::Buy { quantity, .. } | TradingSignal::Sell { quantity, .. } => *quantity,
            TradingSignal::Hold { .. } => 0,
        };

        if base_quantity == 0 {
            return 0;
        }

        // Calculate position size based on risk per trade
        let account_value = 100000.0; // This should come from account balance
        let risk_amount = account_value * self.config.risk_per_trade;
        let stop_loss_price = current_price * (1.0 - self.config.stop_loss_percentage);
        let risk_per_share = current_price - stop_loss_price;
        
        if risk_per_share <= 0.0 {
            return base_quantity;
        }

        let calculated_quantity = (risk_amount / risk_per_share) as u64;
        let max_quantity = (self.config.max_position_size / current_price) as u64;
        
        std::cmp::min(calculated_quantity, max_quantity)
    }

    pub fn calculate_stop_loss(&self, entry_price: f64, is_long: bool) -> f64 {
        if is_long {
            entry_price * (1.0 - self.config.stop_loss_percentage)
        } else {
            entry_price * (1.0 + self.config.stop_loss_percentage)
        }
    }

    pub fn calculate_take_profit(&self, entry_price: f64, is_long: bool) -> f64 {
        if is_long {
            entry_price * (1.0 + self.config.take_profit_percentage)
        } else {
            entry_price * (1.0 - self.config.take_profit_percentage)
        }
    }

    pub fn update_position(&mut self, position: Position) {
        self.positions.insert(position.instrument_token, position);
    }

    pub fn update_daily_pnl(&mut self, pnl: f64) {
        self.daily_pnl += pnl;
        crate::trading_info!(LogCategory::Risk, "Daily PnL updated: {:.2}", self.daily_pnl);
    }

    pub fn increment_daily_trades(&mut self) {
        self.daily_trades += 1;
        crate::trading_info!(LogCategory::Risk, "Daily trades: {}/{}", self.daily_trades, self.config.max_daily_trades);
    }

    pub fn add_order(&mut self, order: Order) {
        self.orders_today.push(order);
    }

    pub fn reset_daily_counters(&mut self) {
        self.daily_trades = 0;
        self.daily_pnl = 0.0;
        self.orders_today.clear();
        crate::trading_info!(LogCategory::Risk, "Daily counters reset");
    }

    pub fn get_daily_stats(&self) -> (u32, f64) {
        (self.daily_trades, self.daily_pnl)
    }

    pub fn is_risk_ok(&self) -> bool {
        self.daily_trades < self.config.max_daily_trades && 
        self.daily_pnl > -self.config.max_daily_loss &&
        self.config.trading_enabled
    }

    pub fn get_risk_status(&self) -> String {
        format!(
            "Trades: {}/{}, PnL: {:.2}, Risk OK: {}",
            self.daily_trades,
            self.config.max_daily_trades,
            self.daily_pnl,
            self.is_risk_ok()
        )
    }
}
