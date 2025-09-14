use crate::data_manager::DataManager;
use crate::order_manager::OrderManager;
use crate::enhanced_error::{TradingError, ErrorContext, TradingResult};
use crate::logger::LogCategory;
use chrono::Utc;
use std::collections::HashMap;

/// Order details for dynamic target/stop loss management
#[derive(Debug, Clone)]
pub struct OrderDetails {
    pub token: u64,
    pub entry_price: f64,
    pub target_price: f64,
    pub stop_loss_price: f64,
    pub quantity: u64,
    pub is_long: bool,
    pub order_time: chrono::DateTime<Utc>,
    pub atr: f64,
    pub target_placed: bool,
    pub stop_loss_placed: bool,
    pub target_order_id: Option<String>,
    pub stop_loss_order_id: Option<String>,
}

/// Proximity thresholds for dynamic order placement
#[derive(Debug, Clone)]
pub struct ProximityThresholds {
    pub target_threshold: f64,      // % distance to target before placing order
    pub stop_loss_threshold: f64,   // % distance to stop loss before placing order
    pub min_time_before_place: i64, // Minimum seconds before placing orders
    pub max_time_before_place: i64, // Maximum seconds before placing orders
}

/// Dynamic Order Manager for intelligent target/stop loss placement
#[derive(Clone)]
pub struct DynamicOrderManager {
    active_order_details: HashMap<u64, OrderDetails>,
    data_manager: DataManager,
    order_manager: OrderManager,
}

impl DynamicOrderManager {
    /// Create a new Dynamic Order Manager
    pub fn new(data_manager: DataManager, order_manager: OrderManager) -> Self {
        Self {
            active_order_details: HashMap::new(),
            data_manager,
            order_manager,
        }
    }

    /// Store order details for dynamic target/stop loss management
    pub async fn store_order_details(
        &mut self, 
        token: u64, 
        signal: crate::models::TradingSignal,
        entry_price: f64,
        target_price: f64,
        stop_loss_price: f64,
        atr: f64,
    ) -> TradingResult<()> {
        let (is_long, quantity) = match signal {
            crate::models::TradingSignal::Buy { quantity, .. } => (true, quantity),
            crate::models::TradingSignal::Sell { quantity, .. } => (false, quantity),
            _ => return Ok(()), // Skip Hold signals
        };

        let order_details = OrderDetails {
            token,
            entry_price,
            target_price,
            stop_loss_price,
            quantity,
            is_long,
            order_time: Utc::now(),
            atr,
            target_placed: false,
            stop_loss_placed: false,
            target_order_id: None,
            stop_loss_order_id: None,
        };

        self.active_order_details.insert(token, order_details);
        crate::trading_info!(LogCategory::Orders, "📊 Stored order details for token {}: Entry={:.2}, Target={:.2}, SL={:.2}, ATR={:.2}", 
            token, entry_price, target_price, stop_loss_price, atr);

        // Start dynamic monitoring for this token
        self.start_dynamic_order_monitoring(token).await?;

        Ok(())
    }

    /// Start dynamic order monitoring for a specific token
    async fn start_dynamic_order_monitoring(&mut self, token: u64) -> TradingResult<()> {
        let data_manager = self.data_manager.clone();
        let mut order_manager = self.order_manager.clone();
        let mut active_order_details = self.active_order_details.clone();

        tokio::spawn(async move {
            let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(5)); // Check every 5 seconds
            
            loop {
                interval.tick().await;
                
                // Get current order details
                if let Some(_order_details) = active_order_details.get(&token) {
                    // Get current price
                    match Self::get_current_price_static(&data_manager, token).await {
                        Ok(current_price) => {
                            // Check if we should place target/stop loss orders
                            match Self::check_and_place_dynamic_orders(
                                &mut order_manager,
                                &mut active_order_details,
                                token,
                                current_price,
                            ).await {
                                Ok(orders_placed) => {
                                    if orders_placed > 0 {
                                        crate::trading_info!(LogCategory::Orders, "🎯 Placed {} dynamic orders for token {}", orders_placed, token);
                                    }
                                },
                                Err(e) => {
                                    crate::trading_error!(LogCategory::Orders, "❌ Dynamic order management error for token {}: {}", token, e);
                                }
                            }
                        },
                        Err(e) => {
                            crate::trading_debug!(LogCategory::Orders, "⚠️ Could not get current price for token {}: {}", token, e);
                        }
                    }
                } else {
                    // Order no longer active, stop monitoring
                    break;
                }
            }
        });

