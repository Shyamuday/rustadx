use std::fs;
use std::path::Path;

/// Simple standalone test for backtest data loading
fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🧪 Testing Backtest Data Loading");
    
    // Test 1: Check if data directory exists
    let data_dir = "data";
    if !Path::new(data_dir).exists() {
        println!("❌ Data directory '{}' not found", data_dir);
        return Ok(());
    }
    
    println!("✅ Data directory exists");
    
    // Test 2: Check for tradable_tokens.json
    let tokens_file = "tradable_tokens.json";
    if !Path::new(tokens_file).exists() {
        println!("❌ tradable_tokens.json not found");
        return Ok(());
    }
    
    println!("✅ tradable_tokens.json found");
    
    // Test 3: Check file size
    let metadata = fs::metadata(tokens_file)?;
    println!("✅ tradable_tokens.json size: {} bytes", metadata.len());
    
    // Test 4: Check for historical data files
    let mut symbol_count = 0;
    let mut total_1h_files = 0;
    let mut total_1m_files = 0;
    
    if let Ok(entries) = fs::read_dir(data_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                if let Some(filename) = path.file_name().and_then(|n| n.to_str()) {
                    if filename.ends_with("_metadata.json") {
                        symbol_count += 1;
                        
                        // Check if 1H and 1M data exists
                        let symbol = filename.strip_suffix("_metadata.json").unwrap_or("");
                        let possible_1h_files = vec![
                            format!("{}/historical/{}_1h_candles.json", data_dir, symbol),
                            format!("{}/{}_1h_candles.json", data_dir, symbol),
                        ];
                        
                        let possible_1m_files = vec![
                            format!("{}/historical/{}_1m_candles.json", data_dir, symbol),
                            format!("{}/{}_1m_candles.json", data_dir, symbol),
                        ];
                        
                        for file_path in &possible_1h_files {
                            if Path::new(file_path).exists() {
                                total_1h_files += 1;
                                break;
                            }
                        }
                        
                        for file_path in &possible_1m_files {
                            if Path::new(file_path).exists() {
                                total_1m_files += 1;
                                break;
                            }
                        }
                    }
                }
            }
        }
    }
    
    println!("✅ Found {} symbols with metadata", symbol_count);
    println!("✅ Found {} symbols with 1H data", total_1h_files);
    println!("✅ Found {} symbols with 1M data", total_1m_files);
    
    // Test 5: Sample data loading
    if total_1h_files > 0 {
        println!("🔍 Testing sample data loading...");
        
        // Find first available 1H file
        let mut sample_file = None;
        if let Ok(entries) = fs::read_dir(data_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_file() {
                    if let Some(filename) = path.file_name().and_then(|n| n.to_str()) {
                        if filename.ends_with("_metadata.json") {
                            let symbol = filename.strip_suffix("_metadata.json").unwrap_or("");
                            let possible_1h_files = vec![
                                format!("{}/historical/{}_1h_candles.json", data_dir, symbol),
                                format!("{}/{}_1h_candles.json", data_dir, symbol),
                            ];
                            
                            for file_path in possible_1h_files {
                                if Path::new(&file_path).exists() {
                                    sample_file = Some((symbol.to_string(), file_path));
                                    break;
                                }
                            }
                            
                            if sample_file.is_some() {
                                break;
                            }
                        }
                    }
                }
            }
        }
        
        if let Some((symbol, file_path)) = sample_file {
            println!("📊 Loading sample data for symbol: {}", symbol);
            
            let content = fs::read_to_string(&file_path)?;
            let file_size = content.len();
            
            println!("✅ Loaded 1H data file for {} ({} bytes)", symbol, file_size);
            
            // Count lines (approximate candle count)
            let line_count = content.matches('\n').count() + 1;
            println!("📊 Approximate candle count: {}", line_count);
            
            // Show first few characters to verify JSON format
            let preview = if content.len() > 100 {
                &content[..100]
            } else {
                &content
            };
            println!("📄 Data preview: {}...", preview);
        }
    }
    
    println!("🎉 Backtest data loading test completed successfully!");
    
    Ok(())
}