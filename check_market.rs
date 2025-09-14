use chrono::Utc;

mod timezone_utils;

fn main() {
    let now_utc = Utc::now();
    let is_market_open = timezone_utils::is_market_hours_ist(now_utc);
    
    println!("🕐 Current time: {} / {}", 
             timezone_utils::format_time_utc(now_utc), 
             timezone_utils::format_time_ist(now_utc));
    
    if is_market_open {
        println!("✅ Market is OPEN");
    } else {
        println!("❌ Market is CLOSED");
        let next_open = timezone_utils::get_next_market_open_utc();
        println!("⏰ Next market open: {}", timezone_utils::format_time_ist(next_open));
    }
}

