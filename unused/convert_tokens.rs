use std::fs;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
struct NewTokenFormat {
    symbol: String,
    instrumentToken: u64,
    exchange: String,
    tradingsymbol: String,
    name: String,
    lotSize: u32,
    tickSize: f64,
    instrumentType: String,
}

#[derive(Debug, Serialize)]
struct OldTokenFormat {
    symbol: String,
    token: u32,
    price: f64,
    name: String,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🔄 Converting token format from new to old...");
    
    // Read the new format JSON
    let content = fs::read_to_string("all_nse_equity_tokens.json")?;
    let new_tokens: Vec<NewTokenFormat> = serde_json::from_str(&content)?;
    
    println!("📊 Found {} tokens in new format", new_tokens.len());
    
    // Convert to old format
    let mut old_tokens = Vec::new();
    
    for new_token in new_tokens {
        // Convert u64 to u32 (this might truncate, but should be fine for token IDs)
        let token_id = new_token.instrumentToken as u32;
        
        // Use a default price of 100.0 (you can modify this logic)
        let price = 100.0;
        
        let old_token = OldTokenFormat {
            symbol: new_token.symbol,
            token: token_id,
            price,
            name: new_token.name,
        };
        
        old_tokens.push(old_token);
    }
    
    // Write to tradable_tokens.json
    let json_content = serde_json::to_string_pretty(&old_tokens)?;
    fs::write("tradable_tokens.json", json_content)?;
    
    println!("✅ Converted {} tokens to old format", old_tokens.len());
    println!("📁 Saved to: tradable_tokens.json");
    
    // Show first few tokens as preview
    println!("\n📋 Preview (first 5 tokens):");
    for (i, token) in old_tokens.iter().take(5).enumerate() {
        println!("  {}. {} ({}) - {} - ₹{}", 
                i + 1, 
                token.symbol, 
                token.token, 
                token.name,
                token.price);
    }
    
    Ok(())
}

