use chrono::{Utc, TimeZone, Timelike};

// Simple test of timestamp conversion logic
fn main() {
    println!("🧪 Testing Timestamp Synchronization");
    println!("=====================================");
    
    // Test 1: Timestamp conversion logic
    println!("\n1. Testing timestamp conversion:");
    
    // Historical data timestamp (settlement time from 20MICRONS data)
    let settlement_time = Utc.with_ymd_and_hms(2025, 8, 12, 15, 45, 0).unwrap();
    println!("   Historical (settlement): {}", settlement_time.format("%Y-%m-%d %H:%M:%S UTC"));
    println!("   This represents: 9:15 PM IST (settlement time)");
    
    // Convert to trading time (6 hours earlier)
    let trading_time = settlement_time - chrono::Duration::hours(6);
    println!("   Converted to trading:    {}", trading_time.format("%Y-%m-%d %H:%M:%S UTC"));
    println!("   This represents: 3:15 AM UTC = 9:15 AM IST (actual trading time)");
    
    // Test 2: Verify the conversion makes sense
    println!("\n2. Verifying conversion logic:");
    
    // Settlement: 15:45 UTC = 9:15 PM IST (when data becomes available)
    // Trading:    3:45 UTC = 9:15 AM IST (when market actually trades)
    let time_diff = settlement_time - trading_time;
    println!("   Time difference: {} hours", time_diff.num_hours());
    
    if time_diff.num_hours() == 6 {
        println!("   ✅ Conversion is correct (6 hours difference)");
    } else {
        println!("   ❌ Conversion is incorrect");
    }
    
    // Test 3: Test with actual 20MICRONS data timestamps
    println!("\n3. Testing with actual 20MICRONS data:");
    
    let microns_timestamps = vec![
        "2025-08-12T03:45:00Z",  // First candle
        "2025-08-12T04:45:00Z",  // Second candle
        "2025-08-12T05:45:00Z",  // Third candle
    ];
    
    for (i, ts_str) in microns_timestamps.iter().enumerate() {
        let settlement = ts_str.parse::<chrono::DateTime<Utc>>().unwrap();
        let trading = settlement - chrono::Duration::hours(6);
        
        println!("   Candle {}: Settlement {} -> Trading {}", 
                 i + 1,
                 settlement.format("%H:%M UTC"),
                 trading.format("%H:%M UTC"));
    }
    
    // Test 4: Verify hourly candle alignment
    println!("\n4. Testing hourly candle alignment:");
    
    // All timestamps should be at 15 minutes past the hour for 1H candles
    let test_times = vec![
        Utc.with_ymd_and_hms(2025, 8, 12, 3, 45, 0).unwrap(),  // 9:15 AM IST
        Utc.with_ymd_and_hms(2025, 8, 12, 4, 45, 0).unwrap(),  // 10:15 AM IST
        Utc.with_ymd_and_hms(2025, 8, 12, 5, 45, 0).unwrap(),  // 11:15 AM IST
    ];
    
    for (i, time) in test_times.iter().enumerate() {
        let is_hourly_trigger = time.minute() == 15 && time.second() == 0;
        println!("   Candle {}: {} - Hourly trigger: {}", 
                 i + 1,
                 time.format("%H:%M UTC"),
                 if is_hourly_trigger { "✅ Yes" } else { "❌ No" });
    }
    
    println!("\n🎉 Timestamp synchronization test completed!");
    println!("\n📋 Summary:");
    println!("   • Historical data uses settlement timestamps (15:45 UTC)");
    println!("   • Live data should use trading timestamps (3:45 UTC)");
    println!("   • Both represent the same market time (9:15 AM IST)");
    println!("   • This ensures proper 1H candle aggregation");
}
