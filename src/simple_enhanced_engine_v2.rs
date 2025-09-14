use crate::data_manager::DataManager;
use crate::simple_adx_strategy::SimpleADXStrategy;
use crate::websocket::KiteWebSocket;
use crate::events::EventBus;
use crate::api::KiteApi;
use crate::browser_login::BrowserLogin;
use crate::rate_limiter::ApiRateLimiter;
use crate::websocket_manager::WebSocketManager;
use crate::market_validator::MarketValidator;
use crate::live_data_processor::LiveDataProcessor;
use crate::data_downloader::DataDownloader;
use crate::order_manager::OrderManager;
use crate::dynamic_order_manager::DynamicOrderManager;
use crate::enhanced_error::{TradingError, ErrorContext, TradingResult};
use crate::logger::LogCategory;
use chrono::{Timelike, Datelike};

/// Simplified and modular trading engine
#[derive(Clone)]
pub struct SimpleEnhancedEngineV2 {
    data_manager: DataManager,
    websocket_manager: WebSocketManager,
    market_validator: MarketValidator,
    live_data_processor: LiveDataProcessor,
    data_downloader: DataDownloader,
    order_manager: OrderManager,
    adx_strategy: SimpleADXStrategy,
    api: KiteApi,
    browser_login: BrowserLogin,
    rate_limiter: ApiRateLimiter,
    subscribed_tokens: Vec<u64>,
    is_running: bool,
    // Track orders to avoid duplicate strategy runs
    active_order_tokens: std::collections::HashSet<u64>,
    // Dynamic order management for target/stop loss
    dynamic_order_manager: DynamicOrderManager,
}

impl SimpleEnhancedEngineV2 {
    pub fn new(credentials: crate::credentials::KiteCredentials) -> Self {
        let event_bus = EventBus::new();
        let kite_credentials = credentials;
        let api = KiteApi::new(kite_credentials.clone());
        let browser_login = BrowserLogin::new(kite_credentials.api_key.clone(), kite_credentials.api_secret.clone());
        let rate_limiter = ApiRateLimiter::new("api_usage.json");
        let websocket = KiteWebSocket::new(kite_credentials.clone(), event_bus.clone());
        let data_manager = DataManager::new("trading_data.json");
        let adx_strategy = SimpleADXStrategy::new();
        
        // Create modular components
        let websocket_manager = WebSocketManager::new(websocket, data_manager.clone(), vec![]);
        let market_validator = MarketValidator::new(data_manager.clone());
        let live_data_processor = LiveDataProcessor::new(data_manager.clone(), event_bus.clone());
        let data_downloader = DataDownloader::new(data_manager.clone(), api.clone(), rate_limiter.clone());
        let order_manager = OrderManager::new(api.clone(), rate_limiter.clone(), true, true); // Trading enabled, paper trading
        let dynamic_order_manager = DynamicOrderManager::new(data_manager.clone(), order_manager.clone());
        
        Self {
            data_manager,
            websocket_manager,
            market_validator,
            live_data_processor,
            data_downloader,
            order_manager,
            adx_strategy,
            api,
            browser_login,
            rate_limiter,
            subscribed_tokens: vec![],
            is_running: false,
            active_order_tokens: std::collections::HashSet::new(),
            dynamic_order_manager,
        }
    }

