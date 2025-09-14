use crate::api::KiteApi;
use crate::models::{TradingSignal, Order, Position};
use crate::enhanced_error::{TradingError, ErrorContext, TradingResult};
use crate::rate_limiter::ApiRateLimiter;
use log::{info, warn, error};
use std::collections::HashMap;
use chrono::{DateTime, Utc, Timelike, Weekday, Datelike};

/// Smart Order Manager - Executes strategy signals
#[derive(Clone)]
pub struct OrderManager {
    api: KiteApi,
    rate_limiter: ApiRateLimiter,
    active_orders: HashMap<String, Order>,
    positions: HashMap<u64, Position>,
    trading_enabled: bool,
    paper_trading: bool,
    last_order_time: std::time::Instant,
}

/// Order execution result
#[derive(Debug, Clone)]
pub struct OrderExecutionResult {
    pub order_id: Option<String>,
    pub success: bool,
    pub message: String,
    pub execution_time: DateTime<Utc>,
}

/// Position sizing parameters
#[derive(Debug, Clone)]
pub struct PositionSizing {
    pub max_position_value: f64,
    pub risk_per_trade: f64,
    pub current_equity: f64,
}

impl OrderManager {
    pub fn new(api: KiteApi, rate_limiter: ApiRateLimiter, trading_enabled: bool, paper_trading: bool) -> Self {
        Self {
            api,
            rate_limiter,
            active_orders: HashMap::new(),
            positions: HashMap::new(),
            trading_enabled,
            paper_trading,
            last_order_time: std::time::Instant::now(),
        }
    }

    /// Execute a trading signal from strategy
    pub async fn execute_signal(&mut self, signal: TradingSignal, sizing: PositionSizing) -> TradingResult<OrderExecutionResult> {
        info!("🎯 Executing trading signal: {:?}", signal);

        // Check if trading is enabled
        if !self.trading_enabled {
            return Ok(OrderExecutionResult {
                order_id: None,
                success: false,
                message: "Trading is disabled".to_string(),
                execution_time: Utc::now(),
            });
        }

        // Check if market is open for live trading
        if !self.paper_trading && !self.is_market_open() {
            return Ok(OrderExecutionResult {
                order_id: None,
                success: false,
                message: "Market is closed. Orders can only be placed during trading hours (9:15 AM - 3:30 PM IST)".to_string(),
                execution_time: Utc::now(),
            });
        }

        // Check rate limiting
        if !self.rate_limiter.wait_for_permission().await {
            return Ok(OrderExecutionResult {
                order_id: None,
                success: false,
                message: "Rate limit exceeded".to_string(),
                execution_time: Utc::now(),
            });
        }

        // Rate limiting: Check if we've made too many requests recently
        let now = std::time::Instant::now();
        let time_since_last_order = now.duration_since(self.last_order_time);
        
        // Zerodha allows ~3 orders per second, so we'll be very conservative with 1 order per 2 seconds
        if time_since_last_order.as_millis() < 2000 {
            let wait_time = 2000 - time_since_last_order.as_millis();
            info!("⏳ Rate limiting: Waiting {}ms before placing next order...", wait_time);
            tokio::time::sleep(tokio::time::Duration::from_millis(wait_time as u64)).await;
        }

        match signal {
            TradingSignal::Buy { instrument_token, quantity, price, reason } => {
                self.execute_buy_order(instrument_token, quantity, price, reason, sizing).await
            }
            TradingSignal::Sell { instrument_token, quantity, price, reason } => {
                self.execute_sell_order(instrument_token, quantity, price, reason, sizing).await
            }
            TradingSignal::Hold { instrument_token, reason } => {
                info!("⏸️ Hold signal for token {}: {}", instrument_token, reason);
                Ok(OrderExecutionResult {
                    order_id: None,
                    success: true,
                    message: format!("Hold: {}", reason),
                    execution_time: Utc::now(),
                })
            }
        }
    }

