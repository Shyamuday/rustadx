use std::fs;
use std::collections::HashMap;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct InstrumentToken {
    symbol: String,
    instrument_token: u64,
    exchange: String,
    tradingsymbol: String,
    name: String,
    lot_size: u32,
    tick_size: f64,
    instrument_type: String,
}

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
    
    // Find the start of the allEquityTokens object
    let start_pattern = "export const allEquityTokens: Record<string, InstrumentToken> = {";
    let start_pos = content.find(start_pattern)
        .ok_or("Could not find allEquityTokens object")? + start_pattern.len();
    
    // Find the end of the object by counting braces
    let mut brace_count = 0;
    let mut end_pos = start_pos;
    let mut in_string = false;
    let mut escape_next = false;
    
    for (i, ch) in content[start_pos..].char_indices() {
        if escape_next {
            escape_next = false;
            continue;
        }
        
        if ch == '\\' {
            escape_next = true;
            continue;
        }
        
        if ch == '"' && !escape_next {
            in_string = !in_string;
            continue;
        }
        
        if !in_string {
            if ch == '{' {
                brace_count += 1;
            } else if ch == '}' {
                brace_count -= 1;
                if brace_count == 0 {
                    end_pos = start_pos + i + 1;
                    break;
                }
            }
        }
    }
    
    // Extract the object content
    let object_content = &content[start_pos..end_pos];
    
    // Parse tokens using regex-like approach
    let mut nse_equity_tokens = Vec::new();
    
    // Split by token blocks (each token is a separate object)
    let token_blocks: Vec<&str> = object_content
        .split("},\n    \"")
        .collect();
    
    for (i, block) in token_blocks.iter().enumerate() {
        let mut clean_block = block.to_string();
        
        // Clean up the block
        if i == 0 {
            // First block might have extra content
            if let Some(start) = clean_block.find('{') {
                clean_block = clean_block[start..].to_string();
            }
        }
        
        if !clean_block.contains("\"exchange\": \"NSE\"") || 
           !clean_block.contains("\"instrumentType\": \"EQ\"") {
            continue;
        }
        
        // Extract fields using simple parsing
        if let Some(token) = parse_token_block(&clean_block) {
            nse_equity_tokens.push(token);
        }
    }
    
    // Sort by symbol
    nse_equity_tokens.sort_by(|a, b| a.symbol.cmp(&b.symbol));
    
    // Write to JSON file
    let json_content = serde_json::to_string_pretty(&nse_equity_tokens)?;
    fs::write("all_nse_equity_tokens.json", json_content)?;
    
    println!("✅ Extracted {} NSE equity tokens", nse_equity_tokens.len());
    println!("📁 Saved to: all_nse_equity_tokens.json");
    
    // Show first few tokens as preview
    println!("\n📋 Preview (first 5 tokens):");
    for (i, token) in nse_equity_tokens.iter().take(5).enumerate() {
        println!("  {}. {} ({}) - {}", 
                i + 1, 
                token.symbol, 
                token.instrumentToken, 
                token.name);
    }
    
    Ok(())
}

fn parse_token_block(block: &str) -> Option<TokenData> {
    // Extract symbol (first quoted string after opening brace)
    let symbol = extract_field(block, "\"symbol\": \"")?;
    
    // Extract instrumentToken
    let instrument_token_str = extract_field(block, "\"instrumentToken\": ")?;
    let instrument_token = instrument_token_str.parse().ok()?;
    
    // Extract name
    let name = extract_field(block, "\"name\": \"")?;
    
    // Extract lotSize
    let lot_size_str = extract_field(block, "\"lotSize\": ")?;
    let lot_size = lot_size_str.parse().unwrap_or(1);
    
    // Extract tickSize
    let tick_size_str = extract_field(block, "\"tickSize\": ")?;
    let tick_size = tick_size_str.parse().unwrap_or(0.01);
    
    Some(TokenData {
        symbol: symbol.clone(),
        instrumentToken: instrument_token,
        exchange: "NSE".to_string(),
        tradingsymbol: symbol,
        name,
        lotSize: lot_size,
        tickSize: tick_size,
        instrumentType: "EQ".to_string(),
    })
}

fn extract_field(block: &str, pattern: &str) -> Option<String> {
    if let Some(start) = block.find(pattern) {
        let start_pos = start + pattern.len();
        let remaining = &block[start_pos..];
        
        if pattern.ends_with("\"") {
            // String field - find closing quote
            if let Some(end) = remaining.find('"') {
                return Some(remaining[..end].to_string());
            }
        } else {
            // Numeric field - find comma or newline
            let end = remaining.find(|c: char| c == ',' || c == '\n' || c == '}')
                .unwrap_or(remaining.len());
            return Some(remaining[..end].trim().to_string());
        }
    }
    None
}