    /// Main entry point - start the complete trading system
    pub async fn start(&mut self) -> TradingResult<()> {
        crate::trading_info!(LogCategory::Trading, "🚀 Starting Complete Trading System (Modular Version)");
        crate::market_utils::MarketUtils::log_current_time();
        
        // Step 1: Check Valid Session
        crate::trading_info!(LogCategory::Trading, "📋 Step 1: Checking valid session...");
        let session = self.check_and_authenticate().await?;
        crate::trading_info!(LogCategory::Trading, "✅ Step 1 completed: Session valid");
        
        // Step 2: Load Session Token
        crate::trading_info!(LogCategory::Trading, "🔑 Step 2: Loading session token...");
        self.load_session_token(&session).await?;
        crate::trading_info!(LogCategory::Trading, "✅ Step 2 completed: Token loaded");
        
        // Step 2.5: Load Trading Tokens
        crate::trading_info!(LogCategory::Trading, "🔄 Step 2.5: Loading trading tokens...");
        self.load_trading_tokens().await?;
        crate::trading_info!(LogCategory::Trading, "✅ Step 2.5 completed: Trading tokens loaded");
        
        // Step 3: Start Smart WebSocket
        crate::trading_info!(LogCategory::Trading, "🌐 Step 3: Starting smart WebSocket system...");
        self.websocket_manager.start_smart_websocket().await?;
        crate::trading_info!(LogCategory::Trading, "✅ Step 3 completed: Smart WebSocket started");
        
        // Step 4: Start Live Data Processing
        crate::trading_info!(LogCategory::Trading, "💾 Step 4: Starting live data processing...");
        self.live_data_processor.start_live_data_storage().await?;
        self.live_data_processor.start_minute_candle_creation().await?;
        crate::trading_info!(LogCategory::Trading, "✅ Step 4 completed: Live data processing started");
        
        // Step 5: Check Historical Data Gaps (Background)
        crate::trading_info!(LogCategory::Trading, "📊 Step 5: Checking historical data gaps in background...");
        self.start_background_gap_checking().await?;
        crate::trading_info!(LogCategory::Trading, "✅ Step 5 completed: Historical gap check running in background");
        
        // Step 6: Start Trading Strategies
        crate::trading_info!(LogCategory::Trading, "🎯 Step 6: Running trading strategies...");
        self.run_trading_strategies().await?;
        crate::trading_info!(LogCategory::Trading, "✅ Step 6 completed: Trading strategies running");
        
        // Step 7: Keep system alive
        crate::trading_info!(LogCategory::Trading, "🔄 Step 7: Starting continuous live data processing...");
        self.keep_alive_for_live_data().await?;
        
        Ok(())
    }

    /// Check and authenticate session
    async fn check_and_authenticate(&mut self) -> TradingResult<crate::browser_login::ZerodhaSession> {
        crate::trading_info!(LogCategory::Trading, "🔐 Checking valid session...");
        
        // Load existing session
        if let Ok(Some(session)) = self.browser_login.load_session() {
            if session.is_valid() {
                crate::trading_info!(LogCategory::Trading, "✅ Valid session found");
                return Ok(session);
            }
        }
        
        // Session invalid or not found - trigger login
        crate::trading_info!(LogCategory::Trading, "❌ Invalid session - triggering browser login");
        let session = self.browser_login.login().await?;
        Ok(session)
    }

    /// Load session token
    async fn load_session_token(&mut self, session: &crate::browser_login::ZerodhaSession) -> TradingResult<()> {
        crate::trading_info!(LogCategory::Trading, "🔑 Loading session token...");
        
        self.api.update_access_token(&session.access_token);
        self.websocket_manager.update_access_token(&session.access_token);
        
        crate::trading_info!(LogCategory::Trading, "✅ Session token loaded and updated");
        Ok(())
    }

    /// Load trading tokens using centralized token manager
    async fn load_trading_tokens(&mut self) -> TradingResult<()> {
        crate::trading_info!(LogCategory::Trading, "🔄 Loading trading tokens using centralized manager...");
        
        use crate::token_manager::{ensure_tokens_loaded, get_all_token_ids, get_token_mapping, get_token_count};
        
        // Ensure tokens are loaded using centralized manager
        ensure_tokens_loaded().await?;
        let token_count = get_token_count().await?;
        crate::trading_info!(LogCategory::Trading, "✅ {} tokens loaded via centralized manager", token_count);
        
        // Get all token IDs
        let tokens = get_all_token_ids().await?;
        
        // Get token mapping for symbol-based file naming
        let token_to_symbol = get_token_mapping().await?;
        
        // Set token mapping in DataManager
        self.data_manager.set_token_mapping(token_to_symbol);
        
        // Initialize tokens in DataManager store so get_all_subscribed_tokens() works
        crate::trading_info!(LogCategory::Trading, "🔍 About to initialize {} tokens in DataManager", tokens.len());
        self.data_manager.initialize_tokens(&tokens)?;
        
        // Verify tokens are loaded in DataManager
        let loaded_tokens = self.data_manager.get_all_subscribed_tokens();
        crate::trading_info!(LogCategory::Trading, "🔍 DataManager now has {} tokens loaded", loaded_tokens.len());
        
        // Debug: Show first few tokens
        if !loaded_tokens.is_empty() {
            crate::trading_info!(LogCategory::Trading, "🔍 First 5 tokens: {:?}", &loaded_tokens[..5.min(loaded_tokens.len())]);
        } else {
            crate::trading_error!(LogCategory::Trading, "❌ ERROR: No tokens loaded in DataManager after initialize_tokens()!");
        }
        
        // Update LiveDataProcessor with the updated DataManager
        self.live_data_processor = LiveDataProcessor::new(self.data_manager.clone(), self.websocket_manager.get_event_bus().clone());
        
        self.subscribed_tokens = tokens.clone();
        self.websocket_manager.update_subscribed_tokens(tokens);
        
        crate::trading_info!(LogCategory::Trading, "✅ Loaded {} trading tokens with symbol mapping via centralized manager", self.subscribed_tokens.len());
        Ok(())
    }