    /// Check if market is open (9:15 AM - 3:30 PM IST, Monday to Friday)
    fn is_market_open(&self) -> bool {
        let now = Utc::now();
        let ist_now = now.with_timezone(&chrono_tz::Asia::Kolkata);
        
        // Check if it's a weekday (Monday = 1, Friday = 5)
        let weekday = ist_now.weekday();
        if weekday == Weekday::Sat || weekday == Weekday::Sun {
            return false;
        }
        
        // Check if it's within trading hours (9:15 AM - 3:30 PM IST)
        let hour = ist_now.hour();
        let minute = ist_now.minute();
        let time_in_minutes = hour * 60 + minute;
        
        // Market opens at 9:15 AM (555 minutes) and closes at 3:30 PM (930 minutes)
        time_in_minutes >= 555 && time_in_minutes <= 930
    }

    /// Execute buy order
    async fn execute_buy_order(
        &mut self,
        instrument_token: u64,
        quantity: u64,
        price: Option<f64>,
        reason: String,
        sizing: PositionSizing,
    ) -> TradingResult<OrderExecutionResult> {
        info!("📈 Executing BUY order for token {}: Qty={}, Price={:?}, Reason={}", 
            instrument_token, quantity, price, reason);

        // Validate position sizing
        let validated_quantity = self.validate_position_size(instrument_token, quantity, price, &sizing)?;
        
        if validated_quantity == 0 {
            return Ok(OrderExecutionResult {
                order_id: None,
                success: false,
                message: "Position size validation failed - quantity set to 0".to_string(),
                execution_time: Utc::now(),
            });
        }

        // Paper trading vs Live trading
        if self.paper_trading {
            return self.execute_paper_buy(instrument_token, validated_quantity, price, reason).await;
        }

        // Live trading - place actual order
        let result = self.place_live_buy_order(instrument_token, validated_quantity, price, reason).await;
        
        // Update last order time on successful placement
        if let Ok(ref execution_result) = result {
            if execution_result.success {
                self.last_order_time = std::time::Instant::now();
            }
        }
        
        result
    }

    /// Execute sell order
    async fn execute_sell_order(
        &mut self,
        instrument_token: u64,
        quantity: u64,
        price: Option<f64>,
        reason: String,
        _sizing: PositionSizing,
    ) -> TradingResult<OrderExecutionResult> {
        info!("📉 Executing SELL order for token {}: Qty={}, Price={:?}, Reason={}", 
            instrument_token, quantity, price, reason);

        // Check if we have position to sell
        if !self.has_position(instrument_token) {
            return Ok(OrderExecutionResult {
                order_id: None,
                success: false,
                message: "No position to sell".to_string(),
                execution_time: Utc::now(),
            });
        }

        // Paper trading vs Live trading
        if self.paper_trading {
            return self.execute_paper_sell(instrument_token, quantity, price, reason).await;
        }

        // Live trading - place actual order
        let result = self.place_live_sell_order(instrument_token, quantity, price, reason).await;
        
        // Update last order time on successful placement
        if let Ok(ref execution_result) = result {
            if execution_result.success {
                self.last_order_time = std::time::Instant::now();
            }
        }
        
        result
    }

