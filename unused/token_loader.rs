use anyhow::Result;
use crate::logger::LogCategory;
use crate::core_utils::TradableToken; // Use centralized token structure
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::File;

impl TradingCredentials {
    pub fn to_kite_credentials(&self) -> crate::credentials::KiteCredentials {
        crate::credentials::KiteCredentials {
            api_key: self.api_key.clone(),
            api_secret: self.api_secret.clone(), // Use actual API secret for token exchange
            access_token: Some(self.access_token.clone()),
            base_url: self.base_url.clone(),
            websocket_url: self.websocket_url.clone(),
            redirect_url: self.redirect_url.clone(),
        }
    }
}

// TradableToken moved to core_utils.rs - use that instead

#[derive(Debug, Clone, Deserialize)]
pub struct TradingCredentials {
    pub api_key: String,
    pub api_secret: String,
    pub access_token: String,
    pub base_url: String,
    pub websocket_url: String,
    pub redirect_url: String,
}

pub struct TokenLoader {
    tokens: Vec<TradableToken>,
    token_map: HashMap<u32, TradableToken>,
}

impl TokenLoader {
    pub fn new() -> Self {
        Self {
            tokens: Vec::new(),
            token_map: HashMap::new(),
        }
    }

    pub fn load_from_file(&mut self, file_path: &str) -> Result<()> {
        crate::trading_info!(LogCategory::Data, "📂 Loading tradable tokens from {}", file_path);
        
        let file = File::open(file_path)?;
        let tokens: Vec<TradableToken> = serde_json::from_reader(file)?;
        
        self.tokens = tokens.clone();
        self.token_map.clear();
        
        for token in &self.tokens {
            self.token_map.insert(token.token, token.clone());
        }
        
        crate::trading_info!(LogCategory::Data, "✅ Loaded {} tradable tokens", self.tokens.len());
        Ok(())
    }

    pub fn get_all_tokens(&self) -> &[TradableToken] {
        &self.tokens
    }

    pub fn get_token_by_id(&self, token_id: u32) -> Option<&TradableToken> {
        self.token_map.get(&token_id)
    }

    pub fn get_tokens_by_price_range(&self, min_price: f64, max_price: f64) -> Vec<&TradableToken> {
        self.tokens
            .iter()
            .filter(|token| token.price >= min_price && token.price <= max_price)
            .collect()
    }

    pub fn get_token_count(&self) -> usize {
        self.tokens.len()
    }

    pub fn get_token_mapping(&self) -> std::collections::HashMap<u64, String> {
        self.tokens.iter()
            .map(|token| (token.token as u64, token.symbol.clone()))
            .collect()
    }

    pub fn get_price_range(&self) -> (f64, f64) {
        if self.tokens.is_empty() {
            return (0.0, 0.0);
        }
        
        let min_price = self.tokens.iter().map(|t| t.price).fold(f64::INFINITY, f64::min);
        let max_price = self.tokens.iter().map(|t| t.price).fold(0.0, f64::max);
        
        (min_price, max_price)
    }

    pub fn print_summary(&self) {
        if self.tokens.is_empty() {
            crate::trading_warn!(LogCategory::Data, "⚠️ No tokens loaded");
            return;
        }

        let (min_price, max_price) = self.get_price_range();
        crate::trading_info!(LogCategory::Data, "📊 Token Summary:");
        crate::trading_info!(LogCategory::Data, "  - Total tokens: {}", self.tokens.len());
        crate::trading_info!(LogCategory::Data, "  - Price range: ₹{:.2} - ₹{:.2}", min_price, max_price);
        
        // Show sample tokens
        crate::trading_info!(LogCategory::Data, "🔍 Sample tokens:");
        for (i, token) in self.tokens.iter().take(5).enumerate() {
            crate::trading_info!(LogCategory::Data, "  {}. {} - {} (Token: {}, Price: ₹{:.2})", 
                  i + 1, token.symbol, token.name, token.token, token.price);
        }
        
        if self.tokens.len() > 5 {
            crate::trading_info!(LogCategory::Data, "  ... and {} more tokens", self.tokens.len() - 5);
        }
    }
}