    /// Run trading strategies
    async fn run_trading_strategies(&mut self) -> TradingResult<()> {
        crate::trading_info!(LogCategory::Trading, "🎯 Running trading strategies...");
        
        // Check market conditions
        self.market_validator.log_market_status();
        
        if !self.market_validator.is_market_hours(&chrono::Utc::now()) {
            crate::trading_info!(LogCategory::Trading, "⏰ Outside market hours - strategies will wait for market to open");
            return Ok(());
        }
        
        // Start strategy processing
        crate::trading_info!(LogCategory::Trading, "✅ Trading strategies started - will auto-trigger on new 1H candles");
        Ok(())
    }

    /// Handle strategy trigger event (called when new 1H candle is built)
    pub async fn handle_strategy_trigger(&mut self, token: u64, candle: &crate::data_models::CandleData) -> TradingResult<()> {
        crate::trading_info!(LogCategory::Trading, "🎯 Handling strategy trigger for token {} with candle: O={:.2}, H={:.2}, L={:.2}, C={:.2}", 
            token, candle.open, candle.high, candle.low, candle.close);
        
        // Check if we already have an active order for this token
        if self.active_order_tokens.contains(&token) {
            crate::trading_info!(LogCategory::Trading, "⏸️ Token {} already has an active order - skipping strategy execution", token);
            return Ok(());
        }
        
        // Check if it's market hours
        if !self.market_validator.is_market_hours(&chrono::Utc::now()) {
            crate::trading_info!(LogCategory::Trading, "⏰ Outside market hours - skipping strategy execution for token {}", token);
            return Ok(());
        }
        
        // Run strategy for this specific token
        self.run_strategy_for_token(token, candle).await?;
        
        Ok(())
    }

    /// Run strategy for a specific token
    async fn run_strategy_for_token(&mut self, token: u64, candle: &crate::data_models::CandleData) -> TradingResult<()> {
        crate::trading_info!(LogCategory::Trading, "🚀 Running strategy for token {} with latest 1H candle", token);
        
        // Get historical data for analysis
        let historical_candles = self.data_manager.get_hourly_candles(token);
        
        // Calculate technical indicators
        let strategy_result = self.calculate_strategy_signals(token, candle, &historical_candles).await?;
        
        // Execute the strategy result
        if let Some(signal) = strategy_result {
            self.execute_strategy_signal(token, signal).await?;
        }
        
        Ok(())
    }