    /// Place live buy order via API
    async fn place_live_buy_order(
        &mut self,
        instrument_token: u64,
        quantity: u64,
        price: Option<f64>,
        reason: String,
    ) -> TradingResult<OrderExecutionResult> {
        // Get trading symbol from token (this would need to be implemented)
        let trading_symbol = self.get_trading_symbol(instrument_token)?;
        
        let order_type = if price.is_some() { "LIMIT" } else { "MARKET" };
        
        // Place order with retry logic for rate limiting
        let mut retries = 0;
        let max_retries = 3;
        let mut order_id = None;
        let mut last_error = None;

        while retries < max_retries {
            match self.api.place_order(
                "regular",           // variety
                "NSE",              // exchange
                &trading_symbol,    // trading_symbol
                "BUY",              // transaction_type
                "MIS",              // product (MIS for intraday)
                order_type,         // order_type
                quantity,           // quantity
                price,              // price
                None,               // trigger_price
            ).await {
                Ok(id) => {
                    order_id = Some(id);
                    break; // Success, exit retry loop
                }
                Err(e) => {
                    retries += 1;
                    last_error = Some(e);
                    let error_msg = format!("{}", last_error.as_ref().unwrap());
                    if error_msg.contains("Too many requests") || error_msg.contains("rate limit") {
                        if retries < max_retries {
                            let wait_time = 2_u64.pow(retries) * 1000; // Exponential backoff: 2s, 4s, 8s
                            warn!("⚠️ Rate limit hit, retrying in {}ms (attempt {}/{})", wait_time, retries, max_retries);
                            tokio::time::sleep(tokio::time::Duration::from_millis(wait_time)).await;
                            continue;
                        }
                    }
                    break; // Exit retry loop for non-rate-limit errors or max retries reached
                }
            }
        }

        match order_id {
            Some(order_id) => {
                info!("✅ BUY order placed successfully: Order ID = {}", order_id);
                
                // Store order for tracking
                let order = Order {
                    order_id: order_id.clone(),
                    parent_order_id: None,
                    exchange_order_id: None,
                    placed_by: "SYSTEM".to_string(),
                    variety: "regular".to_string(),
                    status: "OPEN".to_string(),
                    status_message: Some("Order placed".to_string()),
                    trading_symbol,
                    exchange: "NSE".to_string(),
                    instrument_token,
                    transaction_type: "BUY".to_string(),
                    product: "MIS".to_string(),
                    order_type: order_type.to_string(),
                    price,
                    quantity,
                    disclosed_quantity: 0,
                    trigger_price: None,
                    average_price: 0.0,
                    filled_quantity: 0,
                    pending_quantity: quantity,
                    cancelled_quantity: 0,
                    market_protection: None,
                    order_timestamp: Utc::now(),
                    exchange_timestamp: None,
                    status_message_raw: None,
                    tag: Some(reason),
                };
                
                self.active_orders.insert(order_id.clone(), order);
                
                Ok(OrderExecutionResult {
                    order_id: Some(order_id),
                    success: true,
                    message: "BUY order placed successfully".to_string(),
                    execution_time: Utc::now(),
                })
            }
            None => {
                let error_msg = last_error.map(|e| format!("{}", e)).unwrap_or_else(|| "Unknown error".to_string());
                error!("❌ Failed to place BUY order: {}", error_msg);
                Ok(OrderExecutionResult {
                    order_id: None,
                    success: false,
                    message: format!("Failed to place BUY order: {}", error_msg),
                    execution_time: Utc::now(),
                })
            }
        }
    }