        Ok(())
    }

    /// Check and place dynamic target/stop loss orders based on proximity
    async fn check_and_place_dynamic_orders(
        order_manager: &mut OrderManager,
        active_order_details: &mut HashMap<u64, OrderDetails>,
        token: u64,
        current_price: f64,
    ) -> TradingResult<usize> {
        let mut orders_placed = 0;

        if let Some(order_details) = active_order_details.get_mut(&token) {
            let now = Utc::now();
            let time_since_order = now.signed_duration_since(order_details.order_time).num_seconds();
            
            // Calculate dynamic proximity thresholds based on ATR
            let thresholds = Self::calculate_dynamic_thresholds(order_details.atr);
            
            // Check if enough time has passed (avoid placing too early)
            if time_since_order < thresholds.min_time_before_place {
                return Ok(0);
            }
            
            // Check if too much time has passed (force place orders)
            let force_place = time_since_order > thresholds.max_time_before_place;
            
            // Check target order
            if !order_details.target_placed {
                let target_distance = if order_details.is_long {
                    (order_details.target_price - current_price) / current_price
                } else {
                    (current_price - order_details.target_price) / current_price
                };
                
                if force_place || target_distance <= thresholds.target_threshold {
                    // Place target order
                    match Self::place_target_order(order_manager, order_details, current_price).await {
                        Ok(Some(order_id)) => {
                            order_details.target_placed = true;
                            order_details.target_order_id = Some(order_id.clone());
                            orders_placed += 1;
                            crate::trading_info!(LogCategory::Orders, "🎯 Target order placed for token {}: Order ID = {}", token, order_id);
                        },
                        Ok(None) => {
                            crate::trading_debug!(LogCategory::Orders, "⏸️ Target order not placed for token {} (no signal)", token);
                        },
                        Err(e) => {
                            crate::trading_error!(LogCategory::Orders, "❌ Failed to place target order for token {}: {}", token, e);
                        }
                    }
                }
            }
            
            // Check stop loss order
            if !order_details.stop_loss_placed {
                let stop_loss_distance = if order_details.is_long {
                    (current_price - order_details.stop_loss_price) / current_price
                } else {
                    (order_details.stop_loss_price - current_price) / current_price
                };
                
                if force_place || stop_loss_distance <= thresholds.stop_loss_threshold {
                    // Place stop loss order
                    match Self::place_stop_loss_order(order_manager, order_details, current_price).await {
                        Ok(Some(order_id)) => {
                            order_details.stop_loss_placed = true;
                            order_details.stop_loss_order_id = Some(order_id.clone());
                            orders_placed += 1;
                            crate::trading_info!(LogCategory::Orders, "🛡️ Stop loss order placed for token {}: Order ID = {}", token, order_id);
                        },
                        Ok(None) => {
                            crate::trading_debug!(LogCategory::Orders, "⏸️ Stop loss order not placed for token {} (no signal)", token);
                        },
                        Err(e) => {
                            crate::trading_error!(LogCategory::Orders, "❌ Failed to place stop loss order for token {}: {}", token, e);
                        }
                    }
                }
            }
        }

        Ok(orders_placed)
    }

    /// Calculate dynamic proximity thresholds based on ATR
    fn calculate_dynamic_thresholds(atr: f64) -> ProximityThresholds {
        // Dynamic thresholds based on volatility (ATR)
        let base_target_threshold = 0.03; // 3% base threshold
        let base_stop_loss_threshold = 0.015; // 1.5% base threshold
        
        // Adjust thresholds based on ATR (higher ATR = wider thresholds)
        let atr_multiplier = (atr / 10.0).min(2.0).max(0.5); // Cap between 0.5x and 2x
        
        ProximityThresholds {
            target_threshold: base_target_threshold * atr_multiplier,
            stop_loss_threshold: base_stop_loss_threshold * atr_multiplier,
            min_time_before_place: 60,  // Minimum 1 minute
            max_time_before_place: 1800, // Maximum 30 minutes
        }
    }

    /// Place target order (opposite direction)
    async fn place_target_order(
        _order_manager: &mut OrderManager,
        order_details: &OrderDetails,
        _current_price: f64,
    ) -> TradingResult<Option<String>> {
        let transaction_type = if order_details.is_long { "SELL" } else { "BUY" };
        let _order_type = "LIMIT";
        
        // Use target price for limit order
        let target_price = order_details.target_price;
        
        crate::trading_info!(LogCategory::Orders, "🎯 Placing target order: {} {} at {:.2}", 
            transaction_type, order_details.quantity, target_price);
        
        // For now, simulate order placement
        let order_id = format!("TARGET_{}_{}", 
            transaction_type, 
            Utc::now().timestamp_millis()
        );
        
        Ok(Some(order_id))
    }

    /// Place stop loss order (opposite direction)
    async fn place_stop_loss_order(
        _order_manager: &mut OrderManager,
        order_details: &OrderDetails,
        _current_price: f64,
    ) -> TradingResult<Option<String>> {
        let transaction_type = if order_details.is_long { "SELL" } else { "BUY" };
        let _order_type = "SL"; // Stop Loss order
        
        // Use stop loss price
        let stop_loss_price = order_details.stop_loss_price;
        
        crate::trading_info!(LogCategory::Orders, "🛡️ Placing stop loss order: {} {} at {:.2}", 
            transaction_type, order_details.quantity, stop_loss_price);
        
        // For now, simulate order placement
        let order_id = format!("STOPLOSS_{}_{}", 
            transaction_type, 
            Utc::now().timestamp_millis()
        );
        
        Ok(Some(order_id))
    }

    /// Get current price for a token
    pub async fn get_current_price(&self, token: u64) -> TradingResult<f64> {
        Self::get_current_price_static(&self.data_manager, token).await
    }

    /// Static method to get current price
    async fn get_current_price_static(data_manager: &DataManager, token: u64) -> TradingResult<f64> {
        // Try to get latest tick data
        if let Some(latest_tick) = data_manager.get_latest_tick(token) {
            Ok(latest_tick.last_price)
        } else if let Some(latest_candle) = data_manager.get_last_minute_candle(token) {
            Ok(latest_candle.close)
        } else {
            Err(TradingError::General {
            message: "No price data available".to_string(),
            context: ErrorContext::new("calculate_dynamic_stop_loss", "dynamic_order_manager"),
        })
        }
    }

    /// Calculate current ATR for a token
    pub async fn calculate_current_atr(&self, token: u64) -> TradingResult<f64> {
        let candles = self.data_manager.get_minute_candles(token);
        if candles.len() < 14 {
            return Ok(1.0); // Default ATR if insufficient data
        }
        
        // Calculate ATR from recent minute candles
        let mut true_ranges = Vec::new();
        for i in 1..=14.min(candles.len() - 1) {
            let current = &candles[candles.len() - i];
            let previous = &candles[candles.len() - i - 1];
            
            let tr1 = current.high - current.low;
            let tr2 = (current.high - previous.close).abs();
            let tr3 = (current.low - previous.close).abs();
            
            let true_range = tr1.max(tr2).max(tr3);
            true_ranges.push(true_range);
        }
        
        Ok(true_ranges.iter().sum::<f64>() / true_ranges.len() as f64)
    }

    /// Remove order from active tracking
    pub fn remove_order(&mut self, token: u64) {
        if self.active_order_details.remove(&token).is_some() {
            crate::trading_info!(LogCategory::Orders, "📝 Removed order tracking for token {}", token);
        }
    }

    /// Get active orders count
    pub fn get_active_orders_count(&self) -> usize {
        self.active_order_details.len()
    }

    /// Get order details for a token
    pub fn get_order_details(&self, token: u64) -> Option<&OrderDetails> {
        self.active_order_details.get(&token)
    }

    /// Get all active order details
    pub fn get_all_order_details(&self) -> &HashMap<u64, OrderDetails> {
        &self.active_order_details
    }
}