    /// Calculate strategy signals with dynamic targets and stop losses
    async fn calculate_strategy_signals(
        &self,
        token: u64,
        current_candle: &crate::data_models::CandleData,
        historical_candles: &[crate::data_models::CandleData],
    ) -> TradingResult<Option<crate::models::TradingSignal>> {
        crate::trading_info!(LogCategory::Trading, "🧠 Calculating strategy signals for token {} with {} historical candles", 
            token, historical_candles.len());
        
        // Need at least 20 candles for proper analysis
        if historical_candles.len() < 20 {
            crate::trading_info!(LogCategory::Trading, "⚠️ Insufficient historical data for token {} (need 20+, have {})", 
                token, historical_candles.len());
            return Ok(None);
        }
        
        // Calculate technical indicators using core_utils
        let prices: Vec<f64> = historical_candles.iter().map(|c| c.close).collect();
        let sma_20 = crate::core_utils::MathUtils::calculate_sma(&prices, 20)
            .map_err(|e| TradingError::General {
                message: format!("SMA calculation failed: {}", e),
                context: ErrorContext::new("calculate_sma", "simple_enhanced_engine_v2"),
            })?;
        let sma_50 = crate::core_utils::MathUtils::calculate_sma(&prices, 50)
            .map_err(|e| TradingError::General {
                message: format!("SMA calculation failed: {}", e),
                context: ErrorContext::new("calculate_sma", "simple_enhanced_engine_v2"),
            })?;
        let rsi = crate::core_utils::MathUtils::calculate_rsi(&prices, 14)
            .map_err(|e| TradingError::General {
                message: format!("RSI calculation failed: {}", e),
                context: ErrorContext::new("calculate_rsi", "simple_enhanced_engine_v2"),
            })?;
        let atr = crate::core_utils::MathUtils::calculate_atr(historical_candles, 14)
            .map_err(|e| TradingError::General {
                message: format!("ATR calculation failed: {}", e),
                context: ErrorContext::new("calculate_atr", "simple_enhanced_engine_v2"),
            })?;
        
        crate::trading_info!(LogCategory::Trading, "📊 Technical indicators for token {}: SMA20={:.2}, SMA50={:.2}, RSI={:.2}, ATR={:.2}", 
            token, sma_20, sma_50, rsi, atr);
        
        let current_price = current_candle.close;
        let _volume = current_candle.volume;
        
        // Strategy Logic: Simple Moving Average Crossover with RSI and ATR
        let signal = if current_price > sma_20 && sma_20 > sma_50 && rsi < 70.0 {
            // BULLISH SIGNAL
            let entry_price = current_price;
            let stop_loss = self.calculate_stop_loss(entry_price, atr, true)?;
            let target = self.calculate_target(entry_price, atr, true)?;
            let quantity = self.calculate_position_size(entry_price, stop_loss, target)?;
            
            crate::trading_info!(LogCategory::Trading, "📈 BULLISH signal for token {}: Entry={:.2}, Target={:.2}, StopLoss={:.2}, Qty={}", 
                token, entry_price, target, stop_loss, quantity);
            
            Some(crate::models::TradingSignal::Buy {
                instrument_token: token,
                quantity,
                price: Some(entry_price),
                reason: format!("SMA Crossover: Entry={:.2}, Target={:.2}, SL={:.2}", entry_price, target, stop_loss),
            })
        } else if current_price < sma_20 && sma_20 < sma_50 && rsi > 30.0 {
            // BEARISH SIGNAL
            let entry_price = current_price;
            let stop_loss = self.calculate_stop_loss(entry_price, atr, false)?;
            let target = self.calculate_target(entry_price, atr, false)?;
            let quantity = self.calculate_position_size(entry_price, stop_loss, target)?;
            
            crate::trading_info!(LogCategory::Trading, "📉 BEARISH signal for token {}: Entry={:.2}, Target={:.2}, StopLoss={:.2}, Qty={}", 
                token, entry_price, target, stop_loss, quantity);
            
            Some(crate::models::TradingSignal::Sell {
                instrument_token: token,
                quantity,
                price: Some(entry_price),
                reason: format!("SMA Crossover: Entry={:.2}, Target={:.2}, SL={:.2}", entry_price, target, stop_loss),
            })
        } else {
            // HOLD SIGNAL
            crate::trading_info!(LogCategory::Trading, "➡️ HOLD signal for token {}: Price={:.2}, SMA20={:.2}, RSI={:.2}", 
                token, current_price, sma_20, rsi);
            
            Some(crate::models::TradingSignal::Hold {
                instrument_token: token,
                reason: format!("No clear signal: Price={:.2}, SMA20={:.2}, RSI={:.2}", current_price, sma_20, rsi),
            })
        };
        
        Ok(signal)
    }

    // Mathematical functions removed - use crate::core_utils::MathUtils directly

