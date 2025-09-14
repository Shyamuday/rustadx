use serde::{Deserialize, Serialize};
use std::fs::File;
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct TradableToken {
    symbol: String,
    token: u32,
    price: f64,
    name: String,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🔍 Testing token loading from tradable_tokens.json...");
    
    // Load tokens
    let file = File::open("tradable_tokens.json")?;
    let tokens: Vec<TradableToken> = serde_json::from_reader(file)?;
    
    println!("✅ Successfully loaded {} tokens", tokens.len());
    
    // Check price range
    let min_price = tokens.iter().map(|t| t.price).fold(f64::INFINITY, f64::min);
    let max_price = tokens.iter().map(|t| t.price).fold(0.0, f64::max);
    println!("📊 Price range: ₹{:.2} - ₹{:.2}", min_price, max_price);
    
    // Check Nifty 50 stocks
    let nifty50_stocks = ["RELIANCE", "TCS", "HDFCBANK", "MARUTI", "TITAN", "EICHERMOT", "BAJAJ-AUTO", "LT", "INFY", "ITC"];
    let mut found_count = 0;
    
    for token in &tokens {
        let symbol = token.symbol.replace("NSE:", "");
        if nifty50_stocks.contains(&symbol.as_str()) {
            println!("  ✅ {}: ₹{:.2}", symbol, token.price);
            found_count += 1;
        }
    }
    
    println!("🔍 Nifty 50 stocks found: {}/10", found_count);
    
    Ok(())
}


