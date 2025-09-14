// Removed backtest_models dependency - use local models instead
use crate::data_models::CandleData;
use anyhow::Result;

// Local type definitions for missing types
#[derive(Debug, Clone)]
pub struct DynamicLevels {
    pub stop_loss: f64,
    pub take_profit: f64,
    pub trailing_stop: f64,
    pub position_size: f64,
    pub risk_percentage: f64,
    pub atr: f64,
    pub volatility_percentage: f64,
    pub trend_strength: f64,
    pub support_level: f64,
    pub resistance_level: f64,
    pub risk_reward_ratio: f64,
}

#[derive(Debug, Clone)]
pub struct SupportResistance {
    pub support: f64,
    pub resistance: f64,
    pub confidence: f64,
    pub strength: f64,
}

#[derive(Debug, Clone)]
pub struct MarketConditions {
    pub market_sentiment: String,
    pub volatility: f64,
    pub trend_direction: String,
    pub volume_profile: String,
    pub market_hours: bool,
}

/// Dynamic Risk Manager that calculates stop loss and take profit based on market conditions
#[derive(Debug, Clone)]
pub struct DynamicRiskManager {
    // Volatility calculation parameters
    atr_period: usize,
    volatility_lookback: usize,
    
    // Risk calculation parameters
    base_risk_percentage: f64,
    max_risk_percentage: f64,
    min_risk_percentage: f64,
    
    // Dynamic multipliers
    volatility_multiplier: f64,
    trend_strength_multiplier: f64,
    support_resistance_multiplier: f64,
    
    // Time-based parameters
    max_trade_duration_hours: u64,
    min_trade_duration_hours: u64,
}

impl DynamicRiskManager {
    pub fn new() -> Self {
        Self {
            atr_period: 14,
            volatility_lookback: 20,
            base_risk_percentage: 0.02, // 2% base risk
            max_risk_percentage: 0.05,  // 5% maximum risk
            min_risk_percentage: 0.005, // 0.5% minimum risk
            volatility_multiplier: 1.5,
            trend_strength_multiplier: 1.2,
            support_resistance_multiplier: 1.3,
            max_trade_duration_hours: 24,
            min_trade_duration_hours: 1,
        }
    }

    /// Calculate dynamic stop loss and take profit based on market conditions
    pub fn calculate_dynamic_levels(
        &self,
        entry_price: f64,
        action: &str,
        candles: &[CandleData],
        _current_candle: &CandleData,
        market_conditions: &MarketConditions,
    ) -> Result<DynamicLevels> {
        // Calculate ATR for volatility-based stop loss
        let atr = crate::core_utils::MathUtils::calculate_atr(candles, self.atr_period)
            .map_err(|e| anyhow::anyhow!("ATR calculation failed: {}", e))?;
        
        // Calculate volatility percentage
        let volatility_pct = (atr / entry_price) * 100.0;
        
        // Calculate trend strength
        let trend_strength = self.calculate_trend_strength(candles)?;
        
        // Calculate support/resistance levels
        let support_resistance = self.calculate_support_resistance(candles, entry_price)?;
        
        // Calculate dynamic risk percentage
        let dynamic_risk_pct = self.calculate_dynamic_risk_percentage(
            volatility_pct,
            trend_strength,
            &support_resistance,
            market_conditions,
        )?;
        
        // Calculate stop loss level
        let stop_loss = self.calculate_stop_loss(
            entry_price,
            action,
            atr,
            dynamic_risk_pct,
            &support_resistance,
        )?;
        
        // Calculate take profit level
        let take_profit = self.calculate_take_profit(
            entry_price,
            action,
            atr,
            dynamic_risk_pct,
            trend_strength,
            &support_resistance,
        )?;
        
        // Calculate position size based on dynamic risk
        let position_size = self.calculate_position_size(
            entry_price,
            stop_loss,
            dynamic_risk_pct,
        )?;
        
        Ok(DynamicLevels {
            stop_loss,
            take_profit,
            position_size: position_size as f64,
            risk_percentage: dynamic_risk_pct,
            atr,
            volatility_percentage: volatility_pct,
            trend_strength,
            support_level: support_resistance.support,
            resistance_level: support_resistance.resistance,
            risk_reward_ratio: (take_profit - entry_price).abs() / (entry_price - stop_loss).abs(),
            trailing_stop: 0.0, // Default value
        })
    }

