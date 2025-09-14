use crate::credentials::KiteCredentials;
use crate::enhanced_error::{TradingError, ErrorContext, TradingResult};
use crate::models::{Quote, MarketEvent, OHLC};
use crate::events::EventBus;
// use crate::timestamp_utils::TimestampUtils;
use futures_util::{SinkExt, StreamExt};
use serde_json::json;
use log::{info, warn, error};
use serde_json::Value;
use tokio::time::{sleep, Duration};
use tungstenite::protocol::Message;

#[derive(Clone)]
pub struct KiteWebSocket {
    credentials: KiteCredentials,
    pub event_bus: EventBus,
    subscribed_tokens: Vec<u64>,
}

impl KiteWebSocket {
    pub fn new(credentials: KiteCredentials, event_bus: EventBus) -> Self {
        Self {
            credentials,
            event_bus,
            subscribed_tokens: Vec::new(),
        }
    }

    pub async fn connect(&mut self) -> TradingResult<()> {
        let access_token = self.credentials.access_token
            .as_ref()
            .ok_or(TradingError::NoAccessToken {
            context: ErrorContext::new("connect", "websocket"),
        })?;

        // Generate UID timestamp like the official implementation
        let uid = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis();
        
        let ws_url = format!(
            "{}?api_key={}&access_token={}&uid={}",
            self.credentials.websocket_url,
            self.credentials.api_key,
            access_token,
            uid
        );

        info!("🔌 Connecting to WebSocket: {}", ws_url);
        info!("🔑 API Key: {}", self.credentials.api_key);
        info!("🔑 Access Token: {}", access_token);
        info!("🆔 UID: {}", uid);

        let (ws_stream, _response) = match tokio_tungstenite::connect_async(url::Url::parse(&ws_url)?).await {
            Ok((ws_stream, response)) => {
                info!("✅ WebSocket connected successfully");
                info!("📡 Response status: {}", response.status());
                info!("📡 Response headers: {:?}", response.headers());
                (ws_stream, response)
            }
            Err(e) => {
                error!("❌ WebSocket connection failed: {}", e);
                error!("🔍 Error details: {:?}", e);
                return Err(e.into());
            }
        };
        
        let (mut write, read) = ws_stream.split();

        // Subscribe to tokens if any
        if !self.subscribed_tokens.is_empty() {
            // Subscribe to tokens
            let subscription_message = json!({
                "a": "subscribe",
                "v": self.subscribed_tokens
            });

            let message = Message::Text(subscription_message.to_string());
            write.send(message).await?;
            
            info!("📡 Subscribed to tokens: {:?}", self.subscribed_tokens);
            
            // Set mode to "full" for all tokens to get complete data
            let mode_message = json!({
                "a": "mode",
                "v": ["full", self.subscribed_tokens]
            });

            let mode_msg = Message::Text(mode_message.to_string());
            write.send(mode_msg).await?;
            
            info!("⚙️ Set mode to 'full' for tokens: {:?}", self.subscribed_tokens);
        } else {
            info!("⚠️ No tokens subscribed, WebSocket connected but no data will be received");
        }

        // Start reading messages
        self.handle_messages(read).await?;

        Ok(())
    }

    pub fn add_subscription(&mut self, instrument_token: u64) {
        if !self.subscribed_tokens.contains(&instrument_token) {
            self.subscribed_tokens.push(instrument_token);
            info!("Added subscription for token: {}", instrument_token);
        }
    }

    pub fn remove_subscription(&mut self, instrument_token: u64) {
        self.subscribed_tokens.retain(|&token| token != instrument_token);
        info!("Removed subscription for token: {}", instrument_token);
    }

    pub async fn subscribe_to_tokens(&mut self, tokens: &[u64]) -> TradingResult<()> {
        self.subscribed_tokens = tokens.to_vec();
        info!("Subscribed to tokens: {:?}", tokens);
        
        // For now, just log that we would send the subscription message
        // The actual subscription will be handled by the WebSocket connection
        info!("📡 Token subscription updated: {:?}", self.subscribed_tokens);
        
        Ok(())
    }

    /// Get the current subscribed tokens
    pub fn get_subscribed_tokens(&self) -> &[u64] {
        &self.subscribed_tokens
    }


