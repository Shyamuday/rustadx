use crate::data_models::CandleData;
use crate::enhanced_error::{TradingError, ErrorContext, TradingResult};
use crate::logger::LogCategory;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use tokio::sync::RwLock;

/// High-Performance Alternative Trading Strategies with Dynamic Risk Management
#[derive(Debug)]
pub struct AlternativeStrategies {
    /// Strategy configurations with dynamic adaptation
    mean_reversion_config: Arc<RwLock<MeanReversionConfig>>,
    breakout_config: Arc<RwLock<BreakoutConfig>>,
    momentum_config: Arc<RwLock<MomentumConfig>>,
    arbitrage_config: Arc<RwLock<ArbitrageConfig>>,

    /// Advanced position management - per token tracking to prevent duplicates
    active_positions: Arc<RwLock<HashMap<String, Position>>>,
    tokens_with_active_orders: Arc<RwLock<HashSet<u64>>>,

    /// Market state tracking for dynamic parameter adjustment
    market_state: Arc<RwLock<MarketState>>,

    /// Performance tracking with parallel processing support
    strategy_performance: Arc<RwLock<HashMap<String, StrategyMetrics>>>,

    /// Risk management at portfolio level
    portfolio_risk: Arc<RwLock<PortfolioRisk>>,
}