    /// Calculate ATR using core_utils
    fn calculate_atr(&self, candles: &[CandleData]) -> Result<f64> {
        if candles.len() < self.atr_period {
            return Ok(0.0);
        }

        crate::core_utils::MathUtils::calculate_atr(candles, self.atr_period)
            .map_err(|e| anyhow::anyhow!("ATR calculation failed: {}", e))
    }

    /// Calculate trend strength using multiple indicators
    fn calculate_trend_strength(&self, candles: &[CandleData]) -> Result<f64> {
        if candles.len() < 20 {
            return Ok(0.5); // Neutral trend
        }

        let recent_candles = &candles[candles.len() - 20..];
        
        // Calculate price momentum
        let price_change = (recent_candles.last().unwrap().close - recent_candles[0].close) / recent_candles[0].close;
        
        // Calculate moving average slope using core_utils
        let prices: Vec<f64> = recent_candles.iter().map(|c| c.close).collect();
        let sma_short = if prices.len() >= 5 {
            crate::core_utils::MathUtils::calculate_sma(&prices, 5)
                .map_err(|e| anyhow::anyhow!("SMA calculation failed: {}", e))?
        } else {
            recent_candles.last().unwrap().close
        };
        let sma_long = if prices.len() >= 15 {
            crate::core_utils::MathUtils::calculate_sma(&prices, 15)
                .map_err(|e| anyhow::anyhow!("SMA calculation failed: {}", e))?
        } else {
            recent_candles.last().unwrap().close
        };
        let ma_slope = (sma_short - sma_long) / sma_long;
        
        // Calculate RSI for trend confirmation using core_utils
        let rsi = if prices.len() >= 15 {
            crate::core_utils::MathUtils::calculate_rsi(&prices, 14)
                .map_err(|e| anyhow::anyhow!("RSI calculation failed: {}", e))?
        } else {
            50.0
        };
        let rsi_momentum = if rsi > 50.0 {
            (rsi - 50.0) / 50.0
        } else {
            (50.0 - rsi) / 50.0
        };
        
        // Combine indicators (0.0 = weak trend, 1.0 = strong trend)
        let trend_strength = (price_change.abs() * 0.4 + ma_slope.abs() * 0.3 + rsi_momentum * 0.3)
            .min(1.0)
            .max(0.0);
        
        Ok(trend_strength)
    }

    /// Calculate support and resistance levels
    fn calculate_support_resistance(&self, candles: &[CandleData], current_price: f64) -> Result<SupportResistance> {
        if candles.len() < 10 {
            return Ok(SupportResistance {
                support: current_price * 0.98,
                resistance: current_price * 1.02,
                strength: 0.5,
                confidence: 0.5, // Default confidence
            });
        }

        let recent_candles = &candles[candles.len() - 20..];
        let mut highs = recent_candles.iter().map(|c| c.high).collect::<Vec<_>>();
        let mut lows = recent_candles.iter().map(|c| c.low).collect::<Vec<_>>();
        
        highs.sort_by(|a, b| a.partial_cmp(b).unwrap());
        lows.sort_by(|a, b| a.partial_cmp(b).unwrap());
        
        // Find resistance (top 20% of highs)
        let resistance_idx = (highs.len() as f64 * 0.8) as usize;
        let resistance = highs[resistance_idx];
        
        // Find support (bottom 20% of lows)
        let support_idx = (lows.len() as f64 * 0.2) as usize;
        let support = lows[support_idx];
        
        // Calculate strength based on how close current price is to levels
        let support_strength = if current_price > support {
            ((current_price - support) / (resistance - support)).min(1.0)
        } else {
            0.0
        };
        
        Ok(SupportResistance {
            support,
            resistance,
            strength: support_strength,
            confidence: support_strength, // Use strength as confidence for now
        })
    }