    async fn handle_messages(&self, mut read: futures_util::stream::SplitStream<tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>>) -> TradingResult<()> {
        while let Some(msg) = read.next().await {
            match msg {
                Ok(Message::Text(text)) => {
                    if let Err(e) = self.process_text_message(&text).await {
                        error!("Error processing WebSocket text message: {}", e);
                    }
                }
                Ok(Message::Binary(data)) => {
                    info!("📦 Binary message received: {} bytes", data.len());
                    info!("📦 Binary data preview: {:?}", &data[..std::cmp::min(data.len(), 20)]);
                    info!("📦 Full binary data (first 50 bytes): {:?}", &data[..std::cmp::min(data.len(), 50)]);
                    info!("📦 Binary data length: {}", data.len());
                    if let Err(e) = self.process_binary_message(&data).await {
                        error!("Error processing WebSocket binary message: {}", e);
                    }
                }
                Ok(Message::Close(_)) => {
                    warn!("WebSocket connection closed");
                    self.event_bus.publish_market_event(MarketEvent::ConnectionLost);
                    break;
                }
                Err(e) => {
                    error!("WebSocket error: {}", e);
                    self.event_bus.publish_market_event(MarketEvent::ConnectionLost);
                    break;
                }
                _ => {}
            }
        }

        Ok(())
    }



    async fn process_text_message(&self, message: &str) -> TradingResult<()> {
        let data: Value = serde_json::from_str(message)?;
        
        if let Some(msg_type) = data.get("type").and_then(|t| t.as_str()) {
            match msg_type {
                "order" => {
                    info!("📋 Order update received");
                    // Handle order postbacks
                }
                "error" => {
                    if let Some(error_msg) = data.get("data").and_then(|d| d.as_str()) {
                        error!("❌ WebSocket error: {}", error_msg);
                    }
                }
                "message" => {
                    if let Some(msg) = data.get("data").and_then(|d| d.as_str()) {
                        info!("📢 Broker message: {}", msg);
                    }
                }
                _ => {
                    info!("📨 Other message type: {}", msg_type);
                }
            }
        }

        Ok(())
    }


    async fn process_binary_message(&self, data: &[u8]) -> TradingResult<()> {
        if data.is_empty() {
            return Ok(());
        }

        // Check if it's a heartbeat (1 byte)
        if data.len() == 1 {
            info!("💓 Heartbeat received");
            return Ok(());
        }

        info!("📦 Processing binary message: {} bytes", data.len());

        // Parse binary data according to KiteConnect's format
        let ticks = self.parse_binary_data(data)?;
        
        // Batch publish ticks to reduce logging overhead
        let mut published_count = 0;
        for tick in ticks {
            if let Err(e) = self.event_bus.publish_market_event(MarketEvent::QuoteUpdate(tick)) {
                warn!("⚠️ Failed to publish event: {}", e);
                // Don't break the loop - continue processing other ticks
            } else {
                published_count += 1;
            }
        }
        
        // Log batch publishing instead of individual ticks
        if published_count > 0 {
            info!("📤 Published {} QuoteUpdate events", published_count);
        }

        Ok(())
    }


    fn parse_binary_data(&self, data: &[u8]) -> TradingResult<Vec<Quote>> {
        let packets = self.split_packets(data)?;
        let mut ticks = Vec::new();

        for packet in packets {
            if let Ok(tick) = self.parse_tick_packet(&packet) {
                ticks.push(tick);
            }
        }

        Ok(ticks)
    }


