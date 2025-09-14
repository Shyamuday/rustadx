use std::fs;
use std::path::Path;
use std::collections::HashMap;
use serde_json;
use chrono::Utc;
use crate::logger::LogCategory;

/// Minimal candle data structure
#[derive(Debug, Clone)]
pub struct MinimalCandleData {
    pub timestamp: String,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: u64,
}

/// Minimal ADX strategy
pub struct MinimalADX {
    period: usize,
    candles: Vec<MinimalCandleData>,
}

impl MinimalADX {
    pub fn new() -> Self {
        Self {
            period: 14,
            candles: Vec::new(),
        }
    }
    
    pub fn add_candle(&mut self, candle: MinimalCandleData) {
        self.candles.push(candle);
        // Keep only last 200 candles for memory efficiency
        if self.candles.len() > 200 {
            self.candles.remove(0);
        }
    }
    
    pub fn should_buy(&self) -> bool {
        if self.candles.len() < self.period + 1 {
            return false;
        }
        
        // Simple strategy: Buy if current close > previous close and volume > average
        let current = &self.candles[self.candles.len() - 1];
        let previous = &self.candles[self.candles.len() - 2];
        
        let avg_volume: u64 = self.candles.iter()
            .skip(self.candles.len().saturating_sub(10))
            .map(|c| c.volume)
            .sum::<u64>() / 10;
        
        current.close > previous.close && current.volume > avg_volume
    }
    
    pub fn should_sell(&self, entry_price: f64) -> bool {
        if self.candles.len() < 2 {
            return false;
        }
        
        let current = &self.candles[self.candles.len() - 1];
        
        // Simple stop loss: Sell if price drops 2% from entry
        let stop_loss = entry_price * 0.98;
        current.close < stop_loss
    }
}

/// Minimal backtest engine
pub struct MinimalBacktest {
    strategy: MinimalADX,
    capital: f64,
    position: Option<f64>, // Entry price if holding position
    trades: Vec<(String, f64, f64, f64)>, // (action, price, quantity, pnl)
}

impl MinimalBacktest {
    pub fn new(initial_capital: f64) -> Self {
        Self {
            strategy: MinimalADX::new(),
            capital: initial_capital,
            position: None,
            trades: Vec::new(),
        }
    }
    
    pub fn process_candle(&mut self, candle: MinimalCandleData) {
        self.strategy.add_candle(candle.clone());
        
        match self.position {
            None => {
                // No position, check for buy signal
                if self.strategy.should_buy() {
                    let quantity = (self.capital * 0.1) / candle.close; // Use 10% of capital
                    let cost = quantity * candle.close;
                    
                    if cost <= self.capital {
                        self.capital -= cost;
                        self.position = Some(candle.close);
                        self.trades.push(("BUY".to_string(), candle.close, quantity, 0.0));
                        
                        crate::trading_info!(LogCategory::Backtest, "🟢 BUY {} @ {:.2} (Qty: {:.2})", 
                            candle.timestamp, candle.close, quantity);
                    }
                }
            }
            Some(entry_price) => {
                // Have position, check for sell signal
                if self.strategy.should_sell(entry_price) {
                    let quantity = self.trades.last().unwrap().2;
                    let proceeds = quantity * candle.close;
                    let pnl = proceeds - (quantity * entry_price);
                    
                    self.capital += proceeds;
                    self.position = None;
                    self.trades.push(("SELL".to_string(), candle.close, quantity, pnl));
                    
                    crate::trading_info!(LogCategory::Backtest, "🔴 SELL {} @ {:.2} (PnL: {:.2})", 
                        candle.timestamp, candle.close, pnl);
                }
            }
        }
    }
    
    pub fn print_results(&self) {
        crate::trading_info!(LogCategory::Backtest, "📊 BACKTEST RESULTS");
        crate::trading_info!(LogCategory::Backtest, "==================");
        crate::trading_info!(LogCategory::Backtest, "💰 Final Capital: {:.2}", self.capital);
        crate::trading_info!(LogCategory::Backtest, "📈 Total Trades: {}", self.trades.len() / 2);
        
        let total_pnl: f64 = self.trades.iter()
            .filter(|t| t.0 == "SELL")
            .map(|t| t.3)
            .sum();
        
        crate::trading_info!(LogCategory::Backtest, "💵 Total PnL: {:.2}", total_pnl);
        
        let winning_trades = self.trades.iter()
            .filter(|t| t.0 == "SELL" && t.3 > 0.0)
            .count();
        
        let total_sell_trades = self.trades.iter()
            .filter(|t| t.0 == "SELL")
            .count();
        
        if total_sell_trades > 0 {
            let win_rate = (winning_trades as f64 / total_sell_trades as f64) * 100.0;
            crate::trading_info!(LogCategory::Backtest, "🎯 Win Rate: {:.1}%", win_rate);
        }
    }
    
    pub fn save_results_to_file(&self, symbol: &str) -> anyhow::Result<()> {
        let total_pnl: f64 = self.trades.iter()
            .filter(|t| t.0 == "SELL")
            .map(|t| t.3)
            .sum();
        
        let winning_trades = self.trades.iter()
            .filter(|t| t.0 == "SELL" && t.3 > 0.0)
            .count();
        
        let total_sell_trades = self.trades.iter()
            .filter(|t| t.0 == "SELL")
            .count();
        
        let win_rate = if total_sell_trades > 0 {
            (winning_trades as f64 / total_sell_trades as f64) * 100.0
        } else {
            0.0
        };
        
        let results = serde_json::json!({
            "symbol": symbol,
            "timestamp": Utc::now().to_rfc3339(),
            "initial_capital": 100000.0,
            "final_capital": self.capital,
            "total_pnl": total_pnl,
            "total_trades": self.trades.len() / 2,
            "winning_trades": winning_trades,
            "win_rate_percent": win_rate,
            "trades": self.trades.iter().map(|(action, price, quantity, pnl)| {
                serde_json::json!({
                    "action": action,
                    "price": price,
                    "quantity": quantity,
                    "pnl": pnl
                })
            }).collect::<Vec<_>>()
        });
        
        let filename = format!("backtest_results_minimal_{}_{}.json", 
            symbol, 
            Utc::now().format("%Y%m%d_%H%M%S"));
        
        fs::write(&filename, serde_json::to_string_pretty(&results)?)?;
        crate::trading_info!(LogCategory::Backtest, "💾 Results saved to: {}", filename);
        
        Ok(())
    }
}

