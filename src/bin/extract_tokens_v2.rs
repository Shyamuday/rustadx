use std::fs;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct TokenData {
    symbol: String,
    instrumentToken: u64,
    exchange: String,
    tradingsymbol: String,
    name: String,
    lotSize: u32,
    tickSize: f64,
    instrumentType: String,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🚀 Extracting NSE Equity Tokens from TypeScript file...");
    
    // Read the TypeScript file
    let content = fs::read_to_string("/Users/shyam/Desktop/pro/src/config/all_equity_tokens.ts")?;
    
    let mut nse_equity_tokens = Vec::new();
    
    // Split content into lines for easier processing
    let lines: Vec<&str> = content.lines().collect();
    
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i].trim();
        
        // Look for token definitions (lines starting with quote)
        if line.starts_with('"') && line.contains(": {") {
            // Extract symbol name
            let symbol = if let Some(end) = line.find(": {") {
                &line[1..end-1]
            } else {
                i += 1;
                continue;
            };
            
            // Look for the token data in the next few lines
            let mut token_data = TokenData {
                symbol: symbol.to_string(),
                instrumentToken: 0,
                exchange: String::new(),
                tradingsymbol: symbol.to_string(),
                name: String::new(),
                lotSize: 1,
                tickSize: 0.01,
                instrumentType: String::new(),
            };
            
            let mut found_exchange = false;
            let mut found_instrument_type = false;
            
            // Parse the next 10 lines for this token
            for j in 1..=10 {
                if i + j >= lines.len() {
                    break;
                }
                
                let data_line = lines[i + j].trim();
                
                if data_line.contains("\"exchange\": \"NSE\"") {
                    found_exchange = true;
                }
                
                if data_line.contains("\"instrumentType\": \"EQ\"") {
                    found_instrument_type = true;
                }
                
                if data_line.contains("\"instrumentToken\":") {
                    if let Some(start) = data_line.find(": ") {
                        let value = &data_line[start + 2..].trim_end_matches(',');
                        if let Ok(token) = value.parse::<u64>() {
                            token_data.instrumentToken = token;
                        }
                    }
                }
                
                if data_line.contains("\"name\": \"") {
                    if let Some(start) = data_line.find("\"name\": \"") {
                        let name_start = start + 9;
                        if let Some(end) = data_line[name_start..].find('"') {
                            token_data.name = data_line[name_start..name_start + end].to_string();
                        }
                    }
                }
                
                if data_line.contains("\"lotSize\":") {
                    if let Some(start) = data_line.find(": ") {
                        let value = &data_line[start + 2..].trim_end_matches(',');
                        if let Ok(lot_size) = value.parse::<u32>() {
                            token_data.lotSize = lot_size;
                        }
                    }
                }
                
                if data_line.contains("\"tickSize\":") {
                    if let Some(start) = data_line.find(": ") {
                        let value = &data_line[start + 2..].trim_end_matches(',');
                        if let Ok(tick_size) = value.parse::<f64>() {
                            token_data.tickSize = tick_size;
                        }
                    }
                }
                
                // Check if we've reached the end of this token
                if data_line == "}" || data_line == "}," {
                    break;
                }
            }
            
            // Only add if it's NSE and EQ
            if found_exchange && found_instrument_type {
                token_data.exchange = "NSE".to_string();
                token_data.instrumentType = "EQ".to_string();
                nse_equity_tokens.push(token_data);
            }
        }
        
        i += 1;
    }
    
    // Sort by symbol
    nse_equity_tokens.sort_by(|a, b| a.symbol.cmp(&b.symbol));
    
    // Write to JSON file
    let json_content = serde_json::to_string_pretty(&nse_equity_tokens)?;
    fs::write("all_nse_equity_tokens.json", json_content)?;
    
    println!("✅ Extracted {} NSE equity tokens", nse_equity_tokens.len());
    println!("📁 Saved to: all_nse_equity_tokens.json");
    
    // Show first few tokens as preview
    println!("\n📋 Preview (first 10 tokens):");
    for (i, token) in nse_equity_tokens.iter().take(10).enumerate() {
        println!("  {}. {} ({}) - {}", 
                i + 1, 
                token.symbol, 
                token.instrumentToken, 
                token.name);
    }
    
    Ok(())
}