    /// Place live sell order via API
    async fn place_live_sell_order(
        &mut self,
        instrument_token: u64,
        quantity: u64,
        price: Option<f64>,
        reason: String,
    ) -> TradingResult<OrderExecutionResult> {
        let trading_symbol = self.get_trading_symbol(instrument_token)?;
        
        let order_type = if price.is_some() { "LIMIT" } else { "MARKET" };
        
        // Place order with retry logic for rate limiting
        let mut retries = 0;
        let max_retries = 3;
        let mut order_id = None;
        let mut last_error = None;

        while retries < max_retries {
            match self.api.place_order(
                "regular",
                "NSE",
                &trading_symbol,
                "SELL",
                "MIS",
                order_type,
                quantity,
                price,
                None,
            ).await {
                Ok(id) => {
                    order_id = Some(id);
                    break; // Success, exit retry loop
                }
                Err(e) => {
                    retries += 1;
                    last_error = Some(e);
                    let error_msg = format!("{}", last_error.as_ref().unwrap());
                    if error_msg.contains("Too many requests") || error_msg.contains("rate limit") {
                        if retries < max_retries {
                            let wait_time = 2_u64.pow(retries) * 1000; // Exponential backoff: 2s, 4s, 8s
                            warn!("⚠️ Rate limit hit, retrying in {}ms (attempt {}/{})", wait_time, retries, max_retries);
                            tokio::time::sleep(tokio::time::Duration::from_millis(wait_time)).await;
                            continue;
                        }
                    }
                    break; // Exit retry loop for non-rate-limit errors or max retries reached
                }
            }
        }

        match order_id {
            Some(order_id) => {
                info!("✅ SELL order placed successfully: Order ID = {}", order_id);
                
                let order = Order {
                    order_id: order_id.clone(),
                    parent_order_id: None,
                    exchange_order_id: None,
                    placed_by: "SYSTEM".to_string(),
                    variety: "regular".to_string(),
                    status: "OPEN".to_string(),
                    status_message: Some("Order placed".to_string()),
                    trading_symbol,
                    exchange: "NSE".to_string(),
                    instrument_token,
                    transaction_type: "SELL".to_string(),
                    product: "MIS".to_string(),
                    order_type: order_type.to_string(),
                    price,
                    quantity,
                    disclosed_quantity: 0,
                    trigger_price: None,
                    average_price: 0.0,
                    filled_quantity: 0,
                    pending_quantity: quantity,
                    cancelled_quantity: 0,
                    market_protection: None,
                    order_timestamp: Utc::now(),
                    exchange_timestamp: None,
                    status_message_raw: None,
                    tag: Some(reason),
                };
                
                self.active_orders.insert(order_id.clone(), order);
                
                Ok(OrderExecutionResult {
                    order_id: Some(order_id),
                    success: true,
                    message: "SELL order placed successfully".to_string(),
                    execution_time: Utc::now(),
                })
            }
            None => {
                let error_msg = last_error.map(|e| format!("{}", e)).unwrap_or_else(|| "Unknown error".to_string());
                error!("❌ Failed to place SELL order: {}", error_msg);
                Ok(OrderExecutionResult {
                    order_id: None,
                    success: false,
                    message: format!("Failed to place SELL order: {}", error_msg),
                    execution_time: Utc::now(),
                })
            }
        }
    }

    /// Execute paper trading buy
    async fn execute_paper_buy(
        &mut self,
        instrument_token: u64,
        quantity: u64,
        price: Option<f64>,
        reason: String,
    ) -> TradingResult<OrderExecutionResult> {
        info!("📄 PAPER TRADING: BUY {} units of token {} at {:?}", quantity, instrument_token, price);
        
        // In paper trading, we just log the action
        // In a real implementation, you'd update paper trading positions
        
        Ok(OrderExecutionResult {
            order_id: Some(format!("PAPER_BUY_{}", Utc::now().timestamp())),
            success: true,
            message: format!("PAPER TRADING: BUY {} units - {}", quantity, reason),
            execution_time: Utc::now(),
        })
    }

    /// Execute paper trading sell
    async fn execute_paper_sell(
        &mut self,
        instrument_token: u64,
        quantity: u64,
        price: Option<f64>,
        reason: String,
    ) -> TradingResult<OrderExecutionResult> {
        info!("📄 PAPER TRADING: SELL {} units of token {} at {:?}", quantity, instrument_token, price);
        
        Ok(OrderExecutionResult {
            order_id: Some(format!("PAPER_SELL_{}", Utc::now().timestamp())),
            success: true,
            message: format!("PAPER TRADING: SELL {} units - {}", quantity, reason),
            execution_time: Utc::now(),
        })
    }

    /// Validate position size based on risk parameters
    fn validate_position_size(
        &self,
        _instrument_token: u64,
        requested_quantity: u64,
        price: Option<f64>,
        sizing: &PositionSizing,
    ) -> TradingResult<u64> {
        // Calculate position value
        let position_value = if let Some(p) = price {
            p * requested_quantity as f64
        } else {
            // For market orders, use a rough estimate (this should be improved with current market price)
            sizing.current_equity * 0.1 // Assume 10% of equity as rough estimate
        };

        // Check if position value exceeds maximum
        if position_value > sizing.max_position_value {
            let max_quantity = (sizing.max_position_value / price.unwrap_or(100.0)) as u64;
            warn!("⚠️ Position size reduced from {} to {} due to max position limit", 
                requested_quantity, max_quantity);
            return Ok(max_quantity);
        }

        // Check risk per trade
        let risk_amount = sizing.current_equity * sizing.risk_per_trade;
        if position_value > risk_amount {
            let risk_quantity = (risk_amount / price.unwrap_or(100.0)) as u64;
            warn!("⚠️ Position size reduced from {} to {} due to risk limit", 
                requested_quantity, risk_quantity);
            return Ok(risk_quantity);
        }

        Ok(requested_quantity)
    }

