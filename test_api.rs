use reqwest;
use serde_json;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let api_key = "1urf6ofjq7ahd52t";
    let access_token = "SgrU0ptlOS4x3y20dnqDUgnh38wqaceT";
    
    // Test profile API first
    let profile_url = "https://api.kite.trade/user/profile";
    let client = reqwest::Client::new();
    
    println!("Testing profile API...");
    let response = client
        .get(profile_url)
        .header("Authorization", format!("token {}:{}", api_key, access_token))
        .send()
        .await?;
    
    println!("Profile API Status: {}", response.status());
    if response.status().is_success() {
        let text = response.text().await?;
        println!("Profile Response: {}", text);
    } else {
        let text = response.text().await?;
        println!("Profile Error: {}", text);
    }
    
    // Test historical data API
    let token = 5058817;
    let interval = "minute";
    let from_date = "2025-09-11";
    let to_date = "2025-09-14";
    
    let hist_url = format!(
        "https://api.kite.trade/instruments/historical/{}/{}/{}/{}/regular",
        token, interval, from_date, to_date
    );
    
    println!("\nTesting historical data API...");
    println!("URL: {}", hist_url);
    
    let response = client
        .get(&hist_url)
        .header("Authorization", format!("token {}:{}", api_key, access_token))
        .send()
        .await?;
    
    println!("Historical API Status: {}", response.status());
    if response.status().is_success() {
        let text = response.text().await?;
        println!("Historical Response: {}", text);
    } else {
        let text = response.text().await?;
        println!("Historical Error: {}", text);
    }
    
    Ok(())
}
