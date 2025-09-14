use anyhow::Result;
use crate::logger::LogCategory;
use futures_util::{SinkExt, StreamExt};
use serde_json::json;
use tungstenite::protocol::Message;

use crate::credentials::load_trading_credentials;
use crate::data_manager::DataManager;
// use crate::timezone_utils; // Moved to unused/
use crate::binary_parser::BinaryParser;

/// WebSocket test functionality
pub struct WebSocketTest;

impl WebSocketTest {
    /// Run WebSocket connection test
    pub async fn run_websocket_test() -> Result<()> {
        crate::trading_info!(LogCategory::WebSocket, "🧪 Starting WebSocket Connection Test");
        
        // Load trading credentials
        let kite_credentials = load_trading_credentials("trading_credentials.json").await?;
        let credentials = kite_credentials;
        
        // Load tradable tokens using centralized manager
        crate::trading_info!(LogCategory::WebSocket, "📋 Loading tradable tokens using centralized manager...");
        use crate::token_manager::{ensure_tokens_loaded, print_token_summary};
        ensure_tokens_loaded().await?;
        print_token_summary().await?;
        
        // Create persistent data manager for live data storage
        let mut data_manager = DataManager::new("trading_data.json");
        crate::trading_info!(LogCategory::WebSocket, "📁 Data manager initialized for live data storage");
        
        // Get all tradable tokens
        use crate::token_manager::get_all_tokens;
        let all_tokens = get_all_tokens().await?;
        crate::trading_info!(LogCategory::WebSocket, "🔗 Subscribing to {} tokens...", all_tokens.len());
        
        // Create token-to-symbol mapping for file naming
        let mut token_to_symbol = std::collections::HashMap::new();
        for token_info in all_tokens.iter() {
            token_to_symbol.insert(token_info.token as u64, token_info.symbol.clone());
        }
        crate::trading_info!(LogCategory::WebSocket, "📝 Created token-to-symbol mapping for {} tokens", token_to_symbol.len());
        
        // Use all available tokens (WebSocket supports up to 3000 tokens)
        let tokens_to_subscribe: Vec<u64> = all_tokens.iter()
            .map(|t| t.token as u64)
            .collect();
            
        crate::trading_info!(LogCategory::WebSocket, "✅ Subscribed to {} tokens", tokens_to_subscribe.len());
        crate::trading_info!(LogCategory::WebSocket, "🚀 Starting WebSocket connection test...");
        
        // Direct WebSocket connection with integrated data processing - NO EVENT BUS
        let mut tick_count = 0u32;
        let mut last_save_time = std::time::Instant::now();
        let save_interval = std::time::Duration::from_secs(5); // Save every 5 seconds
        
        // Create WebSocket connection directly
        let access_token = credentials.access_token
            .as_ref()
            .ok_or(anyhow::anyhow!("No access token"))?;

        // Generate UID timestamp like the official implementation
        let uid = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis();
        
        let ws_url = format!(
            "{}?api_key={}&access_token={}&uid={}",
            credentials.websocket_url,
            credentials.api_key,
            access_token,
            uid
        );

        crate::trading_info!(LogCategory::WebSocket, "🔌 Connecting to WebSocket: {}", ws_url);
        
        // Connect to WebSocket
        let (ws_stream, response) = tokio_tungstenite::connect_async(url::Url::parse(&ws_url)?).await?;
        crate::trading_info!(LogCategory::WebSocket, "✅ WebSocket connected successfully");
        crate::trading_info!(LogCategory::WebSocket, "📡 Response status: {}", response.status());
        
        let (mut write, mut read) = ws_stream.split();

        // Subscribe to tokens
        let subscription_message = json!({
            "a": "subscribe",
            "v": tokens_to_subscribe
        });

        let message = Message::Text(subscription_message.to_string());
        write.send(message).await?;
        
        crate::trading_info!(LogCategory::WebSocket, "📡 Subscribed to tokens: {:?}", tokens_to_subscribe);
        
        // Set mode to "full" for all tokens to get complete data
        let mode_message = json!({
            "a": "mode",
            "v": ["full", tokens_to_subscribe]
        });

        let mode_msg = Message::Text(mode_message.to_string());
        write.send(mode_msg).await?;
        
        crate::trading_info!(LogCategory::WebSocket, "⚙️ Set mode to 'full' for tokens: {:?}", tokens_to_subscribe);

        // Process WebSocket messages directly - NO EVENT BUS
        while let Some(msg) = read.next().await {
            match msg {
                Ok(Message::Text(text)) => {
                    // Handle text messages (orders, errors, etc.)
                    if let Ok(data) = serde_json::from_str::<serde_json::Value>(&text) {
                        if let Some(msg_type) = data.get("type").and_then(|t| t.as_str()) {
                            match msg_type {
                                "error" => {
                                    if let Some(error_msg) = data.get("data").and_then(|d| d.as_str()) {
                                        crate::trading_error!(LogCategory::WebSocket,  "❌ WebSocket error: {}", error_msg);
                                    }
                                }
                                _ => {
                                    crate::trading_debug!(LogCategory::WebSocket, "📨 WebSocket message: {}", msg_type);
                                }
                            }
                        }
                    }
                }
                Ok(Message::Binary(data)) => {
                    // Process binary data directly
                    if data.is_empty() {
                        continue;
                    }

                    // Check if it's a heartbeat (1 byte)
                    if data.len() == 1 {
                        crate::trading_debug!(LogCategory::WebSocket, "💓 Heartbeat received");
                        continue;
                    }

                    // Parse binary data according to KiteConnect's format
                    let ticks = BinaryParser::parse_binary_data(&data)?;
                    
                    // Process ticks directly - NO EVENT BUS
                    for tick in ticks {
                        // Convert quote to tick data
                        let tick_data = crate::data_models::TickData {
                            timestamp: crate::market_utils::MarketUtils::now_utc(),
                            price: tick.last_price,
                            volume: tick.quantity.unwrap_or(0),
                            bid: None,
                            ask: None,
                            last_trade_time: tick.last_trade_time,
                        };
                        
                        // Get symbol name for file naming
                        let symbol_name = if let Some(symbol) = token_to_symbol.get(&tick.instrument_token) {
                            symbol.clone()
                        } else {
                            format!("TOKEN_{}", tick.instrument_token)
                        };
                        
                        // Save live tick data directly with symbol name
                        if let Err(e) = data_manager.add_live_tick_with_symbol(tick.instrument_token, &symbol_name, tick_data) {
                            crate::trading_error!(LogCategory::WebSocket,  "❌ Failed to save live tick: {}", e);
                        } else {
                            tick_count += 1;
                            
                            // Log every 50 ticks
                            if tick_count % 50 == 0 {
                                crate::trading_info!(LogCategory::WebSocket, "📊 Processed {} ticks ({} - {})", tick_count, symbol_name, tick.instrument_token);
                            }
                        }
                    }
                }
                Ok(Message::Close(_)) => {
                    crate::trading_warn!(LogCategory::WebSocket, "🔌 WebSocket connection closed by server");
                    break;
                }
                Err(e) => {
                    crate::trading_error!(LogCategory::WebSocket,  "❌ WebSocket error: {}", e);
                    break;
                }
                _ => {}
            }
            
            // Save data periodically (every 5 seconds or every 100 ticks)
            let should_save = last_save_time.elapsed() >= save_interval || tick_count % 100 == 0;
            if should_save && tick_count > 0 {
                if let Err(e) = data_manager.save_store() {
                    crate::trading_error!(LogCategory::WebSocket,  "❌ Failed to save store: {}", e);
                } else {
                    crate::trading_info!(LogCategory::WebSocket, "💾 Data store saved to files (processed {} ticks)", tick_count);
                }
                last_save_time = std::time::Instant::now();
            }
        }
        
        Ok(())
    }
}
