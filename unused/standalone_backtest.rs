use std::fs;
use std::path::Path;
use serde_json;
use chrono::Utc;

/// Minimal candle data structure
#[derive(Debug, Clone)]
struct CandleData {
    timestamp: String,
    open: f64,
    high: f64,
    low: f64,
    close: f64,
    volume: u64,
}

/// Simple ADX strategy
struct SimpleADX {
    period: usize,
    candles: Vec<CandleData>,
}

impl SimpleADX {
    fn new() -> Self {
        Self {
            period: 14,
            candles: Vec::new(),
        }
    }
    
    fn add_candle(&mut self, candle: CandleData) {
        self.candles.push(candle);
        // Keep only last 200 candles for memory efficiency
        if self.candles.len() > 200 {
            self.candles.remove(0);
        }
    }
    
    fn should_buy(&self) -> bool {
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
    
    fn should_sell(&self, entry_price: f64) -> bool {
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
struct MinimalBacktest {
    strategy: SimpleADX,
    capital: f64,
    position: Option<f64>, // Entry price if holding position
    trades: Vec<(String, f64, f64, f64)>, // (action, price, quantity, pnl)
}

impl MinimalBacktest {
    fn new(initial_capital: f64) -> Self {
        Self {
            strategy: SimpleADX::new(),
            capital: initial_capital,
            position: None,
            trades: Vec::new(),
        }
    }
    
    fn process_candle(&mut self, candle: CandleData) {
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
                        
                        println!("🟢 BUY {} @ {:.2} (Qty: {:.2})", 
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
                    
                    println!("🔴 SELL {} @ {:.2} (PnL: {:.2})", 
                        candle.timestamp, candle.close, pnl);
                }
            }
        }
    }
    
    fn print_results(&self) {
        println!("\n📊 BACKTEST RESULTS");
        println!("==================");
        println!("💰 Final Capital: {:.2}", self.capital);
        println!("📈 Total Trades: {}", self.trades.len() / 2);
        
        let total_pnl: f64 = self.trades.iter()
            .filter(|t| t.0 == "SELL")
            .map(|t| t.3)
            .sum();
        
        println!("💵 Total PnL: {:.2}", total_pnl);
        
        let winning_trades = self.trades.iter()
            .filter(|t| t.0 == "SELL" && t.3 > 0.0)
            .count();
        
        let total_sell_trades = self.trades.iter()
            .filter(|t| t.0 == "SELL")
            .count();
        
        if total_sell_trades > 0 {
            let win_rate = (winning_trades as f64 / total_sell_trades as f64) * 100.0;
            println!("🎯 Win Rate: {:.1}%", win_rate);
        }
    }
    
    fn save_results_to_file(&self, symbol: &str) -> Result<(), Box<dyn std::error::Error>> {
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
        println!("💾 Results saved to: {}", filename);
        
        Ok(())
    }
}

/// Generate mock data for demonstration
fn generate_mock_data() -> Vec<CandleData> {
    let mut candles = Vec::new();
    let base_price = 2500.0;
    
    for i in 0..100 {
        let timestamp = format!("2025-01-12T{:02}:00:00Z", 9 + (i / 6));
        let variation = (i as f64 * 0.1).sin() * 50.0;
        let price = base_price + variation;
        
        candles.push(CandleData {
            timestamp,
            open: price,
            high: price + 10.0,
            low: price - 10.0,
            close: price + (i as f64 % 3.0 - 1.0) * 5.0,
            volume: 100000 + (i * 1000) as u64,
        });
    }
    
    candles
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🚀 Standalone Minimal Backtest System");
    println!("=====================================");
    
    // Configuration
    let initial_capital = 100000.0; // 1 lakh
    let symbol = "DEMO_STOCK";
    
    // Generate mock data
    let candles = generate_mock_data();
    println!("📊 Generated {} mock candles", candles.len());
    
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
            
            println!("🔴 FINAL SELL @ {:.2} (PnL: {:.2})", exit_price, pnl);
        }
    }
    
    // Print and save results
    backtest.print_results();
    backtest.save_results_to_file(symbol)?;
    
    println!("\n✅ Backtest completed!");
    println!("📁 Check the generated JSON file for detailed results");
    
    Ok(())
}
