use crate::models::{Quote, OHLC};
use crate::enhanced_error::{TradingError, ErrorContext, TradingResult};

/// Binary data parsing utilities for WebSocket data
pub struct BinaryParser;

impl BinaryParser {
    /// Parse binary data from WebSocket into Quote objects
    pub fn parse_binary_data(data: &[u8]) -> TradingResult<Vec<Quote>> {
        let packets = Self::split_packets(data)?;
        let mut ticks = Vec::new();

        for packet in packets {
            if let Ok(tick) = Self::parse_tick_packet(&packet) {
                ticks.push(tick);
            }
        }

        Ok(ticks)
    }

    /// Split binary data into individual packets
    fn split_packets(data: &[u8]) -> TradingResult<Vec<&[u8]>> {
        if data.is_empty() {
            return Ok(vec![]);
        }

        // Check if it's a heartbeat (1 byte)
        if data.len() == 1 {
            return Ok(vec![]);
        }

        // For Zerodha WebSocket, the binary data structure is:
        // First 2 bytes: number of packets (SHORT, Big Endian)
        // Then for each packet: 2 bytes length + packet data
        if data.len() < 2 {
            return Ok(vec![]);
        }

        let num_packets = Self::buf_to_u16(&data[0..2])?;
        let mut packets = Vec::new();
        let mut offset = 2;

        for _i in 0..num_packets {
            if offset + 2 > data.len() {
                break;
            }

            // Next 2 bytes: packet length (SHORT, Big Endian)
            let packet_length = Self::buf_to_u16(&data[offset..offset + 2])? as usize;
            offset += 2;

            if offset + packet_length > data.len() {
                break;
            }

            // Extract packet data
            let packet = &data[offset..offset + packet_length];
            packets.push(packet);
            offset += packet_length;
        }

        Ok(packets)
    }

    /// Parse a single tick packet into a Quote object
    fn parse_tick_packet(data: &[u8]) -> TradingResult<Quote> {
        if data.len() < 8 {
            return Err(TradingError::General {
            message: "Packet too short".to_string(),
            context: ErrorContext::new("parse_binary_data", "binary_parser"),
        });
        }

        // Parse instrument token (first 4 bytes) - Big Endian
        let instrument_token = Self::buf_to_u32(&data[0..4])?;
        
        // Determine price divisor based on instrument type
        let divisor = if Self::is_currency_token(instrument_token) {
            10000000.0
        } else {
            100.0
        };

        // Parse based on packet length (mode) according to Zerodha docs
        match data.len() {
            184 => {
                // Full mode for instruments (184 bytes total)
                let last_price = if data.len() >= 8 {
                    Self::buf_to_i32(&data[4..8])? as f64 / divisor
                } else {
                    0.0
                };
                
                let last_quantity = if data.len() >= 12 {
                    Self::buf_to_i32(&data[8..12])? as u64
                } else {
                    0
                };
                
                let average_price = if data.len() >= 16 {
                    Self::buf_to_i32(&data[12..16])? as f64 / divisor
                } else {
                    0.0
                };
                
                let volume = if data.len() >= 20 {
                    Self::buf_to_i32(&data[16..20])? as u64
                } else {
                    0
                };
                
                let buy_quantity = if data.len() >= 24 {
                    Self::buf_to_i32(&data[20..24])? as u64
                } else {
                    0
                };
                
                let sell_quantity = if data.len() >= 28 {
                    Self::buf_to_i32(&data[24..28])? as u64
                } else {
                    0
                };
                
                let open = if data.len() >= 32 {
                    Self::buf_to_i32(&data[28..32])? as f64 / divisor
                } else {
                    0.0
                };
                
                let high = if data.len() >= 36 {
                    Self::buf_to_i32(&data[32..36])? as f64 / divisor
                } else {
                    0.0
                };
                
                let low = if data.len() >= 40 {
                    Self::buf_to_i32(&data[36..40])? as f64 / divisor
                } else {
                    0.0
                };
                
                let close = if data.len() >= 44 {
                    Self::buf_to_i32(&data[40..44])? as f64 / divisor
                } else {
                    0.0
                };
                
                let last_trade_time = if data.len() >= 48 {
                    Some(Self::buf_to_i32(&data[44..48])? as u64)
                } else {
                    None
                };
                
                let oi = if data.len() >= 52 {
                    Some(Self::buf_to_i32(&data[48..52])? as u64)
                } else {
                    None
                };
                
                let oi_day_high = if data.len() >= 56 {
                    Some(Self::buf_to_i32(&data[52..56])? as u64)
                } else {
                    None
                };
                
                let oi_day_low = if data.len() >= 60 {
                    Some(Self::buf_to_i32(&data[56..60])? as u64)
                } else {
                    None
                };
                
                let timestamp = if data.len() >= 64 {
                    Some(Self::buf_to_i32(&data[60..64])? as u64)
                } else {
                    None
                };
                
                let last_price_day_high = if data.len() >= 68 {
                    Some(Self::buf_to_i32(&data[64..68])? as f64 / divisor)
                } else {
                    None
                };
                
                let last_price_day_low = if data.len() >= 72 {
                    Some(Self::buf_to_i32(&data[68..72])? as f64 / divisor)
                } else {
                    None
                };
                
                let net_change = if data.len() >= 76 {
                    Some(Self::buf_to_i32(&data[72..76])? as f64 / divisor)
                } else {
                    None
                };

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
                    depth: None,
                })
            }
            _ => {
                Err(TradingError::General {
                message: format!("Unknown packet length: {}", data.len()),
                context: ErrorContext::new("parse_binary_data", "binary_parser"),
            })
            }
        }
    }

    /// Check if token is a currency pair
    fn is_currency_token(token: u32) -> bool {
        // Check if token is a currency pair (segment 3 or 6)
        let segment = token & 0xff;
        segment == 3 || segment == 6
    }

    /// Convert buffer to u16 (Big Endian)
    fn buf_to_u16(buf: &[u8]) -> TradingResult<u16> {
        if buf.len() < 2 {
            return Err(TradingError::General {
            message: "Buffer too short for u16".to_string(),
            context: ErrorContext::new("buf_to_u16", "binary_parser"),
        });
        }
        Ok(u16::from_be_bytes([buf[0], buf[1]]))
    }

    /// Convert buffer to u32 (Big Endian)
    fn buf_to_u32(buf: &[u8]) -> TradingResult<u32> {
        if buf.len() < 4 {
            return Err(TradingError::General {
            message: "Buffer too short for u32".to_string(),
            context: ErrorContext::new("buf_to_u32", "binary_parser"),
        });
        }
        Ok(u32::from_be_bytes([buf[0], buf[1], buf[2], buf[3]]))
    }

    /// Convert buffer to i32 (Big Endian)
    fn buf_to_i32(buf: &[u8]) -> TradingResult<i32> {
        if buf.len() < 4 {
            return Err(TradingError::General {
            message: "Buffer too short for i32".to_string(),
            context: ErrorContext::new("buf_to_i32", "binary_parser"),
        });
        }
        Ok(i32::from_be_bytes([buf[0], buf[1], buf[2], buf[3]]))
    }
}
