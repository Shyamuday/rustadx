use anyhow::Result;
use log::info;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::Write;
use zerodha_kite_rust::core_utils::TradableToken; // Use centralized token structure

#[derive(Debug, Deserialize, Serialize)]
struct Instrument {
    instrument_token: String,
    exchange_token: String,
    tradingsymbol: String,
    name: String,
    last_price: String,
    expiry: String,
    strike: String,
    tick_size: String,
    lot_size: String,
    instrument_type: String,
    segment: String,
    exchange: String,
}

// TradableToken moved to core_utils.rs - use that instead

#[derive(Debug, Deserialize)]
struct PipelineCredentials {
    api_key: String,
    access_token: String,
}

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::init();
    
    info!("🚀 Starting Standalone NSE Token Pipeline...");
    
    // Load pipeline credentials
    let credentials = load_pipeline_credentials()?;
    info!("✅ Pipeline credentials loaded successfully");
    
    // Run the pipeline
    run_token_pipeline(&credentials.api_key, &credentials.access_token).await?;
    
    Ok(())
}

fn load_pipeline_credentials() -> Result<PipelineCredentials> {
    let file = File::open("pipeline_credentials.json")?;
    let credentials: PipelineCredentials = serde_json::from_reader(file)?;
    Ok(credentials)
}

