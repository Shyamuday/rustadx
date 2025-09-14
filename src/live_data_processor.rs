use crate::data_manager::DataManager;
use crate::data_models::{CandleData, TickData};
use crate::events::EventBus;
use crate::enhanced_error::TradingResult;
use crate::logger::LogCategory;
use tokio::time::Duration;
use chrono::Timelike;

/// Processes and stores live market data
#[derive(Clone)]
pub struct LiveDataProcessor {
    data_manager: DataManager,
    event_bus: EventBus,
}

impl LiveDataProcessor {
    pub fn new(data_manager: DataManager, event_bus: EventBus) -> Self {
        Self {
            data_manager,
            event_bus,
        }
    }

    /// Start live data storage and processing
    pub async fn start_live_data_storage(&mut self) -> TradingResult<()> {
        crate::trading_info!(LogCategory::Data, "💾 Starting live data storage...");
        
        // Create data/live directory if it doesn't exist
        std::fs::create_dir_all("data/live").map_err(|e| {
            anyhow::anyhow!("Failed to create data/live directory: {}", e)
        })?;
        
        // Start live data processing task
        let mut event_receiver = self.event_bus.subscribe();
        let mut data_manager = self.data_manager.clone();
        
        tokio::spawn(async move {
            crate::trading_info!(LogCategory::Data, "🔄 Live data storage task started");
            let mut tick_count = 0u32;
            let mut last_save_time = std::time::Instant::now();
            let save_interval = Duration::from_secs(5); // Save every 5 seconds
            
            while let Ok(event) = event_receiver.recv().await {
                match event {
                    crate::models::Event::Market(crate::models::MarketEvent::QuoteUpdate(quote)) => {
                        // Save live tick data
                        let tick = crate::data_models::TickData {
                            timestamp: crate::market_utils::MarketUtils::now_utc(),
                            price: quote.last_price,
                            volume: quote.quantity.unwrap_or(0),
                            bid: quote.ohlc.as_ref().map(|o| o.low),
                            ask: quote.ohlc.as_ref().map(|o| o.high),
                            last_trade_time: quote.last_trade_time,
                        };
                        
                        // Add to data manager with symbol
                        let symbol = data_manager.get_symbol_for_token(quote.instrument_token)
                            .unwrap_or_else(|| format!("TOKEN_{}", quote.instrument_token));
                        if let Err(e) = data_manager.add_live_tick_with_symbol(quote.instrument_token, &symbol, tick) {
                            crate::trading_error!(LogCategory::Data, "❌ Failed to add live tick: {}", e);
                        }
                        
                        tick_count += 1;
                        
                        // Save data periodically
                        let should_save = last_save_time.elapsed() >= save_interval || tick_count % 100 == 0;
                        if should_save && tick_count > 0 {
                            if let Err(e) = data_manager.save_store() {
                                crate::trading_error!(LogCategory::Data, "❌ Failed to save store: {}", e);
                            }
                            last_save_time = std::time::Instant::now();
                            crate::trading_info!(LogCategory::Data, "💾 Saved {} live ticks to data/live/", tick_count);
                        }
                    }
                    _ => {
                        // Handle other events if needed
                    }
                }
            }
        });
        
        crate::trading_info!(LogCategory::Data, "✅ Live data storage started - saving tick-by-tick data for all tokens");
        Ok(())
    }

    /// Start 1-minute candle creation from live data
    pub async fn start_minute_candle_creation(&mut self) -> TradingResult<()> {
        crate::trading_info!(LogCategory::Data, "🕐 Starting 1-minute candle creation from live data...");
        
        let mut data_manager = self.data_manager.clone();
        
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_secs(60)); // Every minute
            