    /// Calculate dynamic risk percentage based on market conditions
    fn calculate_dynamic_risk_percentage(
        &self,
        volatility_pct: f64,
        trend_strength: f64,
        support_resistance: &SupportResistance,
        market_conditions: &MarketConditions,
    ) -> Result<f64> {
        let mut risk_pct = self.base_risk_percentage;
        
        // Adjust for volatility
        if volatility_pct > 3.0 {
            // High volatility - reduce risk
            risk_pct *= 0.7;
        } else if volatility_pct < 1.0 {
            // Low volatility - can increase risk slightly
            risk_pct *= 1.2;
        }
        
        // Adjust for trend strength
        if trend_strength > 0.7 {
            // Strong trend - can take more risk
            risk_pct *= self.trend_strength_multiplier;
        } else if trend_strength < 0.3 {
            // Weak trend - reduce risk
            risk_pct *= 0.8;
        }
        
        // Adjust for support/resistance proximity
        if support_resistance.strength > 0.8 {
            // Near resistance - reduce risk
            risk_pct *= 0.9;
        } else if support_resistance.strength < 0.2 {
            // Near support - can take more risk
            risk_pct *= 1.1;
        }
        
        // Adjust for market conditions
        match market_conditions.market_sentiment.as_str() {
            "BULLISH" => risk_pct *= 1.1,
            "BEARISH" => risk_pct *= 0.9,
            "VOLATILE" => risk_pct *= 0.8,
            _ => {}
        }
        
        // Ensure within bounds
        risk_pct = risk_pct.max(self.min_risk_percentage).min(self.max_risk_percentage);
        
        Ok(risk_pct)
    }

    /// Calculate dynamic stop loss level
    fn calculate_stop_loss(
        &self,
        entry_price: f64,
        action: &str,
        atr: f64,
        risk_pct: f64,
        support_resistance: &SupportResistance,
    ) -> Result<f64> {
        // Base stop loss using ATR
        let atr_stop_distance = atr * 2.0; // 2x ATR
        
        // Percentage-based stop loss
        let pct_stop_distance = entry_price * risk_pct;
        
        // Support/resistance based stop loss
        let sr_stop_distance = if action == "BUY" {
            (entry_price - support_resistance.support) * 0.5
        } else {
            (support_resistance.resistance - entry_price) * 0.5
        };
        
        // Use the most conservative (closest to entry) stop loss
        let stop_distance = atr_stop_distance.min(pct_stop_distance).min(sr_stop_distance);
        
        let _stop_loss = if action == "BUY" {
            entry_price - stop_distance
        } else {
            entry_price + stop_distance
        };
        
        // Ensure stop loss is reasonable (not too close or too far)
        let min_stop_distance = entry_price * 0.005; // 0.5% minimum
        let max_stop_distance = entry_price * 0.1;   // 10% maximum
        
        let final_stop_distance = stop_distance.max(min_stop_distance).min(max_stop_distance);
        
        Ok(if action == "BUY" {
            entry_price - final_stop_distance
        } else {
            entry_price + final_stop_distance
        })
    }

    /// Calculate dynamic take profit level
    fn calculate_take_profit(
        &self,
        entry_price: f64,
        action: &str,
        atr: f64,
        risk_pct: f64,
        trend_strength: f64,
        support_resistance: &SupportResistance,
    ) -> Result<f64> {
        // Base take profit using risk-reward ratio
        let base_risk_reward = 2.0; // 2:1 risk-reward ratio
        let base_tp_distance = (entry_price * risk_pct) * base_risk_reward;
        
        // ATR-based take profit
        let atr_tp_distance = atr * 3.0; // 3x ATR
        
        // Support/resistance based take profit
        let sr_tp_distance = if action == "BUY" {
            (support_resistance.resistance - entry_price) * 0.8
        } else {
            (entry_price - support_resistance.support) * 0.8
        };
        
        // Adjust for trend strength
        let trend_multiplier = 1.0 + (trend_strength * 0.5); // 1.0 to 1.5x
        
        // Use the most appropriate take profit
        let tp_distance = base_tp_distance.max(atr_tp_distance).min(sr_tp_distance) * trend_multiplier;
        
        let _take_profit = if action == "BUY" {
            entry_price + tp_distance
        } else {
            entry_price - tp_distance
        };
        
        // Ensure take profit is reasonable
        let min_tp_distance = entry_price * 0.01; // 1% minimum
        let max_tp_distance = entry_price * 0.2;  // 20% maximum
        
        let final_tp_distance = tp_distance.max(min_tp_distance).min(max_tp_distance);
        
        Ok(if action == "BUY" {
            entry_price + final_tp_distance
        } else {
            entry_price - final_tp_distance
        })
    }