    /// Calculate stop loss based on ATR
    fn calculate_stop_loss(&self, entry_price: f64, atr: f64, is_long: bool) -> TradingResult<f64> {
        let atr_multiplier = 2.0; // 2x ATR for stop loss
        let stop_distance = atr * atr_multiplier;
        
        if is_long {
            Ok(entry_price - stop_distance)
        } else {
            Ok(entry_price + stop_distance)
        }
    }

    /// Calculate target based on ATR
    fn calculate_target(&self, entry_price: f64, atr: f64, is_long: bool) -> TradingResult<f64> {
        let atr_multiplier = 3.0; // 3x ATR for target (1.5:1 risk-reward ratio)
        let target_distance = atr * atr_multiplier;
        
        if is_long {
            Ok(entry_price + target_distance)
        } else {
            Ok(entry_price - target_distance)
        }
    }

    /// Calculate position size based on risk management
    fn calculate_position_size(&self, _entry_price: f64, _stop_loss: f64, _target: f64) -> TradingResult<u64> {
        // For now, just return 1 quantity per order as requested
        Ok(1)
    }

    /// Execute strategy signal through order manager
    async fn execute_strategy_signal(&mut self, token: u64, signal: crate::models::TradingSignal) -> TradingResult<()> {
        crate::trading_info!(LogCategory::Trading, "🎯 Executing strategy signal for token {}: {:?}", token, signal);
        
        // TODO: Implement order execution when order_manager is available
        // Create position sizing parameters
        let sizing = crate::order_manager::PositionSizing {
            max_position_value: 50000.0, // Max 50k per position
            risk_per_trade: 0.02, // 2% risk per trade
            current_equity: 100000.0, // This should come from account balance
        };
        
        // Execute signal through OrderManager
        match self.order_manager.execute_signal(signal.clone(), sizing).await {
            Ok(result) => {
                if result.success {
                    crate::trading_info!(LogCategory::Trading, "✅ Order executed successfully: {}", result.message);
                    if let Some(order_id) = result.order_id {
                        crate::trading_info!(LogCategory::Trading, "📋 Order ID: {}", order_id);
                        
                        // Track this token as having an active order
                        self.active_order_tokens.insert(token);
                        crate::trading_info!(LogCategory::Trading, "📝 Token {} added to active orders list", token);
                        
                        // Store order details for dynamic management
                        self.store_order_details_for_dynamic_management(token, signal).await?;
                    }
                } else {
                    crate::trading_warn!(LogCategory::Trading, "⚠️ Order execution failed: {}", result.message);
                }
            }
            Err(e) => {
                crate::trading_error!(LogCategory::Trading, "❌ Order execution error: {}", e);
            }
        }
        
        // TODO: Monitor live tick data for active order tokens
        // TODO: Calculate dynamic proximity thresholds using ATR
        // TODO: Place target/stop loss orders when price gets close
        // TODO: Use intelligent timing (avoid placing too early/late)

        Ok(())
    }

    /// Keep system alive for live data processing
    async fn keep_alive_for_live_data(&mut self) -> TradingResult<()> {
        crate::trading_info!(LogCategory::Trading, "🔄 Starting continuous live data processing...");
        
        self.is_running = true;
        
        // Start event listener
        self.start_event_listener().await?;
        
        // Main event loop
        while self.is_running {
            tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
            
            // Check if we should still be running
            if !self.market_validator.is_trading_day(&chrono::Utc::now()) {
                let now = chrono::Utc::now();
                let ist_offset = chrono::FixedOffset::east_opt(5 * 3600 + 30 * 60).unwrap();
                let now_ist = now.with_timezone(&ist_offset);
                
                // Calculate time until next trading day
                let next_trading_day = self.calculate_next_trading_day(now_ist);
                let time_until_market = next_trading_day.signed_duration_since(now_ist);
                
                crate::trading_info!(LogCategory::Trading, "💤 Not a trading day - system will wait");
                crate::trading_info!(LogCategory::Trading, "⏰ Market opens in {}d {}h {}m", 
                    time_until_market.num_days(), 
                    time_until_market.num_hours() % 24, 
                    time_until_market.num_minutes() % 60
                );
                
                // Sleep for 1 hour but show progress every 10 minutes
                for _ in 0..6 {
                    tokio::time::sleep(tokio::time::Duration::from_secs(600)).await; // 10 minutes
                    let current_time = chrono::Utc::now();
                    let current_ist = current_time.with_timezone(&ist_offset);
                    let remaining = next_trading_day.signed_duration_since(current_ist);
                    crate::trading_info!(LogCategory::Trading, "⏰ Still waiting... Market opens in {}d {}h {}m", 
                        remaining.num_days(), 
                        remaining.num_hours() % 24, 
                        remaining.num_minutes() % 60
                    );
                }
            }
        }
        
        Ok(())
    }