#[derive(Debug, Clone)]
pub struct Position {
    pub strategy: String,
    pub symbol: String,
    pub entry_price: f64,
    pub entry_time: u64,
    pub quantity: u64,
    pub position_type: PositionType,
    pub stop_loss: f64,
    pub take_profit: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum PositionType {
    Long,
    Short,
}

#[derive(Debug, Clone)]
pub struct StrategySignal {
    pub strategy_name: String,
    pub action: SignalAction,
    pub price: f64,
    pub confidence: f64,
    pub timestamp: u64,
    pub reason: String,
    // Dynamic risk management fields
    pub dynamic_stop_loss: Option<f64>,
    pub dynamic_target: Option<f64>,
    pub trailing_stop: Option<f64>,
    pub atr_value: Option<f64>,
    pub position_size_suggestion: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SignalAction {
    Buy,
    Sell,
    Hold,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketState {
    pub volatility_index: f64,
    pub trend_strength: f64,
    pub market_regime: MarketRegime,
    pub average_volume: f64,
    pub last_update: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum MarketRegime {
    Bull,
    Bear,
    Sideways,
    Volatile,
    Calm,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StrategyMetrics {
    pub total_signals: u64,
    pub successful_signals: u64,
    pub total_pnl: f64,
    pub win_rate: f64,
    pub avg_profit: f64,
    pub avg_loss: f64,
    pub max_drawdown: f64,
    pub sharpe_ratio: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortfolioRisk {
    pub max_positions: usize,
    pub max_portfolio_risk: f64,
    pub max_single_position_risk: f64,
    pub current_portfolio_value: f64,
    pub current_risk_exposure: f64,
    pub daily_loss_limit: f64,
    pub current_daily_pnl: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MeanReversionConfig {
    pub bb_period: usize,
    pub bb_std_dev: f64,
    pub rsi_period: usize,
    pub rsi_oversold: f64,
    pub rsi_overbought: f64,
    pub max_holding_period: u32, // hours
    pub min_volume_threshold: u64,
    // Dynamic parameters that adapt to market conditions
    pub adaptive_bb_std_dev: bool,
    pub volatility_adjustment: f64,
    pub market_regime_multiplier: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BreakoutConfig {
    pub consolidation_period: usize,
    pub volume_multiplier: f64,
    pub price_range_threshold: f64,
    pub breakout_confirmation_period: usize,
    pub stop_loss_percent: f64,
    pub take_profit_multiplier: f64,
    // Dynamic parameters
    pub adaptive_volume_threshold: bool,
    pub regime_based_multiplier: f64,
    pub volatility_stop_adjustment: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MomentumConfig {
    pub roc_period: usize,
    pub momentum_threshold: f64,
    pub volume_confirmation: f64,
    pub trend_confirmation_period: usize,
    pub atr_period: usize,
    pub atr_multiplier: f64,
    // Dynamic parameters
    pub adaptive_momentum_threshold: bool,
    pub trend_strength_multiplier: f64,
    pub volume_regime_adjustment: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArbitrageConfig {
    pub spot_futures_spread_threshold: f64,
    pub max_holding_period: u32,
    pub min_spread_volume: u64,
    pub risk_limit_per_trade: f64,
    // Dynamic parameters
    pub adaptive_spread_threshold: bool,
    pub liquidity_multiplier: f64,
}

impl AlternativeStrategies {
    pub fn new() -> Self {
        Self {
            mean_reversion_config: Arc::new(RwLock::new(MeanReversionConfig {
                bb_period: 20,
                bb_std_dev: 2.0,
                rsi_period: 14,
                rsi_oversold: 30.0,
                rsi_overbought: 70.0,
                max_holding_period: 4,
                min_volume_threshold: 100000,
                // Dynamic parameters
                adaptive_bb_std_dev: true,
                volatility_adjustment: 1.0,
                market_regime_multiplier: 1.0,
            })),
            breakout_config: Arc::new(RwLock::new(BreakoutConfig {
                consolidation_period: 10,
                volume_multiplier: 1.5,
                price_range_threshold: 0.02,
                breakout_confirmation_period: 3,
                stop_loss_percent: 0.03,
                take_profit_multiplier: 2.0,
                // Dynamic parameters
                adaptive_volume_threshold: true,
                regime_based_multiplier: 1.0,
                volatility_stop_adjustment: 1.0,
            })),
            momentum_config: Arc::new(RwLock::new(MomentumConfig {
                roc_period: 10,
                momentum_threshold: 0.015,
                volume_confirmation: 1.2,
                trend_confirmation_period: 5,
                atr_period: 14,
                atr_multiplier: 2.0,
                // Dynamic parameters
                adaptive_momentum_threshold: true,
                trend_strength_multiplier: 1.0,
                volume_regime_adjustment: 1.0,
            })),
            arbitrage_config: Arc::new(RwLock::new(ArbitrageConfig {
                spot_futures_spread_threshold: 0.005,
                max_holding_period: 2,
                min_spread_volume: 50000,
                risk_limit_per_trade: 0.02,
                // Dynamic parameters
                adaptive_spread_threshold: true,
                liquidity_multiplier: 1.0,
            })),
            active_positions: Arc::new(RwLock::new(HashMap::new())),
            tokens_with_active_orders: Arc::new(RwLock::new(HashSet::new())),
            market_state: Arc::new(RwLock::new(MarketState {
                volatility_index: 0.0,
                trend_strength: 0.0,
                market_regime: MarketRegime::Sideways,
                average_volume: 0.0,
                last_update: chrono::Utc::now().timestamp() as u64 * 1000,
            })),
            strategy_performance: Arc::new(RwLock::new(HashMap::new())),
            portfolio_risk: Arc::new(RwLock::new(PortfolioRisk {
                max_positions: 20,
                max_portfolio_risk: 0.10, // 10% max risk
                max_single_position_risk: 0.02, // 2% max per position
                current_portfolio_value: 100000.0, // Starting capital
                current_risk_exposure: 0.0,
                daily_loss_limit: 0.05, // 5% daily loss limit
                current_daily_pnl: 0.0,
            })),
        }
    }

    /// High-performance async processing of candles with parallel strategy execution
    pub async fn process_candles_async(&self, symbol: &str, token: u64, candles: &[CandleData]) -> Vec<StrategySignal> {
        // Check if token already has active orders - prevent duplicate signals
        let has_active_order = {
            let tokens_lock = self.tokens_with_active_orders.read().await;
            tokens_lock.contains(&token)
        };

        if has_active_order {
            crate::trading_debug!(LogCategory::Strategy, "⏸️ Skipping {} - token {} has active order", symbol, token);
            return Vec::new();
        }

        // Update market state for dynamic parameter adjustment
        self.update_market_state(candles).await;

        // Parallel signal generation using tokio::join!
        let (mr_signal, breakout_signal, momentum_signal) = tokio::join!(
            self.generate_mean_reversion_signal_async(symbol, candles),
            self.generate_breakout_signal_async(symbol, candles),
            self.generate_momentum_signal_async(symbol, candles)
        );

        let mut signals = Vec::new();

        // Filter and collect valid signals with dynamic risk management
        if let Some(mut signal) = mr_signal {
            if self.validate_signal_risk(&signal, candles).await {
                signal = self.apply_dynamic_target_stop_loss(signal, candles).await;
                signals.push(signal);
            }
        }

        if let Some(mut signal) = breakout_signal {
            if self.validate_signal_risk(&signal, candles).await {
                signal = self.apply_dynamic_target_stop_loss(signal, candles).await;
                signals.push(signal);
            }
        }

        if let Some(mut signal) = momentum_signal {
            if self.validate_signal_risk(&signal, candles).await {
                signal = self.apply_dynamic_target_stop_loss(signal, candles).await;
                signals.push(signal);
            }
        }

        signals
    }

    /// Synchronous version for backward compatibility
    pub async fn process_candles(&self, symbol: &str, token: u64, candles: &[CandleData]) -> Vec<StrategySignal> {
        self.process_candles_async(symbol, token, candles).await
    }

    /// Update market state for dynamic parameter adjustment
    async fn update_market_state(&self, candles: &[CandleData]) {
        if candles.len() < 20 {
            return;
        }

        let mut market_state = self.market_state.write().await;

        // Calculate volatility using ATR
        let atr = self.calculate_atr(candles, 14).unwrap_or(1.0);
        let avg_price = candles.iter().map(|c| c.close).sum::<f64>() / candles.len() as f64;
        market_state.volatility_index = (atr / avg_price) * 100.0;

        // Calculate trend strength
        let recent_prices: Vec<f64> = candles.iter().rev().take(20).map(|c| c.close).collect();
        let trend_slope = self.calculate_trend_slope(&recent_prices);
        market_state.trend_strength = trend_slope.abs() * 1000.0; // Scale for percentage

        // Determine market regime
        market_state.market_regime = self.determine_market_regime(
            market_state.volatility_index,
            market_state.trend_strength
        );

        // Update average volume
        market_state.average_volume = candles.iter().map(|c| c.volume).sum::<u64>() as f64 / candles.len() as f64;
        market_state.last_update = chrono::Utc::now().timestamp() as u64 * 1000;
    }

    /// Determine market regime based on volatility and trend strength
    fn determine_market_regime(&self, volatility: f64, trend_strength: f64) -> MarketRegime {
        if volatility > 3.0 && trend_strength > 2.0 {
            MarketRegime::Volatile
        } else if volatility < 1.0 && trend_strength < 0.5 {
            MarketRegime::Calm
        } else if trend_strength > 1.5 {
            if trend_strength > 0.0 {
                MarketRegime::Bull
            } else {
                MarketRegime::Bear
            }
        } else {
            MarketRegime::Sideways
        }
    }

    /// Calculate trend slope for market regime detection
    fn calculate_trend_slope(&self, prices: &[f64]) -> f64 {
        if prices.len() < 2 {
            return 0.0;
        }

        // Simple linear regression slope
        let n = prices.len() as f64;
        let sum_x: f64 = (0..prices.len()).map(|i| i as f64).sum();
        let sum_y: f64 = prices.iter().sum();
        let sum_xy: f64 = prices.iter().enumerate().map(|(i, &y)| i as f64 * y).sum();
        let sum_xx: f64 = (0..prices.len()).map(|i| (i as f64).powi(2)).sum();

        (n * sum_xy - sum_x * sum_y) / (n * sum_xx - sum_x.powi(2))
    }

    /// Async Mean Reversion Strategy with dynamic parameters
    async fn generate_mean_reversion_signal_async(&self, symbol: &str, candles: &[CandleData]) -> Option<StrategySignal> {
        let config = self.mean_reversion_config.read().await;

        if candles.len() < config.bb_period + config.rsi_period {
            return None;
        }

        let current_candle = candles.last()?;
        let recent_candles = &candles[candles.len().saturating_sub(config.bb_period)..];

        // Get adaptive parameters based on market state
        let market_state = self.market_state.read().await;
        let adaptive_bb_std_dev = if config.adaptive_bb_std_dev {
            config.bb_std_dev * config.volatility_adjustment * config.market_regime_multiplier
        } else {
            config.bb_std_dev
        };

        // Calculate Bollinger Bands with adaptive parameters
        let bb_result = self.calculate_bollinger_bands_adaptive(recent_candles, adaptive_bb_std_dev);
        if bb_result.is_none() {
            return None;
        }

        let (upper_bb, middle_bb, lower_bb) = bb_result.unwrap();

        // Calculate RSI
        let prices: Vec<f64> = recent_candles.iter().map(|c| c.close).collect();
        let rsi = self.calculate_rsi(&prices, config.rsi_period)?;

        let current_price = current_candle.close;
        let volume = current_candle.volume;

        // Adaptive volume threshold based on market regime
        let volume_threshold = if config.adaptive_bb_std_dev {
            (config.min_volume_threshold as f64 * market_state.average_volume / 100000.0) as u64
        } else {
            config.min_volume_threshold
        };

        if volume < volume_threshold {
            return None;
        }

        // Enhanced Mean Reversion Logic with market regime consideration
        let mut action = SignalAction::Hold;
        let mut confidence = 0.0;
        let mut reason = String::new();

        match market_state.market_regime {
            MarketRegime::Sideways | MarketRegime::Calm => {
                // Standard mean reversion in range-bound markets
                if current_price <= lower_bb && rsi <= config.rsi_oversold {
                    action = SignalAction::Buy;
                    confidence = 0.80;
                    reason = format!("Mean Reversion (Range): Price {:.2} near Lower BB {:.2}, RSI {:.2} oversold",
                                   current_price, lower_bb, rsi);
                } else if current_price >= upper_bb && rsi >= config.rsi_overbought {
                    action = SignalAction::Sell;
                    confidence = 0.80;
                    reason = format!("Mean Reversion (Range): Price {:.2} near Upper BB {:.2}, RSI {:.2} overbought",
                                   current_price, upper_bb, rsi);
                }
            },
            MarketRegime::Bull => {
                // Conservative mean reversion in bull markets
                if current_price <= lower_bb * 1.02 && rsi <= config.rsi_oversold * 1.1 {
                    action = SignalAction::Buy;
                    confidence = 0.65;
                    reason = format!("Conservative Mean Reversion (Bull): Price {:.2} near Lower BB {:.2}",
                                   current_price, lower_bb);
                }
            },
            MarketRegime::Bear => {
                // Conservative mean reversion in bear markets
                if current_price >= upper_bb * 0.98 && rsi >= config.rsi_overbought * 0.9 {
                    action = SignalAction::Sell;
                    confidence = 0.65;
                    reason = format!("Conservative Mean Reversion (Bear): Price {:.2} near Upper BB {:.2}",
                                   current_price, upper_bb);
                }
            },
            MarketRegime::Volatile => {
                // Aggressive mean reversion in volatile markets
                if current_price <= lower_bb * 1.05 && rsi <= config.rsi_oversold * 1.2 {
                    action = SignalAction::Buy;
                    confidence = 0.90;
                    reason = format!("Aggressive Mean Reversion (Volatile): Price {:.2} near Lower BB {:.2}",
                                   current_price, lower_bb);
                } else if current_price >= upper_bb * 0.95 && rsi >= config.rsi_overbought * 0.8 {
                    action = SignalAction::Sell;
                    confidence = 0.90;
                    reason = format!("Aggressive Mean Reversion (Volatile): Price {:.2} near Upper BB {:.2}",
                                   current_price, upper_bb);
                }
            }
        }

        if matches!(action, SignalAction::Hold) {
            return None;
        }

        Some(StrategySignal {
            strategy_name: "mean_reversion_bb_rsi_dynamic".to_string(),
            action,
            price: current_price,
            confidence,
            timestamp: current_candle.timestamp.timestamp() as u64 * 1000,
            reason,
            dynamic_stop_loss: None,
            dynamic_target: None,
            trailing_stop: None,
            atr_value: None,
            position_size_suggestion: None,
        })
    }

    /// Validate signal against portfolio risk limits
    async fn validate_signal_risk(&self, signal: &StrategySignal, candles: &[CandleData]) -> bool {
        let portfolio_risk = self.portfolio_risk.read().await;

        // Check daily loss limit
        if portfolio_risk.current_daily_pnl <= -portfolio_risk.daily_loss_limit {
            crate::trading_warn!(LogCategory::Strategy, "⚠️ Daily loss limit reached: {:.2}%, skipping signal",
                               portfolio_risk.current_daily_pnl * 100.0);
            return false;
        }

        // Check maximum positions
        let active_positions = self.active_positions.read().await;
        if active_positions.len() >= portfolio_risk.max_positions {
            crate::trading_warn!(LogCategory::Strategy, "⚠️ Maximum positions reached: {}, skipping signal",
                               portfolio_risk.max_positions);
            return false;
        }

        // Check portfolio risk exposure
        if portfolio_risk.current_risk_exposure >= portfolio_risk.max_portfolio_risk {
            crate::trading_warn!(LogCategory::Strategy, "⚠️ Portfolio risk limit reached: {:.2}%, skipping signal",
                               portfolio_risk.current_risk_exposure * 100.0);
            return false;
        }

        // Calculate potential position risk
        let atr = self.calculate_atr(candles, 14).unwrap_or(1.0);
        let position_risk = atr / signal.price;

        if position_risk > portfolio_risk.max_single_position_risk {
            crate::trading_warn!(LogCategory::Strategy, "⚠️ Position risk too high: {:.2}%, skipping signal",
                               position_risk * 100.0);
            return false;
        }

        true
    }

    /// Apply dynamic target and stop loss calculations
    async fn apply_dynamic_target_stop_loss(&self, mut signal: StrategySignal, candles: &[CandleData]) -> StrategySignal {
        let market_state = self.market_state.read().await;
        let atr = self.calculate_atr(candles, 14).unwrap_or(signal.price * 0.02);

        // Dynamic stop loss based on ATR and market regime
        let base_stop_loss = match market_state.market_regime {
            MarketRegime::Calm => atr * 1.0,      // Tight stop in calm markets
            MarketRegime::Sideways => atr * 1.5,  // Moderate stop in range markets
            MarketRegime::Bull | MarketRegime::Bear => atr * 2.0,  // Wider stop in trending markets
            MarketRegime::Volatile => atr * 2.5,  // Very wide stop in volatile markets
        };

        // Dynamic target based on risk-reward and market conditions
        let risk_reward_ratio = match market_state.market_regime {
            MarketRegime::Calm => 1.5,      // Conservative 1.5:1 in calm markets
            MarketRegime::Sideways => 2.0,  // Moderate 2:1 in range markets
            MarketRegime::Bull | MarketRegime::Bear => 2.5,  // Aggressive 2.5:1 in trends
            MarketRegime::Volatile => 3.0,  // Very aggressive 3:1 in volatile markets
        };

        // Calculate dynamic target and stop loss
        match signal.action {
            SignalAction::Buy => {
                signal.dynamic_stop_loss = Some(signal.price - base_stop_loss);
                signal.dynamic_target = Some(signal.price + (base_stop_loss * risk_reward_ratio));
                signal.trailing_stop = Some(signal.price - (atr * 0.5)); // Trailing stop
            },
            SignalAction::Sell => {
                signal.dynamic_stop_loss = Some(signal.price + base_stop_loss);
                signal.dynamic_target = Some(signal.price - (base_stop_loss * risk_reward_ratio));
                signal.trailing_stop = Some(signal.price + (atr * 0.5)); // Trailing stop
            },
            SignalAction::Hold => {}
        }

        // Add ATR and market regime info to reason
        signal.reason = format!("{} | ATR: {:.2}, Regime: {:?}, RR: {:.1}:1",
                              signal.reason, atr, market_state.market_regime, risk_reward_ratio);

        signal
    }

    /// Async Breakout Strategy with dynamic parameters
    async fn generate_breakout_signal_async(&self, symbol: &str, candles: &[CandleData]) -> Option<StrategySignal> {
        let config = self.breakout_config.read().await;
        let market_state = self.market_state.read().await;

        if candles.len() < config.consolidation_period + config.breakout_confirmation_period {
            return None;
        }

        let current_candle = candles.last()?;
        let consolidation_candles = &candles[candles.len().saturating_sub(config.consolidation_period)..];
        let recent_candles = &candles[candles.len().saturating_sub(config.breakout_confirmation_period)..];

        // Adaptive consolidation detection based on market regime
        let adaptive_range_threshold = match market_state.market_regime {
            MarketRegime::Calm => config.price_range_threshold * 0.8, // Tighter range in calm markets
            MarketRegime::Volatile => config.price_range_threshold * 1.5, // Wider range in volatile markets
            _ => config.price_range_threshold,
        };

        if !self.is_consolidating_adaptive(consolidation_candles, adaptive_range_threshold) {
            return None;
        }

        // Adaptive volume threshold
        let adaptive_volume_multiplier = if config.adaptive_volume_threshold {
            config.volume_multiplier * config.regime_based_multiplier
        } else {
            config.volume_multiplier
        };

        let avg_volume = consolidation_candles.iter()
            .map(|c| c.volume)
            .sum::<u64>() as f64 / consolidation_candles.len() as f64;

        let recent_avg_volume = recent_candles.iter()
            .map(|c| c.volume)
            .sum::<u64>() as f64 / recent_candles.len() as f64;

        if recent_avg_volume < avg_volume * adaptive_volume_multiplier {
            return None;
        }

        let current_price = current_candle.close;
        let consolidation_high = consolidation_candles.iter().map(|c| c.high).fold(f64::NEG_INFINITY, f64::max);
        let consolidation_low = consolidation_candles.iter().map(|c| c.low).fold(f64::INFINITY, f64::min);

        // Adaptive breakout thresholds based on volatility
        let adaptive_breakout_threshold = match market_state.market_regime {
            MarketRegime::Volatile => 1.02, // Require stronger breakout in volatile markets
            MarketRegime::Calm => 1.005,    // Allow smaller breakouts in calm markets
            _ => 1.015,
        };

        let mut action = SignalAction::Hold;
        let mut confidence = 0.0;
        let mut reason = String::new();

        if current_price > consolidation_high * adaptive_breakout_threshold {
            action = SignalAction::Buy;
            confidence = 0.85;
            reason = format!("Adaptive Breakout (Bull): Price {:.2} broke above consolidation high {:.2} with volume spike {:.0}x",
                           current_price, consolidation_high, recent_avg_volume / avg_volume);
        } else if current_price < consolidation_low * (2.0 - adaptive_breakout_threshold) {
            action = SignalAction::Sell;
            confidence = 0.85;
            reason = format!("Adaptive Breakout (Bear): Price {:.2} broke below consolidation low {:.2} with volume spike {:.0}x",
                           current_price, consolidation_low, recent_avg_volume / avg_volume);
        }

        if matches!(action, SignalAction::Hold) {
            return None;
        }

        Some(StrategySignal {
            strategy_name: "breakout_volume_adaptive".to_string(),
            action,
            price: current_price,
            confidence,
            timestamp: current_candle.timestamp.timestamp() as u64 * 1000,
            reason,
            dynamic_stop_loss: None,
            dynamic_target: None,
            trailing_stop: None,
            atr_value: None,
            position_size_suggestion: None,
        })
    }

    /// Async Momentum Strategy with dynamic parameters
    async fn generate_momentum_signal_async(&self, symbol: &str, candles: &[CandleData]) -> Option<StrategySignal> {
        let config = self.momentum_config.read().await;
        let market_state = self.market_state.read().await;

        if candles.len() < config.roc_period + config.trend_confirmation_period {
            return None;
        }

        let current_candle = candles.last()?;
        let recent_candles = &candles[candles.len().saturating_sub(config.roc_period + config.trend_confirmation_period)..];

        // Adaptive momentum threshold based on market regime
        let adaptive_momentum_threshold = if config.adaptive_momentum_threshold {
            match market_state.market_regime {
                MarketRegime::Volatile => config.momentum_threshold * 1.5, // Higher threshold in volatile markets
                MarketRegime::Calm => config.momentum_threshold * 0.7,     // Lower threshold in calm markets
                _ => config.momentum_threshold,
            }
        } else {
            config.momentum_threshold
        };

        // Adaptive volume confirmation
        let adaptive_volume_confirmation = if config.adaptive_momentum_threshold {
            config.volume_confirmation * config.volume_regime_adjustment
        } else {
            config.volume_confirmation
        };

        let roc = self.calculate_roc(recent_candles, config.roc_period)?;
        let current_price = current_candle.close;

        let recent_volume = current_candle.volume;
        let avg_volume = recent_candles.iter()
            .map(|c| c.volume)
            .sum::<u64>() as f64 / recent_candles.len() as f64;

        let atr = self.calculate_atr(recent_candles, config.atr_period)?;

        // Enhanced momentum logic with market regime consideration
        let mut action = SignalAction::Hold;
        let mut confidence = 0.0;
        let mut reason = String::new();

        let upward_trend = self.is_trend_upward(recent_candles, config.trend_confirmation_period);
        let downward_trend = self.is_trend_downward(recent_candles, config.trend_confirmation_period);

        if roc > adaptive_momentum_threshold &&
           recent_volume as f64 > avg_volume * adaptive_volume_confirmation &&
           upward_trend {

            action = SignalAction::Buy;
            confidence = 0.88;
            reason = format!("Adaptive Momentum (Bull): ROC {:.2}% > {:.2}% threshold, volume {:.0}x, ATR {:.2}",
                           roc * 100.0, adaptive_momentum_threshold * 100.0,
                           recent_volume as f64 / avg_volume, atr);

        }         else if roc < -adaptive_momentum_threshold &&
                recent_volume as f64 > avg_volume * adaptive_volume_confirmation &&
                downward_trend {

            action = SignalAction::Sell;
            confidence = 0.88;
            reason = format!("Adaptive Momentum (Bear): ROC {:.2}% < -{:.2}% threshold, volume {:.0}x, ATR {:.2}",
                           roc * 100.0, adaptive_momentum_threshold * 100.0,
                           recent_volume as f64 / avg_volume, atr);
        }

        if matches!(action, SignalAction::Hold) {
            return None;
        }

        Some(StrategySignal {
            strategy_name: "momentum_roc_adaptive".to_string(),
            action,
            price: current_price,
            confidence,
            timestamp: current_candle.timestamp.timestamp() as u64 * 1000,
            reason,
            dynamic_stop_loss: None,
            dynamic_target: None,
            trailing_stop: None,
            atr_value: Some(atr),
            position_size_suggestion: None,
        })
    }

    /// Adaptive Bollinger Bands calculation
    fn calculate_bollinger_bands_adaptive(&self, candles: &[CandleData], adaptive_std_dev: f64) -> Option<(f64, f64, f64)> {
        if candles.is_empty() {
            return None;
        }

        let prices: Vec<f64> = candles.iter().map(|c| c.close).collect();
        let sma = prices.iter().sum::<f64>() / prices.len() as f64;

        let variance = prices.iter()
            .map(|price| (price - sma).powi(2))
            .sum::<f64>() / prices.len() as f64;
        let std_dev = variance.sqrt();

        let upper_bb = sma + (adaptive_std_dev * std_dev);
        let lower_bb = sma - (adaptive_std_dev * std_dev);

        Some((upper_bb, sma, lower_bb))
    }

    /// Adaptive consolidation detection
    fn is_consolidating_adaptive(&self, candles: &[CandleData], adaptive_threshold: f64) -> bool {
        if candles.is_empty() {
            return false;
        }

        let high = candles.iter().map(|c| c.high).fold(f64::NEG_INFINITY, f64::max);
        let low = candles.iter().map(|c| c.low).fold(f64::INFINITY, f64::min);
        let price_range = (high - low) / low;

        price_range <= adaptive_threshold
    }

    /// Get portfolio status (synchronous version for backward compatibility)
    pub fn get_portfolio_status_sync(&self) -> HashMap<String, f64> {
        // Simplified synchronous version
        let mut status = HashMap::new();
        status.insert("active_positions".to_string(), 0.0);
        status.insert("portfolio_value".to_string(), 100000.0);
        status.insert("risk_exposure".to_string(), 0.0);
        status.insert("daily_pnl".to_string(), 0.0);
        status.insert("volatility_index".to_string(), 0.0);
        status.insert("trend_strength".to_string(), 0.0);
        status
    }

    /// Enhanced async execution with proper position management
    pub async fn execute_signal_async(&self, signal: &StrategySignal, token: u64) -> TradingResult<()> {
        // Add token to active orders set - prevents duplicate orders
        {
            let mut tokens_lock = self.tokens_with_active_orders.write().await;
            tokens_lock.insert(token);
        }

        // Calculate dynamic position size based on risk management
        let position_size = self.calculate_dynamic_position_size(signal).await;

        match signal.action {
            SignalAction::Buy => {
                let position = Position {
                    strategy: signal.strategy_name.clone(),
                    symbol: format!("TOKEN_{}", token),
                    entry_price: signal.price,
                    entry_time: signal.timestamp,
                    quantity: position_size as u64,
                    position_type: PositionType::Long,
                    stop_loss: signal.dynamic_stop_loss.unwrap_or(signal.price * 0.97),
                    take_profit: signal.dynamic_target.unwrap_or(signal.price * 1.06),
                };

                let mut positions_lock = self.active_positions.write().await;
                positions_lock.insert(signal.strategy_name.clone(), position);

                // Update portfolio risk
                self.update_portfolio_risk(signal, position_size).await;

                crate::trading_info!(LogCategory::Strategy, "🚀 Executed BUY signal for {} strategy at {:.2} with dynamic SL: {:.2}, Target: {:.2}, Qty: {}",
                                   signal.strategy_name, signal.price,
                                   signal.dynamic_stop_loss.unwrap_or(0.0),
                                   signal.dynamic_target.unwrap_or(0.0),
                                   position_size);
            }
            SignalAction::Sell => {
                let position = Position {
                    strategy: signal.strategy_name.clone(),
                    symbol: format!("TOKEN_{}", token),
                    entry_price: signal.price,
                    entry_time: signal.timestamp,
                    quantity: position_size as u64,
                    position_type: PositionType::Short,
                    stop_loss: signal.dynamic_stop_loss.unwrap_or(signal.price * 1.03),
                    take_profit: signal.dynamic_target.unwrap_or(signal.price * 0.94),
                };

                let mut positions_lock = self.active_positions.write().await;
                positions_lock.insert(signal.strategy_name.clone(), position);

                // Update portfolio risk
                self.update_portfolio_risk(signal, position_size).await;

                crate::trading_info!(LogCategory::Strategy, "📉 Executed SELL signal for {} strategy at {:.2} with dynamic SL: {:.2}, Target: {:.2}, Qty: {}",
                                   signal.strategy_name, signal.price,
                                   signal.dynamic_stop_loss.unwrap_or(0.0),
                                   signal.dynamic_target.unwrap_or(0.0),
                                   position_size);
            }
            SignalAction::Hold => {
                // No action needed
            }
        }

        Ok(())
    }

    /// Calculate dynamic position size based on risk management
    async fn calculate_dynamic_position_size(&self, signal: &StrategySignal) -> f64 {
        let portfolio_risk = self.portfolio_risk.read().await;

        // Base position size calculation
        let atr = signal.atr_value.unwrap_or(signal.price * 0.02);
        let risk_amount = portfolio_risk.current_portfolio_value * portfolio_risk.max_single_position_risk;
        let stop_distance = if let Some(sl) = signal.dynamic_stop_loss {
            (signal.price - sl).abs()
        } else {
            atr * 2.0
        };

        if stop_distance > 0.0 {
            (risk_amount / stop_distance).min(100.0) // Max 100 shares for safety
        } else {
            1.0 // Minimum position size
        }
    }

    /// Update portfolio risk exposure
    async fn update_portfolio_risk(&self, signal: &StrategySignal, position_size: f64) {
        let mut portfolio_risk = self.portfolio_risk.write().await;

        let position_value = signal.price * position_size;
        let risk_per_position = if let Some(sl) = signal.dynamic_stop_loss {
            ((signal.price - sl).abs() / signal.price) * position_value
        } else {
            position_value * 0.02 // 2% default risk
        };

        portfolio_risk.current_risk_exposure += risk_per_position / portfolio_risk.current_portfolio_value;
    }

    /// Remove completed order from tracking
    pub async fn remove_completed_order(&self, token: u64) {
        let mut tokens_lock = self.tokens_with_active_orders.write().await;
        tokens_lock.remove(&token);
        crate::trading_info!(LogCategory::Strategy, "✅ Removed token {} from active orders tracking", token);
    }

    /// Get real-time portfolio status
    pub async fn get_portfolio_status(&self) -> HashMap<String, f64> {
        let mut status = HashMap::new();

        let positions_lock = self.active_positions.read().await;
        let portfolio_risk = self.portfolio_risk.read().await;
        let market_state = self.market_state.read().await;

        status.insert("active_positions".to_string(), positions_lock.len() as f64);
        status.insert("portfolio_value".to_string(), portfolio_risk.current_portfolio_value);
        status.insert("risk_exposure".to_string(), portfolio_risk.current_risk_exposure);
        status.insert("daily_pnl".to_string(), portfolio_risk.current_daily_pnl);
        status.insert("volatility_index".to_string(), market_state.volatility_index);
        status.insert("trend_strength".to_string(), market_state.trend_strength);

        status
    }

    /// Parallel processing for 1000+ tokens using Rayon
    pub async fn process_tokens_parallel(&self, tokens_data: Vec<(u64, String, Vec<CandleData>)>) -> Vec<StrategySignal> {
        use rayon::prelude::*;

        let signals: Vec<StrategySignal> = tokens_data
            .into_par_iter()
            .flat_map(|(token, symbol, candles)| {
                // Use tokio's block_in_place for async operations in parallel context
                let result = tokio::task::block_in_place(|| {
                    tokio::runtime::Handle::current().block_on(async {
                        self.process_candles_async(&symbol, token, &candles).await
                    })
                });
                result
            })
            .collect();

        let total_tokens = signals.len();
        crate::trading_info!(LogCategory::Strategy, "⚡ Parallel processing completed: {} signals generated", total_tokens);

        signals
    }

    /// Mean Reversion Strategy using Bollinger Bands and RSI
    fn generate_mean_reversion_signal(&self, symbol: &str, candles: &[CandleData]) -> Option<StrategySignal> {
        // Use default values for backward compatibility
        let bb_period = 20;
        let rsi_period = 14;

        if candles.len() < bb_period + rsi_period {
            return None;
        }

        let current_candle = candles.last()?;
        let recent_candles = &candles[candles.len().saturating_sub(bb_period)..];

        // Calculate Bollinger Bands
        let bb_result = self.calculate_bollinger_bands(recent_candles);
        if bb_result.is_none() {
            return None;
        }

        let (upper_bb, middle_bb, lower_bb) = bb_result.unwrap();

        // Calculate RSI
        let prices: Vec<f64> = recent_candles.iter().map(|c| c.close).collect();
        let rsi = self.calculate_rsi(&prices, rsi_period)?;

        let current_price = current_candle.close;
        let volume = current_candle.volume;

        // Check volume threshold
        let min_volume_threshold = 100000;
        if volume < min_volume_threshold {
            return None;
        }

        // Mean Reversion Logic
        let mut action = SignalAction::Hold;
        let mut confidence = 0.0;
        let mut reason = String::new();

        // Oversold condition: Price near lower BB + RSI oversold
        let rsi_oversold = 30.0;
        let rsi_overbought = 70.0;

        if current_price <= lower_bb && rsi <= rsi_oversold {
            action = SignalAction::Buy;
            confidence = 0.75;
            reason = format!("Mean Reversion: Price {:.2} near Lower BB {:.2}, RSI {:.2} oversold",
                           current_price, lower_bb, rsi);
        }
        // Overbought condition: Price near upper BB + RSI overbought
        else if current_price >= upper_bb && rsi >= rsi_overbought {
            action = SignalAction::Sell;
            confidence = 0.75;
            reason = format!("Mean Reversion: Price {:.2} near Upper BB {:.2}, RSI {:.2} overbought",
                           current_price, upper_bb, rsi);
        }

        if matches!(action, SignalAction::Hold) {
            return None;
        }

        Some(StrategySignal {
            strategy_name: "mean_reversion_bb_rsi".to_string(),
            action,
            price: current_price,
            confidence,
            timestamp: current_candle.timestamp.timestamp() as u64 * 1000,
            reason,
            dynamic_stop_loss: None,
            dynamic_target: None,
            trailing_stop: None,
            atr_value: None,
            position_size_suggestion: None,
        })
    }

    /// Breakout Strategy using consolidation patterns and volume
    fn generate_breakout_signal(&self, symbol: &str, candles: &[CandleData]) -> Option<StrategySignal> {
        // Use default values for backward compatibility
        let consolidation_period = 10;
        let breakout_confirmation_period = 3;

        if candles.len() < consolidation_period + breakout_confirmation_period {
            return None;
        }

        let current_candle = candles.last()?;
        let consolidation_candles = &candles[candles.len().saturating_sub(consolidation_period)..];
        let recent_candles = &candles[candles.len().saturating_sub(breakout_confirmation_period)..];

        // Check for consolidation pattern
        if !self.is_consolidating(consolidation_candles) {
            return None;
        }

        // Calculate average volume during consolidation
        let avg_volume = consolidation_candles.iter()
            .map(|c| c.volume)
            .sum::<u64>() as f64 / consolidation_candles.len() as f64;

        // Check for volume spike in recent candles
        let recent_avg_volume = recent_candles.iter()
            .map(|c| c.volume)
            .sum::<u64>() as f64 / recent_candles.len() as f64;

        let volume_multiplier = 1.5;
        let price_range_threshold = 0.02;

        if recent_avg_volume < avg_volume * volume_multiplier {
            return None;
        }

        let current_price = current_candle.close;
        let consolidation_high = consolidation_candles.iter().map(|c| c.high).fold(f64::NEG_INFINITY, f64::max);
        let consolidation_low = consolidation_candles.iter().map(|c| c.low).fold(f64::INFINITY, f64::min);

        // Check for breakout above consolidation
        let mut action = SignalAction::Hold;
        let mut confidence = 0.0;
        let mut reason = String::new();

        if current_price > consolidation_high * (1.0 + price_range_threshold / 2.0) {
            action = SignalAction::Buy;
            confidence = 0.8;
            reason = format!("Breakout: Price {:.2} broke above consolidation high {:.2} with volume spike",
                           current_price, consolidation_high);
        }
        else if current_price < consolidation_low * (1.0 - price_range_threshold / 2.0) {
            action = SignalAction::Sell;
            confidence = 0.8;
            reason = format!("Breakout: Price {:.2} broke below consolidation low {:.2} with volume spike",
                           current_price, consolidation_low);
        }

        if matches!(action, SignalAction::Hold) {
            return None;
        }

        Some(StrategySignal {
            strategy_name: "breakout_volume".to_string(),
            action,
            price: current_price,
            confidence,
            timestamp: current_candle.timestamp.timestamp() as u64 * 1000,
            reason,
            dynamic_stop_loss: None,
            dynamic_target: None,
            trailing_stop: None,
            atr_value: None,
            position_size_suggestion: None,
        })
    }

    /// Momentum Strategy using Rate of Change and volume confirmation
    fn generate_momentum_signal(&self, symbol: &str, candles: &[CandleData]) -> Option<StrategySignal> {
        // Use default values for backward compatibility
        let roc_period = 10;
        let trend_confirmation_period = 5;
        let momentum_threshold = 0.015;
        let volume_confirmation = 1.2;
        let atr_period = 14;

        if candles.len() < roc_period + trend_confirmation_period {
            return None;
        }

        let current_candle = candles.last()?;
        let recent_candles = &candles[candles.len().saturating_sub(roc_period + trend_confirmation_period)..];

        // Calculate Rate of Change (ROC)
        let roc = self.calculate_roc(recent_candles, roc_period)?;
        let current_price = current_candle.close;

        // Calculate volume confirmation
        let recent_volume = current_candle.volume;
        let avg_volume = recent_candles.iter()
            .map(|c| c.volume)
            .sum::<u64>() as f64 / recent_candles.len() as f64;

        // Calculate ATR for position sizing
        let atr = self.calculate_atr(recent_candles, atr_period)?;

        // Check for strong momentum
        let mut action = SignalAction::Hold;
        let mut confidence = 0.0;
        let mut reason = String::new();

        // Strong upward momentum with volume confirmation
        if roc > momentum_threshold &&
           recent_volume as f64 > avg_volume * volume_confirmation &&
           self.is_trend_upward(recent_candles, trend_confirmation_period) {

            action = SignalAction::Buy;
            confidence = 0.85;
            reason = format!("Momentum: Strong upward ROC {:.2}% with volume confirmation, ATR {:.2}",
                           roc * 100.0, atr);
        }
        // Strong downward momentum with volume confirmation
        else if roc < -momentum_threshold &&
                recent_volume as f64 > avg_volume * volume_confirmation &&
                self.is_trend_downward(recent_candles, trend_confirmation_period) {

            action = SignalAction::Sell;
            confidence = 0.85;
            reason = format!("Momentum: Strong downward ROC {:.2}% with volume confirmation, ATR {:.2}",
                           roc * 100.0, atr);
        }

        if matches!(action, SignalAction::Hold) {
            return None;
        }

        Some(StrategySignal {
            strategy_name: "momentum_roc".to_string(),
            action,
            price: current_price,
            confidence,
            timestamp: current_candle.timestamp.timestamp() as u64 * 1000,
            reason,
            dynamic_stop_loss: None,
            dynamic_target: None,
            trailing_stop: None,
            atr_value: Some(atr),
            position_size_suggestion: None,
        })
    }

    // ===== TECHNICAL INDICATOR CALCULATIONS =====

    fn calculate_bollinger_bands(&self, candles: &[CandleData]) -> Option<(f64, f64, f64)> {
        // Use default values for backward compatibility
        let bb_period = 20;
        let bb_std_dev = 2.0;

        if candles.len() < bb_period {
            return None;
        }

        let prices: Vec<f64> = candles.iter().map(|c| c.close).collect();

        // Calculate SMA
        let sma = prices.iter().sum::<f64>() / prices.len() as f64;

        // Calculate standard deviation
        let variance = prices.iter()
            .map(|price| (price - sma).powi(2))
            .sum::<f64>() / prices.len() as f64;
        let std_dev = variance.sqrt();

        let upper_bb = sma + (bb_std_dev * std_dev);
        let lower_bb = sma - (bb_std_dev * std_dev);

        Some((upper_bb, sma, lower_bb))
    }

    fn calculate_rsi(&self, prices: &[f64], period: usize) -> Option<f64> {
        if prices.len() < period + 1 {
            return None;
        }

        let mut gains = Vec::new();
        let mut losses = Vec::new();

        for i in 1..prices.len() {
            let change = prices[i] - prices[i - 1];
            if change > 0.0 {
                gains.push(change);
                losses.push(0.0);
            } else {
                gains.push(0.0);
                losses.push(change.abs());
            }
        }

        let avg_gain = gains.iter().sum::<f64>() / gains.len() as f64;
        let avg_loss = losses.iter().sum::<f64>() / losses.len() as f64;

        if avg_loss == 0.0 {
            return Some(100.0);
        }

        let rs = avg_gain / avg_loss;
        Some(100.0 - (100.0 / (1.0 + rs)))
    }

    fn calculate_roc(&self, candles: &[CandleData], period: usize) -> Option<f64> {
        if candles.len() < period + 1 {
            return None;
        }

        let current_price = candles.last()?.close;
        let past_price = candles[candles.len() - period - 1].close;

        if past_price == 0.0 {
            return None;
        }

        Some((current_price - past_price) / past_price)
    }

    fn calculate_atr(&self, candles: &[CandleData], period: usize) -> Option<f64> {
        if candles.len() < period + 1 {
            return None;
        }

        let mut true_ranges = Vec::new();

        for i in 1..candles.len() {
            let high = candles[i].high;
            let low = candles[i].low;
            let prev_close = candles[i - 1].close;

            let tr1 = high - low;
            let tr2 = (high - prev_close).abs();
            let tr3 = (low - prev_close).abs();

            true_ranges.push(tr1.max(tr2).max(tr3));
        }

        let atr = true_ranges.iter().sum::<f64>() / true_ranges.len() as f64;
        Some(atr)
    }

    fn is_consolidating(&self, candles: &[CandleData]) -> bool {
        if candles.is_empty() {
            return false;
        }

        let high = candles.iter().map(|c| c.high).fold(f64::NEG_INFINITY, f64::max);
        let low = candles.iter().map(|c| c.low).fold(f64::INFINITY, f64::min);
        let price_range = (high - low) / low;

        let price_range_threshold = 0.02; // 2% default
        price_range <= price_range_threshold
    }

    fn is_trend_upward(&self, candles: &[CandleData], period: usize) -> bool {
        if candles.len() < period {
            return false;
        }

        let recent_candles = &candles[candles.len().saturating_sub(period)..];
        let first_price = recent_candles.first().unwrap().close;
        let last_price = recent_candles.last().unwrap().close;

        last_price > first_price
    }

    fn is_trend_downward(&self, candles: &[CandleData], period: usize) -> bool {
        if candles.len() < period {
            return false;
        }

        let recent_candles = &candles[candles.len().saturating_sub(period)..];
        let first_price = recent_candles.first().unwrap().close;
        let last_price = recent_candles.last().unwrap().close;

        last_price < first_price
    }

    /// Execute a trading signal and manage position
    pub fn execute_signal(&mut self, signal: &StrategySignal) -> TradingResult<()> {
        match signal.action {
            SignalAction::Buy => {
                // Calculate position size based on ATR
                let position = Position {
                    strategy: signal.strategy_name.clone(),
                    symbol: "SYMBOL_PLACEHOLDER".to_string(), // Would be passed in
                    entry_price: signal.price,
                    entry_time: signal.timestamp,
                    quantity: 1, // Simplified - would calculate based on capital
                    position_type: PositionType::Long,
                    stop_loss: signal.price * 0.97, // 3% stop loss
                    take_profit: signal.price * 1.06, // 6% take profit
                };

                {
                    // For synchronous execution, we'll use a simple approach
                    // In production, this would need proper locking
                    println!("📈 Would execute BUY signal for {} strategy at {:.2}",
                            signal.strategy_name, signal.price);
                }
            }
            SignalAction::Sell => {
                let position = Position {
                    strategy: signal.strategy_name.clone(),
                    symbol: "SYMBOL_PLACEHOLDER".to_string(),
                    entry_price: signal.price,
                    entry_time: signal.timestamp,
                    quantity: 1,
                    position_type: PositionType::Short,
                    stop_loss: signal.price * 1.03,
                    take_profit: signal.price * 0.94,
                };

                {
                    // For synchronous execution, we'll use a simple approach
                    // In production, this would need proper locking
                    println!("📉 Would execute SELL signal for {} strategy at {:.2}",
                            signal.strategy_name, signal.price);
                }
            }
            SignalAction::Hold => {
                // No action needed
            }
        }

        Ok(())
    }

    /// Get performance statistics
    pub fn get_performance_stats(&self) -> HashMap<String, f64> {
        let mut stats = HashMap::new();
        {
            // For synchronous execution, we'll use a simple approach
            // In production, this would need proper locking
            stats.insert("active_positions".to_string(), 0.0); // Placeholder
        }
        stats.insert("strategies_count".to_string(), 3.0); // Mean reversion, Breakout, Momentum
        stats
    }
}

impl Default for AlternativeStrategies {
    fn default() -> Self {
        Self::new()
    }
}
