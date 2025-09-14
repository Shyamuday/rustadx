use std::time::Instant;

// Test our parallel processing improvements directly
fn main() {
    println!("🚀 TESTING RUST PARALLEL PROCESSING POWER!");
    
    // Test 1: Parallel File Discovery
    test_parallel_file_discovery();
    
    // Test 2: Parallel Token Processing 
    test_parallel_token_processing();
    
    println!("✅ PARALLEL PROCESSING TESTS COMPLETED!");
}

fn test_parallel_file_discovery() {
    use std::fs;
    use rayon::prelude::*;
    
    println!("\n📂 TEST 1: Parallel File Discovery");
    
    let historical_dir = "/Users/shyam/Desktop/omega/data/historical";
    
    if let Ok(entries) = fs::read_dir(&historical_dir) {
        // 🚀 PARALLEL PROCESSING
        let start_time = Instant::now();
        let parallel_files: Vec<_> = entries
            .par_bridge()
            .filter_map(|entry| entry.ok())
            .filter(|entry| {
                entry.path().is_file() && 
                entry.file_name().to_string_lossy().ends_with("_1h_candles.json")
            })
            .map(|entry| {
                let filename = entry.file_name().to_string_lossy().to_string();
                filename.replace("_1h_candles.json", "")
            })
            .collect();
        let parallel_time = start_time.elapsed();
        
        // 🐌 SEQUENTIAL PROCESSING  
        let start_time = Instant::now();
        let sequential_files: Vec<_> = fs::read_dir(&historical_dir).unwrap()
            .filter_map(|entry| entry.ok())
            .filter(|entry| {
                entry.path().is_file() && 
                entry.file_name().to_string_lossy().ends_with("_1h_candles.json")
            })
            .map(|entry| {
                let filename = entry.file_name().to_string_lossy().to_string();
                filename.replace("_1h_candles.json", "")
            })
            .collect();
        let sequential_time = start_time.elapsed();
        
        println!("⚡ PARALLEL: {} symbols in {:.4}s", parallel_files.len(), parallel_time.as_secs_f64());
        println!("🐌 SEQUENTIAL: {} symbols in {:.4}s", sequential_files.len(), sequential_time.as_secs_f64());
        
        let speedup = sequential_time.as_secs_f64() / parallel_time.as_secs_f64();
        println!("🚀 SPEEDUP: {:.1}x faster!", speedup);
        println!("📊 Found {} symbols ready for backtesting", parallel_files.len());
    }
}

fn test_parallel_token_processing() {
    use rayon::prelude::*;
    
    println!("\n💰 TEST 2: Parallel Token Processing");
    
    // Create test data similar to our trading tokens
    let test_tokens: Vec<(u64, f64)> = (1..10000)
        .map(|i| (i as u64, (i as f64) * 1.5 + 100.0))
        .collect();
    
    let price_min = 200.0;
    let price_max = 500.0;
    
    // 🚀 PARALLEL FILTERING
    let start_time = Instant::now();
    let parallel_filtered: Vec<_> = test_tokens
        .par_iter()
        .filter(|(_, price)| *price >= price_min && *price <= price_max)
        .collect();
    let parallel_time = start_time.elapsed();
    
    // 🐌 SEQUENTIAL FILTERING
    let start_time = Instant::now();
    let sequential_filtered: Vec<_> = test_tokens
        .iter()
        .filter(|(_, price)| *price >= price_min && *price <= price_max)
        .collect();
    let sequential_time = start_time.elapsed();
    
    println!("⚡ PARALLEL: {} tokens filtered in {:.4}s", parallel_filtered.len(), parallel_time.as_secs_f64());
    println!("🐌 SEQUENTIAL: {} tokens filtered in {:.4}s", sequential_filtered.len(), sequential_time.as_secs_f64());
    
    let speedup = sequential_time.as_secs_f64() / parallel_time.as_secs_f64();
    println!("🚀 SPEEDUP: {:.1}x faster!", speedup);
}