    fn split_packets<'a>(&self, data: &'a [u8]) -> TradingResult<Vec<&'a [u8]>> {
        info!("🔍 Splitting packets from {} bytes of data", data.len());
        
        if data.is_empty() {
            info!("🔍 Empty data, returning empty packets");
            return Ok(vec![]);
        }

        // Check if it's a heartbeat (1 byte)
        if data.len() == 1 {
            info!("🔍 Heartbeat detected (1 byte)");
            return Ok(vec![]);
        }

        // For Zerodha WebSocket, the binary data structure is:
        // First 2 bytes: number of packets (SHORT, Big Endian)
        // Then for each packet: 2 bytes length + packet data
        if data.len() < 2 {
            info!("🔍 Data too short ({} bytes), returning empty packets", data.len());
            return Ok(vec![]);
        }

        let num_packets = self.buf_to_u16(&data[0..2])?;
        info!("🔍 Found {} packets in data", num_packets);
        let mut packets = Vec::new();
        let mut offset = 2;

        for i in 0..num_packets {
            if offset + 2 > data.len() {
                info!("🔍 Packet {}: Not enough data for length header", i);
                break;
            }

            // Next 2 bytes: packet length (SHORT, Big Endian)
            let packet_length = self.buf_to_u16(&data[offset..offset + 2])? as usize;
            info!("🔍 Packet {}: Length = {} bytes", i, packet_length);
            offset += 2;

            if offset + packet_length > data.len() {
                info!("🔍 Packet {}: Not enough data for packet content", i);
                break;
            }

            // Extract packet data
            let packet = &data[offset..offset + packet_length];
            info!("🔍 Packet {}: Data = {:?}", i, &packet[..std::cmp::min(packet.len(), 10)]);
            packets.push(packet);
            offset += packet_length;
        }

        Ok(packets)
    }


    fn parse_tick_packet(&self, data: &[u8]) -> TradingResult<Quote> {
        let packet_length = data.len();
        info!("📊 Parsing tick packet: {} bytes", packet_length);
        info!("📊 Packet data: {:?}", &data[..std::cmp::min(data.len(), 20)]);
        
        if data.len() < 8 {
            info!("📊 Packet too short ({} bytes), skipping", data.len());
            return Err(TradingError::General {
                message: "Packet too short".to_string(),
                context: ErrorContext::new("process_binary_message", "websocket"),
            });
        }

        // Parse instrument token (first 4 bytes) - Big Endian
        let instrument_token = self.buf_to_u32(&data[0..4])?;
        info!("📊 Instrument token: {}", instrument_token);
        
        // Determine price divisor based on instrument type
        // For currencies: divide by 10000000, for everything else: divide by 100
        let divisor = if self.is_currency_token(instrument_token) {
            10000000.0
        } else {
            100.0
        };

        // Parse based on packet length (mode) according to Zerodha docs
        match data.len() {
            184 => {
                // Full mode for instruments (184 bytes total)
                // Structure: Token(4) + LTP(4) + LQ(4) + ATP(4) + Vol(4) + BuyQ(4) + SellQ(4) + Open(4) + High(4) + Low(4) + Close(4) + LastTradeTime(4) + OI(4) + OIDayHigh(4) + OIDayLow(4) + Timestamp(4) + LastPriceDayHigh(4) + LastPriceDayLow(4) + NetChange(4) + Depth(5 levels * 8 bytes each = 40 bytes)
                let last_price = if data.len() >= 8 {
                    self.buf_to_i32(&data[4..8])? as f64 / divisor
                } else {
                    0.0
                };
                
                let last_quantity = if data.len() >= 12 {
                    self.buf_to_i32(&data[8..12])? as u64
                } else {
                    0
                };
                
                let average_price = if data.len() >= 16 {
                    self.buf_to_i32(&data[12..16])? as f64 / divisor
                } else {
                    0.0
                };
                
                let volume = if data.len() >= 20 {
                    self.buf_to_i32(&data[16..20])? as u64
                } else {
                    0
                };
                
                let buy_quantity = if data.len() >= 24 {
                    self.buf_to_i32(&data[20..24])? as u64
                } else {
                    0
                };
                
                let sell_quantity = if data.len() >= 28 {
                    self.buf_to_i32(&data[24..28])? as u64
                } else {
                    0
                };
                
                let open = if data.len() >= 32 {
                    self.buf_to_i32(&data[28..32])? as f64 / divisor
                } else {
                    0.0
                };
                
                let high = if data.len() >= 36 {
                    self.buf_to_i32(&data[32..36])? as f64 / divisor
                } else {
                    0.0
                };
                
                let low = if data.len() >= 40 {
                    self.buf_to_i32(&data[36..40])? as f64 / divisor
                } else {
                    0.0
                };
                
                let close = if data.len() >= 44 {
                    self.buf_to_i32(&data[40..44])? as f64 / divisor
                } else {
                    0.0
                };
                
                let last_trade_time = if data.len() >= 48 {
                    Some(self.buf_to_i32(&data[44..48])? as u64)
                } else {
                    None
                };
                
                let oi = if data.len() >= 52 {
                    Some(self.buf_to_i32(&data[48..52])? as u64)
                } else {
                    None
                };
                
                let oi_day_high = if data.len() >= 56 {
                    Some(self.buf_to_i32(&data[52..56])? as u64)
                } else {
                    None
                };
                
                let oi_day_low = if data.len() >= 60 {
                    Some(self.buf_to_i32(&data[56..60])? as u64)
                } else {
                    None
                };
                
                let timestamp = if data.len() >= 64 {
                    Some(self.buf_to_i32(&data[60..64])? as u64)
                } else {
                    None
                };
                
                let last_price_day_high = if data.len() >= 68 {
                    Some(self.buf_to_i32(&data[64..68])? as f64 / divisor)
                } else {
                    None
                };
                
                let last_price_day_low = if data.len() >= 72 {
                    Some(self.buf_to_i32(&data[68..72])? as f64 / divisor)
                } else {
                    None
                };
                
                let net_change = if data.len() >= 76 {
                    Some(self.buf_to_i32(&data[72..76])? as f64 / divisor)
                } else {
                    None
                };

                let symbol_name = match instrument_token {
                    256265 => "NIFTY 50",
                    260105 => "BANK NIFTY",
                    _ => "Token",
                };

                info!("📊 {} (FULL-184): LTP={:.2}, Vol={}, OHLC=({:.2},{:.2},{:.2},{:.2})", 
                      symbol_name, last_price, volume, open, high, low, close);

                Ok(Quote {
                    instrument_token: instrument_token.into(),
                    last_price,
                    last_quantity: Some(last_quantity),
                    average_price: Some(average_price),
                    quantity: Some(volume),
                    buy_quantity: Some(buy_quantity),
                    sell_quantity: Some(sell_quantity),
                    ohlc: Some(OHLC {
                        open,
                        high,
                        low,
                        close,
                    }),
                    change: Some(net_change.unwrap_or(0.0)),
                    last_trade_time: last_trade_time.map(|t| chrono::DateTime::from_timestamp(t as i64, 0).unwrap_or_default()),
                    oi: oi.map(|v| v as f64),
                    oi_day_high: oi_day_high.map(|v| v as f64),
                    oi_day_low: oi_day_low.map(|v| v as f64),
                    timestamp: timestamp.map(|t| chrono::DateTime::from_timestamp(t as i64, 0).unwrap_or_default()),
                    last_price_day_high,
                    last_price_day_low,
                    net_change,
                    depth: None, // Market depth would be in the remaining bytes
                })
            }
            8 => {
                // LTP mode - only price (8 bytes total)
                let last_price = self.buf_to_i32(&data[4..8])? as f64 / divisor;
                
                info!("📊 LTP: Token={}, Price={:.2}", instrument_token, last_price);
                
                Ok(Quote {
                    instrument_token: instrument_token.into(),
                    last_price,
                    last_quantity: Some(0),
                    average_price: Some(0.0),
                    quantity: Some(0),
                    buy_quantity: Some(0),
                    sell_quantity: Some(0),
                      ohlc: Some(OHLC {
                        open: 0.0,
                        high: 0.0,
                        low: 0.0,
                        close: 0.0,
                    }),
                    change: Some(0.0),
                    last_trade_time: None,
                    oi: None,
                    oi_day_high: None,
                    oi_day_low: None,
                    timestamp: None,
                    last_price_day_high: Some(0.0),
                    last_price_day_low: Some(0.0),
                    net_change: Some(0.0),
                    depth: None,
                })
            }
            28 => {
                // Index packet structure (28 bytes total)
                // Bytes 0-4: Token, 4-8: LTP, 8-12: High, 12-16: Low, 16-20: Open, 20-24: Close, 24-28: Change
                let last_price = self.buf_to_i32(&data[4..8])? as f64 / divisor;
                let high = self.buf_to_i32(&data[8..12])? as f64 / divisor;
                let low = self.buf_to_i32(&data[12..16])? as f64 / divisor;
                let open = self.buf_to_i32(&data[16..20])? as f64 / divisor;
                let close = self.buf_to_i32(&data[20..24])? as f64 / divisor;
                let change = self.buf_to_i32(&data[24..28])? as f64 / divisor;

                let index_name = match instrument_token {
                    256265 => "NIFTY 50",
                    260105 => "BANK NIFTY",
                    _ => "Index",
                };

                info!("📈 {}: LTP={:.2}, OHLC=({:.2},{:.2},{:.2},{:.2}), Change={:.2}", 
                      index_name, last_price, open, high, low, close, change);

                Ok(Quote {
                    instrument_token: instrument_token.into(),
                    last_price,
                    last_quantity: Some(0),
                    average_price: Some(0.0),
                    quantity: Some(0),
                    buy_quantity: Some(0),
                    sell_quantity: Some(0),
                      ohlc: Some(OHLC {
                        open,
                        high,
                        low,
                        close,
                    }),
                    change: Some(change),
                    last_trade_time: None,
                    oi: None,
                    oi_day_high: None,
                    oi_day_low: None,
                    timestamp: None,
                    last_price_day_high: Some(high),
                    last_price_day_low: Some(low),
                    net_change: Some(change),
                    depth: None,
                })
            }
            32 => {
                // LTP mode for instruments (32 bytes total)
                // Structure: Token(4) + LTP(4) + LQ(4) + ATP(4) + Vol(4) + BuyQ(4) + SellQ(4) + Open(4) + High(4) + Low(4) + Close(4) + LastTradeTime(4)
                // But actual data is only 32 bytes, so we need to handle the correct structure
                let last_price = if data.len() >= 8 {
                    self.buf_to_i32(&data[4..8])? as f64 / divisor
                } else {
                    0.0
                };
                
                let last_quantity = if data.len() >= 12 {
                    self.buf_to_i32(&data[8..12])? as u64
                } else {
                    0
                };
                
                let average_price = if data.len() >= 16 {
                    self.buf_to_i32(&data[12..16])? as f64 / divisor
                } else {
                    0.0
                };
                
                let volume = if data.len() >= 20 {
                    self.buf_to_i32(&data[16..20])? as u64
                } else {
                    0
                };
                
                let buy_quantity = if data.len() >= 24 {
                    self.buf_to_i32(&data[20..24])? as u64
                } else {
                    0
                };
                
                let sell_quantity = if data.len() >= 28 {
                    self.buf_to_i32(&data[24..28])? as u64
                } else {
                    0
                };
                
                let open = if data.len() >= 32 {
                    self.buf_to_i32(&data[28..32])? as f64 / divisor
                } else {
                    0.0
                };

                // For 32-byte packets, we only have basic data, not full OHLC
                let high = 0.0;
                let low = 0.0;
                let close = 0.0;

                let symbol_name = match instrument_token {
                    256265 => "NIFTY 50",
                    260105 => "BANK NIFTY",
                    _ => "Token",
                };

                info!("📊 {} (LTP-32): LTP={:.2}, Vol={}, Open={:.2}", 
                      symbol_name, last_price, volume, open);

                Ok(Quote {
                    instrument_token: instrument_token.into(),
                    last_price,
                    last_quantity: Some(last_quantity),
                    average_price: Some(average_price),
                    quantity: Some(volume),
                    buy_quantity: Some(buy_quantity),
                    sell_quantity: Some(sell_quantity),
                    ohlc: Some(OHLC {
                        open,
                        high,
                        low,
                        close,
                    }),
                    change: Some(0.0),
                    last_trade_time: None,
                    oi: None,
                    oi_day_high: None,
                    oi_day_low: None,
                    timestamp: None,
                    last_price_day_high: Some(high),
                    last_price_day_low: Some(low),
                    net_change: Some(0.0),
                    depth: None,
                })
            }
            44 => {
                // Quote mode for instruments (44 bytes total)
                // According to Zerodha docs: Token(4) + LTP(4) + LQ(4) + ATP(4) + Vol(4) + BuyQ(4) + SellQ(4) + Open(4) + High(4) + Low(4) + Close(4)
                let last_price = self.buf_to_i32(&data[4..8])? as f64 / divisor;
                let last_quantity = self.buf_to_i32(&data[8..12])? as u64;
                let average_price = self.buf_to_i32(&data[12..16])? as f64 / divisor;
                let volume = self.buf_to_i32(&data[16..20])? as u64;
                let buy_quantity = self.buf_to_i32(&data[20..24])? as u64;
                let sell_quantity = self.buf_to_i32(&data[24..28])? as u64;
                let open = self.buf_to_i32(&data[28..32])? as f64 / divisor;
                let high = self.buf_to_i32(&data[32..36])? as f64 / divisor;
                let low = self.buf_to_i32(&data[36..40])? as f64 / divisor;
                let close = self.buf_to_i32(&data[40..44])? as f64 / divisor;

                // Calculate percentage change
                let change_percent = if close != 0.0 {
                    (last_price - close) * 100.0 / close
                } else {
                    0.0
                };

                info!("📊 Instrument {}: LTP={:.2}, Vol={}, OHLC=({:.2},{:.2},{:.2},{:.2}), Change={:.2}%", 
                      instrument_token, last_price, volume, open, high, low, close, change_percent);

                Ok(Quote {
                    instrument_token: instrument_token.into(),
                    last_price,
                    last_quantity: Some(last_quantity),
                    average_price: Some(average_price),
                    quantity: Some(volume),
                    buy_quantity: Some(buy_quantity),
                    sell_quantity: Some(sell_quantity),
                      ohlc: Some(OHLC {
                        open,
                        high,
                        low,
                        close,
                    }),
                    change: Some(change_percent),
                    last_trade_time: None,
                    oi: None,
                    oi_day_high: None,
                    oi_day_low: None,
                    timestamp: None,
                    last_price_day_high: Some(high),
                    last_price_day_low: Some(low),
                    net_change: Some(change_percent),
                    depth: None,
                })
            }
            _ => {
                info!("⚠️ Unknown packet length: {} bytes for token {}", data.len(), instrument_token);
                Err(TradingError::General {
                message: format!("Unknown packet length: {}", data.len()),
                context: ErrorContext::new("process_binary_message", "websocket"),
            })
            }
        }
    }

    fn is_currency_token(&self, token: u32) -> bool {
        // Check if token is a currency pair (segment 3 or 6)
        let segment = token & 0xff;
        segment == 3 || segment == 6
    }

    fn buf_to_u16(&self, buf: &[u8]) -> TradingResult<u16> {
        if buf.len() < 2 {
            return Err(TradingError::General {
            message: "Buffer too short for u16".to_string(),
            context: ErrorContext::new("buf_to_u16", "websocket"),
        });
        }
        Ok(u16::from_be_bytes([buf[0], buf[1]]))
    }

    fn buf_to_u32(&self, buf: &[u8]) -> TradingResult<u32> {
        if buf.len() < 4 {
            return Err(TradingError::General {
            message: "Buffer too short for u32".to_string(),
            context: ErrorContext::new("buf_to_u32", "websocket"),
        });
        }
        Ok(u32::from_be_bytes([buf[0], buf[1], buf[2], buf[3]]))
    }

    fn buf_to_i32(&self, buf: &[u8]) -> TradingResult<i32> {
        if buf.len() < 4 {
            return Err(TradingError::General {
            message: "Buffer too short for i32".to_string(),
            context: ErrorContext::new("buf_to_i32", "websocket"),
        });
        }
        Ok(i32::from_be_bytes([buf[0], buf[1], buf[2], buf[3]]))
    }

    pub async fn start_reconnection_loop(&mut self) {
        loop {
            match self.connect().await {
                Ok(_) => {
                    info!("WebSocket connected successfully");
                    self.event_bus.publish_market_event(MarketEvent::ConnectionRestored);
                }
                Err(e) => {
                    error!("WebSocket connection failed: {}", e);
                    self.event_bus.publish_market_event(MarketEvent::ConnectionLost);
                    sleep(Duration::from_secs(5)).await;
                }
            }
        }
    }
}