            loop {
                interval.tick().await;
                
                // Get all live minute candles and convert to historical
                for token in data_manager.get_all_subscribed_tokens() {
                    let minute_candles = data_manager.get_live_minute_candles(token);
                    let candle_count = minute_candles.len();
                    if candle_count > 0 {
                        for candle in minute_candles {
                            // Add to historical 1M data
                            if let Err(e) = data_manager.add_historical_minute_candle(token, candle.clone()) {
                                crate::trading_error!(LogCategory::Data, "❌ Failed to add historical minute candle: {}", e);
                            }
                        }
                        
                        // Clear live candles after adding to historical
                        let _ = data_manager.remove_live_minute_candles(token, candle_count);
                    }
                }
                
                // Save updated historical data
                if let Err(e) = data_manager.save_store() {
                    crate::trading_error!(LogCategory::Data, "❌ Failed to save updated historical data: {}", e);
                }
            }
        });
        
        crate::trading_info!(LogCategory::Data, "✅ 1-minute candle creation started - updating historical data continuously");
        Ok(())
    }

    /// Process live data continuously
    pub async fn process_live_data_continuous(&mut self) -> TradingResult<()> {
        crate::trading_info!(LogCategory::Data, "🔄 Starting continuous live data processing...");
        
        let mut event_receiver = self.event_bus.subscribe();
        let mut data_manager = self.data_manager.clone();
        
        tokio::spawn(async move {
            crate::trading_info!(LogCategory::Data, "🔄 Continuous live data processing started");
            
            while let Ok(event) = event_receiver.recv().await {
                match event {
                    crate::models::Event::Market(crate::models::MarketEvent::QuoteUpdate(quote)) => {
                        // Process the quote update
                        if let Err(e) = Self::process_quote_update(&mut data_manager, quote).await {
                            crate::trading_error!(LogCategory::Data, "❌ Failed to process quote update: {}", e);
                        }
                    }
                    _ => {
                        // Handle other events
                    }
                }
            }
        });
        
        crate::trading_info!(LogCategory::Data, "✅ Continuous live data processing started");
        Ok(())
    }

    /// Process a single quote update
    async fn process_quote_update(
        data_manager: &mut DataManager,
        quote: crate::models::Quote,
    ) -> TradingResult<()> {
        // Add live tick data
        let tick = crate::data_models::TickData {
            timestamp: crate::market_utils::MarketUtils::now_utc(),
            price: quote.last_price,
            volume: quote.quantity.unwrap_or(0),
            bid: quote.ohlc.as_ref().map(|o| o.low),
            ask: quote.ohlc.as_ref().map(|o| o.high),
            last_trade_time: quote.last_trade_time,
        };
        
        // Add to data manager with symbol
        let symbol = data_manager.get_symbol_for_token(quote.instrument_token)
            .unwrap_or_else(|| format!("TOKEN_{}", quote.instrument_token));
        data_manager.add_live_tick_with_symbol(quote.instrument_token, &symbol, tick)?;
        
        // Create minute candle if needed
        Self::create_minute_candle_if_needed(data_manager, quote.instrument_token).await?;
        
        Ok(())
    }

    /// Create minute candle if needed
    async fn create_minute_candle_if_needed(
        _data_manager: &mut DataManager,
        _instrument_token: u64,
    ) -> TradingResult<()> {
        // This would contain logic to create minute candles from live ticks
        // For now, we'll implement this in the main engine
        Ok(())
    }

    /// Build minute candles from WebSocket data (smart real-time building)
    pub async fn build_minute_candles_from_websocket(&mut self) -> TradingResult<()> {
        crate::trading_info!(LogCategory::Data, "🕐 Building 1M candles from WebSocket data...");
        
        let now = chrono::Utc::now();
        let ist_offset = chrono::FixedOffset::east_opt(5 * 3600 + 30 * 60).unwrap();
        let now_ist = now.with_timezone(&ist_offset);
        
        // Get the current minute timestamp (rounded down to minute boundary)
        let minute_timestamp = now_ist
            .with_second(0)
            .and_then(|dt| dt.with_nanosecond(0))
            .unwrap()
            .with_timezone(&chrono::Utc);
        
        // Process each subscribed token
        for token in self.data_manager.get_all_subscribed_tokens() {
            // Get ticks for the current minute
            let ticks = self.data_manager.get_ticks_for_minute(token, minute_timestamp).await?;
            
            if !ticks.is_empty() {
                // Build candle from ticks
                let candle = self.build_candle_from_ticks(&ticks, minute_timestamp)?;
                
                // Add to live minute candles
                self.data_manager.add_live_minute_candle(token, candle)?;
                
                crate::trading_info!(LogCategory::Data, "✅ Built 1M candle for token {} at {}", token, now_ist.format("%H:%M"));
            } else {
                // No ticks for this minute - try to download from API
                crate::trading_info!(LogCategory::Data, "⚠️ No WebSocket data for token {} at {}, trying API...", token, now_ist.format("%H:%M"));
                
                match self.try_download_missing_minute(token, minute_timestamp).await {
                    Ok(Some(candle)) => {
                        self.data_manager.add_live_minute_candle(token, candle)?;
                        crate::trading_info!(LogCategory::Data, "✅ Downloaded missing 1M candle for token {}", token);
                    }
                    Ok(None) => {
                        // Create blank candle to maintain continuity
                        let blank_candle = self.create_blank_candle(minute_timestamp);
                        self.data_manager.add_live_minute_candle(token, blank_candle)?;
                        crate::trading_info!(LogCategory::Data, "📝 Created blank 1M candle for token {} (no data available)", token);
                    }
                    Err(e) => {
                        crate::trading_error!(LogCategory::Data, "❌ Failed to download missing minute for token {}: {}", token, e);
                        // Still create blank candle
                        let blank_candle = self.create_blank_candle(minute_timestamp);
                        self.data_manager.add_live_minute_candle(token, blank_candle)?;
                    }
                }
            }
        }
        
        Ok(())
    }

    /// Try to download missing minute data from API
    async fn try_download_missing_minute(&self, _token: u64, _timestamp: chrono::DateTime<chrono::Utc>) -> TradingResult<Option<CandleData>> {
        // Implementation would call API to get missing minute data
        // For now, return None (no data available)
        Ok(None)
    }

    /// Create a blank candle for missing data
    fn create_blank_candle(&self, timestamp: chrono::DateTime<chrono::Utc>) -> CandleData {
        CandleData {
            timestamp,
            open: 0.0,
            high: 0.0,
            low: 0.0,
            close: 0.0,
            volume: 0,
        }
    }

    /// Build candle from ticks
    fn build_candle_from_ticks(&self, ticks: &[TickData], timestamp: chrono::DateTime<chrono::Utc>) -> TradingResult<CandleData> {
        if ticks.is_empty() {
            return Ok(self.create_blank_candle(timestamp));
        }

        let open = ticks[0].price;
        let mut high = ticks[0].price;
        let mut low = ticks[0].price;
        let close = ticks[ticks.len() - 1].price;
        let mut volume = 0;

        for tick in ticks {
            if tick.price > high {
                high = tick.price;
            }
            if tick.price < low {
                low = tick.price;
            }
            volume += tick.volume;
        }

        Ok(CandleData {
            timestamp,
            open,
            high,
            low,
            close,
            volume,
        })
    }
}