/// Load 1H candles from JSON file
pub fn load_candles_from_file(file_path: &str) -> anyhow::Result<Vec<MinimalCandleData>> {
    let content = fs::read_to_string(file_path)?;
    let json_data: Vec<serde_json::Value> = serde_json::from_str(&content)?;
    
    let mut candles = Vec::new();
    
    for item in json_data {
        let candle = MinimalCandleData {
            timestamp: item["timestamp"].as_str().unwrap_or("").to_string(),
            open: item["open"].as_f64().unwrap_or(0.0),
            high: item["high"].as_f64().unwrap_or(0.0),
            low: item["low"].as_f64().unwrap_or(0.0),
            close: item["close"].as_f64().unwrap_or(0.0),
            volume: item["volume"].as_u64().unwrap_or(0),
        };
        
        if candle.open > 0.0 && candle.close > 0.0 {
            candles.push(candle);
        }
    }
    
    Ok(candles)
}

/// Find available symbols with 1H data
pub fn find_symbols_with_1h_data(data_dir: &str) -> Vec<String> {
    let mut symbols = Vec::new();
    
    if let Ok(entries) = fs::read_dir(data_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                if let Some(filename) = path.file_name().and_then(|n| n.to_str()) {
                    if filename.ends_with("_metadata.json") {
                        let symbol = filename.strip_suffix("_metadata.json").unwrap_or("");
                        
                        // Check for 1H data files
                        let possible_files = vec![
                            format!("{}/historical/{}_1h_candles.json", data_dir, symbol),
                            format!("{}/{}_1h_candles.json", data_dir, symbol),
                        ];
                        
                        for file_path in possible_files {
                            if Path::new(&file_path).exists() {
                                symbols.push(symbol.to_string());
                                break;
                            }
                        }
                    }
                }
            }
        }
    }
    
    symbols
}

/// Run minimal backtest
pub async fn run_minimal_backtest() -> anyhow::Result<()> {
    crate::trading_info!(LogCategory::Backtest, "🚀 Minimal Backtest System");
    crate::trading_info!(LogCategory::Backtest, "==========================");
    
    // Configuration
    let data_dir = "data";
    let initial_capital = 100000.0; // 1 lakh
    
    // Find symbols with 1H data
    let symbols = find_symbols_with_1h_data(data_dir);
    crate::trading_info!(LogCategory::Backtest, "📊 Found {} symbols with 1H data", symbols.len());
    
    if symbols.is_empty() {
        crate::trading_info!(LogCategory::Backtest, "❌ No symbols found with 1H data");
        return Ok(());
    }
    
    // Run backtest on first few symbols
    let test_symbols = symbols.iter().take(3).collect::<Vec<_>>();
    
    for symbol in test_symbols {
        crate::trading_info!(LogCategory::Backtest, "🔍 Backtesting: {}", symbol);
        
        // Find 1H data file
        let possible_files = vec![
            format!("{}/historical/{}_1h_candles.json", data_dir, symbol),
            format!("{}/{}_1h_candles.json", data_dir, symbol),
        ];
        
        let mut data_file = None;
        for file_path in possible_files {
            if Path::new(&file_path).exists() {
                data_file = Some(file_path);
                break;
            }
        }
        
        if let Some(file_path) = data_file {
            crate::trading_info!(LogCategory::Backtest, "📁 Loading data from: {}", file_path);
            
            let candles = load_candles_from_file(&file_path)?;
            crate::trading_info!(LogCategory::Backtest, "📊 Loaded {} candles", candles.len());
            
            if candles.len() < 50 {
                crate::trading_info!(LogCategory::Backtest, "⚠️ Not enough data (need at least 50 candles)");
                continue;
            }
            
            // Run backtest
            let mut backtest = MinimalBacktest::new(initial_capital);
            
            for candle in candles {
                backtest.process_candle(candle);
            }
            
            // Close any open position
            if let Some(entry_price) = backtest.position {
                if let Some(last_trade) = backtest.trades.last() {
                    let quantity = last_trade.2;
                    let exit_price = backtest.strategy.candles.last().unwrap().close;
                    let proceeds = quantity * exit_price;
                    let pnl = proceeds - (quantity * entry_price);
                    
                    backtest.capital += proceeds;
                    backtest.trades.push(("SELL".to_string(), exit_price, quantity, pnl));
                    
                    crate::trading_info!(LogCategory::Backtest, "🔴 FINAL SELL @ {:.2} (PnL: {:.2})", exit_price, pnl);
                }
            }
            
            backtest.print_results();
            if let Err(e) = backtest.save_results_to_file(symbol) {
                crate::trading_warn!(LogCategory::Backtest, "⚠️ Failed to save results for {}: {}", symbol, e);
            }
        } else {
            crate::trading_info!(LogCategory::Backtest, "❌ No 1H data file found for {}", symbol);
        }
    }
    
    crate::trading_info!(LogCategory::Backtest, "✅ Backtest completed!");
    
    Ok(())
}