    /// Calculate next trading day
    fn calculate_next_trading_day(&self, now_ist: chrono::DateTime<chrono::FixedOffset>) -> chrono::DateTime<chrono::FixedOffset> {
        let mut current_date = now_ist.date_naive();
        let ist_offset = chrono::FixedOffset::east_opt(5 * 3600 + 30 * 60).unwrap();
        
        // Find next trading day
        loop {
            current_date = current_date.succ_opt().unwrap_or(current_date);
            let is_weekend = current_date.weekday() == chrono::Weekday::Sat || 
                           current_date.weekday() == chrono::Weekday::Sun;
            let is_holiday = crate::market_utils::MarketUtils::is_nse_holiday(current_date, &[]);
            
            if !is_weekend && !is_holiday {
                // Found next trading day, return 9:15 AM IST
                return current_date.and_hms_opt(9, 15, 0).unwrap()
                    .and_local_timezone(ist_offset).unwrap();
            }
        }
    }

    /// Start event listener to handle WebSocket events
    async fn start_event_listener(&mut self) -> TradingResult<()> {
        crate::trading_info!(LogCategory::Trading, "👂 Starting event listener...");
        
        // Get event bus from websocket manager
        let event_bus = self.websocket_manager.get_event_bus();
        let mut event_receiver = event_bus.subscribe();
        
        // Spawn event listener task (simplified to avoid Send issues)
        tokio::spawn(async move {
            crate::trading_info!(LogCategory::Trading, "🎧 Event listener started - waiting for events...");
            
            while let Ok(event) = event_receiver.recv().await {
                match event {
                    crate::models::Event::Market(market_event) => {
                        match market_event {
                            crate::models::MarketEvent::QuoteUpdate(quote) => {
                                crate::trading_info!(LogCategory::Trading, "📊 Quote update: Token={}, LTP={:.2}", 
                                    quote.instrument_token, quote.last_price);
                                
                                // TODO: Handle strategy trigger when new 1H candle is built
                                // This will be implemented when we have a proper event handling system
                            },
                            crate::models::MarketEvent::ConnectionLost => {
                                crate::trading_warn!(LogCategory::Trading, "⚠️ WebSocket connection lost");
                            },
                            crate::models::MarketEvent::ConnectionRestored => {
                                crate::trading_info!(LogCategory::Trading, "✅ WebSocket connection restored");
                            },
                            _ => {
                                crate::trading_debug!(LogCategory::Trading, "📨 Market event: {:?}", market_event);
                            }
                        }
                    },
                    crate::models::Event::Trading(signal) => {
                        crate::trading_info!(LogCategory::Trading, "🎯 Trading signal received: {:?}", signal);
                    },
                    crate::models::Event::System(system_event) => {
                        crate::trading_info!(LogCategory::Trading, "⚙️ System event: {:?}", system_event);
                    }
                }
            }
            
            crate::trading_warn!(LogCategory::Trading, "⚠️ Event listener stopped - no more events");
        });
        
        Ok(())
    }