    /// Check if we have a position for the given token
    fn has_position(&self, instrument_token: u64) -> bool {
        self.positions.contains_key(&instrument_token)
    }

    /// Get trading symbol from instrument token
    fn get_trading_symbol(&self, instrument_token: u64) -> TradingResult<String> {
        // Load trading tokens from file
        let tokens_file = std::fs::read_to_string("tradable_tokens.json")
            .map_err(|e| TradingError::DataError {
                message: format!("Failed to read tradable_tokens.json: {}", e),
                context: ErrorContext::new("get_trading_symbol", "order_manager"),
            })?;
        
        let tokens: Vec<serde_json::Value> = serde_json::from_str(&tokens_file)
            .map_err(|e| TradingError::DataError {
                message: format!("Failed to parse tradable_tokens.json: {}", e),
                context: ErrorContext::new("get_trading_symbol", "order_manager"),
            })?;
        
        // Find the token by instrument_token
        for token in tokens {
            if let Some(token_value) = token.get("token").and_then(|t| t.as_u64()) {
                if token_value == instrument_token {
                    if let Some(symbol) = token.get("symbol").and_then(|s| s.as_str()) {
                        return Ok(symbol.to_string());
                    }
                }
            }
        }
        
        Err(TradingError::DataError {
            message: format!("No trading symbol found for instrument token: {}", instrument_token),
            context: ErrorContext::new("get_trading_symbol", "order_manager"),
        })
    }

    /// Update order status
    pub async fn update_order_status(&mut self) -> TradingResult<()> {
        // Fetch latest orders from API
        match self.api.get_orders().await {
            Ok(orders) => {
                for order in orders {
                    self.active_orders.insert(order.order_id.clone(), order);
                }
                info!("📊 Updated {} orders", self.active_orders.len());
            }
            Err(e) => {
                error!("❌ Failed to update order status: {}", e);
            }
        }
        Ok(())
    }

    /// Update positions
    pub async fn update_positions(&mut self) -> TradingResult<()> {
        match self.api.get_positions().await {
            Ok(positions) => {
                self.positions.clear();
                for position in positions {
                    self.positions.insert(position.instrument_token, position);
                }
                info!("📊 Updated {} positions", self.positions.len());
            }
            Err(e) => {
                error!("❌ Failed to update positions: {}", e);
            }
        }
        Ok(())
    }

    /// Get active orders
    pub fn get_active_orders(&self) -> &HashMap<String, Order> {
        &self.active_orders
    }

    /// Get positions
    pub fn get_positions(&self) -> &HashMap<u64, Position> {
        &self.positions
    }

    /// Cancel order
    pub async fn cancel_order(&mut self, order_id: &str) -> TradingResult<()> {
        match self.api.cancel_order(order_id, "regular").await {
            Ok(()) => {
                info!("✅ Order {} cancelled successfully", order_id);
                self.active_orders.remove(order_id);
            }
            Err(e) => {
                error!("❌ Failed to cancel order {}: {}", order_id, e);
                return Err(e);
            }
        }
        Ok(())
    }

    /// Set trading mode
    pub fn set_trading_mode(&mut self, enabled: bool, paper_trading: bool) {
        self.trading_enabled = enabled;
        self.paper_trading = paper_trading;
        info!("🔧 Trading mode updated: Enabled={}, Paper Trading={}", enabled, paper_trading);
    }
}