async fn run_token_pipeline(api_key: &str, access_token: &str) -> Result<()> {
    info!("🚀 Starting NSE Token Pipeline...");
    
    // --- Step 1: Download instruments CSV ---
    info!("📥 Downloading instruments CSV from Zerodha API...");
    let url = "https://api.kite.trade/instruments";
    let client = reqwest::Client::new();
    let resp = client.get(url).send().await?.text().await?;
    
    info!("✅ Downloaded instruments CSV ({} bytes)", resp.len());
    
    // --- Step 2: Parse CSV and extract NSE:EQ instruments ---
    info!("🔍 Step 2: Parsing CSV and filtering for NSE:EQ instruments...");
    let mut rdr = csv::Reader::from_reader(resp.as_bytes());
    
    let mut eq_instruments = Vec::new();
    let mut total_instruments = 0;
    let mut filtered_out = 0;
    
    for result in rdr.deserialize() {
        let record: Instrument = result?;
        total_instruments += 1;
        
        if record.exchange == "NSE" && record.instrument_type == "EQ" && record.segment == "NSE" {
            // Skip risky series like BE, BZ, SM (delivery-only, illiquid, small cap)
            if record.tradingsymbol.contains("-BE") || 
               record.tradingsymbol.contains("-BZ") || 
               record.tradingsymbol.contains("-SM") ||
               record.tradingsymbol.contains("-GB") ||
               record.tradingsymbol.contains("-SG") ||
               record.tradingsymbol.contains("-VI") ||
               record.tradingsymbol.contains("-SR") ||
               record.tradingsymbol.contains("GOLDBONDS") {
                filtered_out += 1;
                continue;
            }
            
            // Only include lot size 1 (more liquid)
            if record.lot_size == "1" {
                eq_instruments.push(record);
            } else {
                filtered_out += 1;
            }
        } else {
            filtered_out += 1;
        }
    }
    
    // Sort by instrument token (correlates with listing order) and take first 2000
    eq_instruments.sort_by(|a, b| a.instrument_token.parse::<u32>().unwrap_or(0).cmp(&b.instrument_token.parse::<u32>().unwrap_or(0)));
    if eq_instruments.len() > 2000 {
        eq_instruments.truncate(2000);
        info!("📊 Limited to first 2000 instruments (sorted by token)");
    }
    
    info!("✅ Step 2 Complete: Found {} NSE:EQ instruments (filtered {} non-equity)", eq_instruments.len(), filtered_out);
    info!("📊 Total instruments processed: {}", total_instruments);
    
    if eq_instruments.is_empty() {
        return Err(anyhow::anyhow!("No NSE:EQ instruments found"));
    }
    
    // Save ALL equity instruments to JSON (without LTP)
    info!("💾 Saving ALL NSE:EQ instruments to all_nse_equity_tokens.json...");
    let mut file = File::create("all_nse_equity_tokens.json")?;
    let json_output = serde_json::to_string_pretty(&eq_instruments)?;
    file.write_all(json_output.as_bytes())?;
    info!("✅ Saved {} NSE:EQ instruments -> all_nse_equity_tokens.json", eq_instruments.len());
    
    // --- Step 3: Get LTP data in batches ---
    info!("💰 Step 3: Fetching LTP data in batches of 200...");
    
    let mut tradable = Vec::new();
    let mut api_errors = 0;
    
    for (chunk_idx, chunk) in eq_instruments.chunks(200).enumerate() {
        info!("📡 Processing batch {}/{} ({} instruments)", 
              chunk_idx + 1, 
              (eq_instruments.len() + 199) / 200, 
              chunk.len());
        
        // Build query string for batch
        let query: String = chunk
            .iter()
            .map(|r| format!("i=NSE:{}", r.tradingsymbol))
            .collect::<Vec<_>>()
            .join("&");
        
        let quote_url = format!("https://api.kite.trade/quote?{}", query);
        
        match client
            .get(&quote_url)
            .header("X-Kite-Version", "3")
            .header("Authorization", format!("token {}:{}", api_key, access_token))
            .send()
            .await
        {
            Ok(res) => {
                if res.status().is_success() {
                    match res.json::<serde_json::Value>().await {
                        Ok(json) => {
                            if let Some(data) = json.get("data").and_then(|d| d.as_object()) {
                                for (symbol, quote) in data {
                                    if let Some(last_price) = quote["last_price"].as_f64() {
                                        if let Some(instrument_token) = quote["instrument_token"].as_u64() {
                                            // Find the original instrument to get name
                                            let instrument_name = chunk.iter()
                                                .find(|inst| format!("NSE:{}", inst.tradingsymbol) == *symbol)
                                                .map(|inst| inst.name.clone())
                                                .unwrap_or_else(|| "Unknown".to_string());
                                            
                                            tradable.push(TradableToken {
                                                symbol: symbol.clone(),
                                                token: instrument_token as u32,
                                                price: last_price,
                                                name: instrument_name,
                                            });
                                        }
                                    }
                                }
                            }
                        }
                        Err(e) => {
                            log::warn!("⚠️ Failed to parse JSON for batch {}: {}", chunk_idx + 1, e);
                            api_errors += 1;
                        }
                    }
                } else {
                    log::warn!("⚠️ API error for batch {}: Status {}", chunk_idx + 1, res.status());
                    api_errors += 1;
                }
            }
            Err(e) => {
                log::warn!("⚠️ Request failed for batch {}: {}", chunk_idx + 1, e);
                api_errors += 1;
            }
        }
        
        // Rate limiting: sleep 1 second between batches
        tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
    }
    
    info!("📊 LTP fetching stats:");
    info!("  - Tradable tokens: {}", tradable.len());
    info!("  - API errors: {}", api_errors);
    
    if tradable.is_empty() {
        return Err(anyhow::anyhow!("No tradable tokens found"));
    }
    
    // Sort by price for better readability
    tradable.sort_by(|a, b| a.price.partial_cmp(&b.price).unwrap());
    
    // --- Step 4: Save tradable tokens JSON ---
    info!("💾 Step 4: Saving tradable tokens to tradable_tokens.json...");
    let mut file = File::create("tradable_tokens.json")?;
    let json_output = serde_json::to_string_pretty(&tradable)?;
    file.write_all(json_output.as_bytes())?;
    
    info!("✅ Pipeline completed successfully!");
    info!("📈 Step 4 Complete: Saved {} tradable tokens -> tradable_tokens.json", tradable.len());
    
    // Print some sample tokens
    info!("🔍 Sample tokens:");
    for (i, token) in tradable.iter().take(5).enumerate() {
        info!("  {}. {} - {} (Token: {}, Price: ₹{:.2})", 
              i + 1, token.symbol, token.name, token.token, token.price);
    }
    
    if tradable.len() > 5 {
        info!("  ... and {} more tokens", tradable.len() - 5);
    }
    
    Ok(())
}
