use serde::{Deserialize, Serialize};
use anyhow::Result;
use std::fs::File;
use crate::logger::LogCategory;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KiteCredentials {
    pub api_key: String,
    pub api_secret: String,
    pub access_token: Option<String>,
    pub base_url: String,
    pub websocket_url: String,
    pub redirect_url: String,
}

impl Default for KiteCredentials {
    fn default() -> Self {
        Self {
            api_key: "1urf6ofjq7ahd52t".to_string(),
            api_secret: "13kjztc6zx9zjx5ch2cxl6v77lz5uprm".to_string(),
            access_token: None,
            base_url: "https://api.kite.trade".to_string(),
            websocket_url: "wss://ws.kite.trade/websocket".to_string(),
            redirect_url: "http://localhost:3000/callback".to_string(),
        }
    }
}

impl KiteCredentials {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_access_token(mut self, token: String) -> Self {
        self.access_token = Some(token);
        self
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct TradingCredentials {
    pub api_key: String,
    pub api_secret: String,
    pub access_token: String,
    pub base_url: String,
    pub websocket_url: String,
    pub redirect_url: String,
}

impl TradingCredentials {
    pub fn to_kite_credentials(&self) -> KiteCredentials {
        KiteCredentials {
            api_key: self.api_key.clone(),
            api_secret: self.api_secret.clone(),
            access_token: Some(self.access_token.clone()),
            base_url: self.base_url.clone(),
            websocket_url: self.websocket_url.clone(),
            redirect_url: self.redirect_url.clone(),
        }
    }
}

/// Load trading credentials from file - centralized credential loading
pub async fn load_trading_credentials(file_path: &str) -> Result<KiteCredentials> {
    crate::trading_info!(LogCategory::Data, "📂 Loading trading credentials from {}", file_path);
    
    // Load from the specified file
    let file = File::open(file_path)?;
    let trading_creds: TradingCredentials = serde_json::from_reader(file)?;
    crate::trading_info!(LogCategory::Data, "✅ Trading credentials loaded from {}", file_path);
    
    // Convert to KiteCredentials format
    let kite_creds = trading_creds.to_kite_credentials();
    crate::trading_info!(LogCategory::Data, "✅ Trading credentials converted to KiteCredentials format");
    
    Ok(kite_creds)
}