    /// Calculate position size based on dynamic risk
    fn calculate_position_size(&self, entry_price: f64, stop_loss: f64, risk_pct: f64) -> Result<u64> {
        let stop_distance = (entry_price - stop_loss).abs();
        let risk_amount = entry_price * risk_pct;
        let position_size = (risk_amount / stop_distance) as u64;
        
        // Cap position size
        Ok(position_size.min(1000))
    }

    /* DISABLED - needs CompleteTrade type
    /// Check if trade should be closed based on dynamic conditions
    pub fn should_close_trade(
        &self,
        trade: &CompleteTrade,
        current_candle: &CandleData,
        current_time: DateTime<Utc>,
        market_conditions: &MarketConditions,
    ) -> Option<String> {
        if let Some(entry) = &trade.entry {
            let current_price = current_candle.close;
            let price_diff = if entry.action == "BUY" {
                current_price - entry.entry_price
            } else {
                entry.entry_price - current_price
            };
            
            let pnl_percentage = (price_diff / entry.entry_price) * 100.0;
            
            // Check if we hit the dynamic stop loss or take profit
            if let Some(exit) = &trade.exit {
                // Trade already closed
                return None;
            }
            
            // Check for trailing stop loss (if implemented)
            if self.should_trail_stop_loss(trade, current_price, market_conditions) {
                return Some("TRAILING_STOP_LOSS".to_string());
            }
            
            // Check for time-based exit
            if self.should_exit_by_time(trade, current_time) {
                return Some("TIME_EXIT".to_string());
            }
            
            // Check for market condition changes
            if self.should_exit_by_market_conditions(trade, market_conditions) {
                return Some("MARKET_CONDITION_CHANGE".to_string());
            }
        }
        
        None
    }

    /// Check if trailing stop loss should be triggered
    fn should_trail_stop_loss(&self, trade: &CompleteTrade, current_price: f64, market_conditions: &MarketConditions) -> bool {
        // Implement trailing stop logic based on ATR and market conditions
        // This is a simplified version - in practice, you'd want more sophisticated logic
        if let Some(entry) = &trade.entry {
            let price_diff = if entry.action == "BUY" {
                current_price - entry.entry_price
            } else {
                entry.entry_price - current_price
            };
            
            let pnl_percentage = (price_diff / entry.entry_price) * 100.0;
            
            // If we're in profit and market conditions change, consider trailing stop
            if pnl_percentage > 2.0 && market_conditions.market_sentiment == "VOLATILE" {
                return true;
            }
        }
        
        false
    }

    /// Check if trade should be closed by time
    fn should_exit_by_time(&self, trade: &CompleteTrade, current_time: DateTime<Utc>) -> bool {
        if let Some(entry) = &trade.entry {
            let trade_duration = current_time.signed_duration_since(entry.entry_time);
            let hours = trade_duration.num_hours();
            
            return hours >= self.max_trade_duration_hours as i64;
        }
        
        false
    }

    /// Check if trade should be closed due to market condition changes
    fn should_exit_by_market_conditions(&self, trade: &CompleteTrade, market_conditions: &MarketConditions) -> bool {
        // Implement logic to close trades when market conditions become unfavorable
        // This could be based on volatility spikes, trend reversals, etc.
        market_conditions.market_sentiment == "CRISIS" || market_conditions.volatility > 5.0
    }

    // Mathematical functions removed - use crate::core_utils::MathUtils directly
}

/// Dynamic levels calculated by the risk manager
#[derive(Debug, Clone)]
pub struct DynamicLevels {
    pub stop_loss: f64,
    pub take_profit: f64,
    pub position_size: u64,
    pub risk_percentage: f64,
    pub atr: f64,
    pub volatility_percentage: f64,
    pub trend_strength: f64,
    pub support_level: f64,
    pub resistance_level: f64,
    pub risk_reward_ratio: f64,
}

/// Support and resistance levels
#[derive(Debug, Clone)]
pub struct SupportResistance {
    pub support: f64,
    pub resistance: f64,
    pub strength: f64,
}

/// Market conditions for dynamic risk calculation
#[derive(Debug, Clone)]
*/

}