pub async fn load_trading_credentials(file_path: &str) -> Result<TradingCredentials> {
    crate::trading_info!(LogCategory::Data, "📂 Loading trading credentials from {}", file_path);
    
    // First try to load from the specified file
    let mut credentials = match File::open(file_path) {
        Ok(file) => {
            let creds: TradingCredentials = serde_json::from_reader(file)?;
            crate::trading_info!(LogCategory::Data, "✅ Trading credentials loaded from {}", file_path);
            creds
        }
        Err(_) => {
            crate::trading_warn!(LogCategory::Data, "⚠️ Could not load from {}, trying alternative sources", file_path);
            return load_credentials_from_session();
        }
    };
    
    // Skip token validation for now - use token directly from credentials file
    // The trading system will handle authentication if the token is actually invalid
    crate::trading_info!(LogCategory::Data, "🔄 Using token from credentials file without validation");
    
    crate::trading_info!(LogCategory::Data, "✅ Trading credentials loaded successfully");
    Ok(credentials)
}

async fn is_token_valid(api_key: &str, access_token: &str) -> Result<bool> {
    let client = reqwest::Client::new();
    let response = client
        .get("https://api.kite.trade/user/profile")
        .header("X-Kite-Version", "3")
        .header("Authorization", format!("token {}:{}", api_key, access_token))
        .send()
        .await?;
    
    Ok(response.status().is_success())
}

fn load_credentials_from_session() -> Result<TradingCredentials> {
    crate::trading_info!(LogCategory::Data, "📂 Loading credentials from zerodha_session.json");
    
    let session_file = File::open("zerodha_session.json")?;
    let session: serde_json::Value = serde_json::from_reader(session_file)?;
    
    let access_token = session["access_token"]
        .as_str()
        .ok_or_else(|| anyhow::anyhow!("No access_token in session file"))?;
    
    let expires_at = session["expires_at"]
        .as_u64()
        .ok_or_else(|| anyhow::anyhow!("No expires_at in session file"))?;
    
    // Check if token is expired
    let current_time = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_secs();
    
    if current_time > expires_at {
        crate::trading_warn!(LogCategory::Data, "⚠️ Session token has expired (expired at: {}, current: {})", expires_at, current_time);
        return Err(anyhow::anyhow!("Session token has expired"));
    }
    
    // Load base credentials from trading_credentials.json for other fields
    let base_file = File::open("trading_credentials.json")?;
    let mut base_credentials: TradingCredentials = serde_json::from_reader(base_file)?;
    
    // Update with the valid token from session
    base_credentials.access_token = access_token.to_string();
    
    crate::trading_info!(LogCategory::Data, "✅ Using valid token from session (expires at: {})", expires_at);
    Ok(base_credentials)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_token_loader() {
        let mut loader = TokenLoader::new();
        assert_eq!(loader.get_token_count(), 0);
        
        // Test with empty loader
        let (min, max) = loader.get_price_range();
        assert_eq!(min, 0.0);
        assert_eq!(max, 0.0);
    }

    #[test]
    fn test_price_filtering() {
        let tokens = vec![
            TradableToken { symbol: "NSE:A".to_string(), token: 1, price: 100.0, name: "Company A".to_string() },
            TradableToken { symbol: "NSE:B".to_string(), token: 2, price: 200.0, name: "Company B".to_string() },
            TradableToken { symbol: "NSE:C".to_string(), token: 3, price: 300.0, name: "Company C".to_string() },
        ];
        
        let mut loader = TokenLoader::new();
        loader.tokens = tokens;
        loader.token_map = loader.tokens.iter().map(|t| (t.token, t.clone())).collect();
        
        let filtered = loader.get_tokens_by_price_range(150.0, 250.0);
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].symbol, "NSE:B");
    }
}