    /// Start smart background data management system
    async fn start_background_gap_checking(&mut self) -> TradingResult<()> {
        crate::trading_info!(LogCategory::Trading, "🧠 Starting smart background data management system...");
        
        // Spawn smart data management tasks - use updated DataManager with tokens
        crate::trading_info!(LogCategory::Trading, "🔍 Cloning DataManager for background tasks...");
        let mut data_downloader = self.data_downloader.clone();
        let _live_processor = self.live_data_processor.clone();
        
        crate::trading_info!(LogCategory::Trading, "🔍 Cloning DataManager 1...");
        let mut data_manager_1 = self.data_manager.clone(); // This now has tokens loaded
        
        crate::trading_info!(LogCategory::Trading, "🔍 Cloning DataManager 2...");
        let mut data_manager_2 = self.data_manager.clone(); // This now has tokens loaded
        
        crate::trading_info!(LogCategory::Trading, "🔍 Cloning DataManager 3...");
        let _data_manager_3 = self.data_manager.clone(); // This now has tokens loaded
        
        // Verify tokens are loaded in the cloned DataManager
        crate::trading_info!(LogCategory::Trading, "🔍 Checking token count in cloned DataManager...");
        let token_count = data_manager_1.get_all_subscribed_tokens().len();
        crate::trading_info!(LogCategory::Trading, "🔍 Background task DataManager has {} tokens loaded", token_count);
        
        // Run one-time gap detection first using the DataManager with loaded tokens
        crate::trading_info!(LogCategory::Trading, "🔍 Running ONE-TIME gap detection at startup...");
        let mut data_downloader_with_tokens = DataDownloader::new(data_manager_1.clone(), self.api.clone(), self.rate_limiter.clone());
        if let Err(e) = data_downloader_with_tokens.smart_gap_detection_and_fill().await {
            crate::trading_error!(LogCategory::Trading, "❌ One-time gap detection failed: {}", e);
        } else {
            crate::trading_info!(LogCategory::Trading, "✅ One-time gap detection completed");
        }
        
        // Task 1: Smart 1M candle building (every minute during market hours)
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(60));
            loop {
                interval.tick().await;
                
                // Check if we're in trading hours (9:15 AM to 3:30 PM IST)
                let now = chrono::Utc::now();
                let ist_offset = chrono::FixedOffset::east_opt(5 * 3600 + 30 * 60).unwrap();
                let now_ist = now.with_timezone(&ist_offset);
                
                // Only process during trading hours: 9:15 AM to 3:30 PM
                if (now_ist.hour() == 9 && now_ist.minute() >= 15) || 
                   (now_ist.hour() >= 10 && now_ist.hour() < 15) ||
                   (now_ist.hour() == 15 && now_ist.minute() <= 30) {
                    
                    // Check if it's a trading day
                    if now_ist.weekday() != chrono::Weekday::Sat && 
                       now_ist.weekday() != chrono::Weekday::Sun {
                        
                        let tokens = data_manager_1.get_all_subscribed_tokens();
                        crate::trading_info!(LogCategory::Trading, "🕐 Building 1M candles for minute: {} (Processing {} tokens)", now_ist.format("%H:%M"), tokens.len());
                        
                        // Aggregate ticks into 1-minute candles for all subscribed tokens
                        for token in tokens {
                            if let Err(e) = data_manager_1.aggregate_ticks_to_minute_candles(token) {
                                crate::trading_error!(LogCategory::Trading, "❌ Failed to aggregate ticks for token {}: {}", token, e);
                            }
                        }
                        
                        // Save the aggregated candles
                        if let Err(e) = data_manager_1.save_store() {
                            crate::trading_error!(LogCategory::Trading, "❌ Failed to save 1M candles: {}", e);
                        } else {
                            crate::trading_info!(LogCategory::Trading, "✅ 1M candles built and saved successfully");
                        }
                    }
                }
            }
        });
        
        // Task 2: Smart 1H candle building (timestamp-aware, not fixed times)
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(60));
            loop {
                interval.tick().await;
                
                let now = chrono::Utc::now();
                let ist_offset = chrono::FixedOffset::east_opt(5 * 3600 + 30 * 60).unwrap();
                let now_ist = now.with_timezone(&ist_offset);
                
                // Only process during market hours and trading days
                if (now_ist.hour() == 9 && now_ist.minute() >= 15) || 
                   (now_ist.hour() >= 10 && now_ist.hour() < 15) ||
                   (now_ist.hour() == 15 && now_ist.minute() <= 30) {
                    
                    if now_ist.weekday() != chrono::Weekday::Sat && 
                       now_ist.weekday() != chrono::Weekday::Sun {
                        
                        // Smart 1H candle building based on data timestamps
                        match data_manager_2.smart_build_hourly_candle_if_needed(now_ist).await {
                            Ok(Some(hour_info)) => {
                                crate::trading_info!(LogCategory::Trading, "🕐 Built 1H candle: {} to {} ({} minutes)", 
                                    hour_info.start.format("%H:%M"), 
                                    hour_info.end.format("%H:%M"),
                                    hour_info.minute_count
                                );
                            }
                            Ok(None) => {
                                // No candle built - not enough data yet
                            }
                            Err(e) => crate::trading_error!(LogCategory::Trading, "❌ Failed to build smart 1H candle: {}", e),
                        }
                    }
                }
            }
        });
        
        // Task 3: ONE-TIME gap detection at startup only
        let api_clone = self.api.clone();
        let rate_limiter_clone = self.rate_limiter.clone();
        let data_manager_for_gap_detection = self.data_manager.clone();
        tokio::spawn(async move {
            crate::trading_info!(LogCategory::Trading, "🔍 Running ONE-TIME gap detection at startup...");
            let mut data_downloader_with_tokens = DataDownloader::new(data_manager_for_gap_detection, api_clone, rate_limiter_clone);
            match data_downloader_with_tokens.smart_gap_detection_and_fill().await {
                Ok(()) => crate::trading_info!(LogCategory::Trading, "✅ One-time gap detection completed"),
                Err(e) => crate::trading_error!(LogCategory::Trading, "❌ One-time gap detection failed: {}", e),
            }
        });
        
        Ok(())
    }

    /// Stop the system
    pub fn stop(&mut self) {
        crate::trading_info!(LogCategory::Trading, "🛑 Stopping trading system...");
        self.is_running = false;
        crate::trading_info!(LogCategory::Trading, "✅ Trading system stopped");
    }

    /// Remove token from active orders (call when order is completed/cancelled)
    pub fn remove_active_order(&mut self, token: u64) {
        if self.active_order_tokens.remove(&token) {
            crate::trading_info!(LogCategory::Trading, "📝 Token {} removed from active orders list", token);
        }
    }

    /// Get active orders count
    pub fn get_active_orders_count(&self) -> usize {
        self.active_order_tokens.len()
    }

    /// Get system status
    pub fn get_status(&self) -> String {
        let market_status = self.market_validator.get_market_status();
        let token_count = self.subscribed_tokens.len();
        let is_running = self.is_running;
        let active_orders = self.active_order_tokens.len();
        
        format!(
            "Trading System Status:\n\
            - Running: {}\n\
            - Market: {}\n\
            - Subscribed Tokens: {}\n\
            - Active Orders: {}\n\
            - API Usage: {}",
            is_running,
            market_status,
            token_count,
            active_orders,
            self.rate_limiter.get_remaining_calls()
        )
    }

    // ===== DYNAMIC ORDER MANAGEMENT SYSTEM =====

    /// Store order details for dynamic target/stop loss management
    async fn store_order_details_for_dynamic_management(&mut self, token: u64, signal: crate::models::TradingSignal) -> TradingResult<()> {
        // Get current price and calculate ATR
        let current_price = self.dynamic_order_manager.get_current_price(token).await?;
        let atr = self.dynamic_order_manager.calculate_current_atr(token).await?;
        
        // Calculate target and stop loss based on signal
        let (target_price, stop_loss_price) = match signal {
            crate::models::TradingSignal::Buy { quantity: _quantity, price, .. } => {
                let entry = price.unwrap_or(current_price);
                let target = self.calculate_target(entry, atr, true)?;
                let stop_loss = self.calculate_stop_loss(entry, atr, true)?;
                (target, stop_loss)
            },
            crate::models::TradingSignal::Sell { quantity: _quantity, price, .. } => {
                let entry = price.unwrap_or(current_price);
                let target = self.calculate_target(entry, atr, false)?;
                let stop_loss = self.calculate_stop_loss(entry, atr, false)?;
                (target, stop_loss)
            },
            _ => return Ok(()), // Skip Hold signals
        };

        // Store in dynamic order manager
        self.dynamic_order_manager.store_order_details(
            token, 
            signal, 
            current_price, 
            target_price, 
            stop_loss_price, 
            atr
        ).await?;

        Ok(())
    }

}