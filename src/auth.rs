use crate::credentials::KiteCredentials;
use crate::enhanced_error::{TradingError, ErrorContext, TradingResult};
use crate::models::LoginResponse;
use reqwest::Client;
use serde_json::json;
use sha2::{Digest, Sha256};
use base64::Engine;

pub struct AuthManager {
    credentials: KiteCredentials,
    client: Client,
}

impl AuthManager {
    pub fn new(credentials: KiteCredentials) -> Self {
        Self {
            credentials,
            client: Client::new(),
        }
    }

    /// Generate login URL for user authentication
    pub fn get_login_url(&self) -> TradingResult<String> {
        let url = format!(
            "{}/connect/login?api_key={}&redirect_url={}",
            self.credentials.base_url,
            self.credentials.api_key,
            self.credentials.redirect_url
        );
        Ok(url)
    }

    /// Generate access token from request token
    pub async fn generate_access_token(&self, request_token: &str) -> TradingResult<String> {
        let checksum = self.generate_checksum(request_token)?;
        
        let payload = json!({
            "api_key": self.credentials.api_key,
            "request_token": request_token,
            "checksum": checksum
        });

        let response = self.client
            .post(&format!("{}/session/token", self.credentials.base_url))
            .json(&payload)
            .send()
            .await?;

        if !response.status().is_success() {
            return Err(TradingError::AuthError {
                message: format!("Failed to generate access token: {}", response.status()),
                context: ErrorContext::new("generate_access_token", "auth"),
            });
        }

        let login_response: LoginResponse = response.json().await?;
        
        if login_response.status != "success" {
            return Err(TradingError::AuthError {
                message: login_response.message.unwrap_or_else(|| "Authentication failed".to_string()),
                context: ErrorContext::new("generate_access_token", "auth"),
            });
        }

        let access_token = login_response.data
            .ok_or_else(|| TradingError::AuthError {
                message: "No data in login response".to_string(),
                context: ErrorContext::new("generate_access_token", "auth"),
            })?
            .access_token;

        Ok(access_token)
    }

    /// Generate checksum for API requests
    fn generate_checksum(&self, request_token: &str) -> TradingResult<String> {
        let data = format!("{}&{}&{}", 
            self.credentials.api_key, 
            request_token, 
            self.credentials.api_secret
        );
        
        let mut hasher = Sha256::new();
        hasher.update(data.as_bytes());
        let hash = hasher.finalize();
        
        Ok(base64::engine::general_purpose::STANDARD.encode(hash))
    }

    /// Refresh access token using refresh token
    pub async fn refresh_access_token(&self, refresh_token: &str) -> TradingResult<String> {
        let checksum = self.generate_checksum(refresh_token)?;
        
        let payload = json!({
            "api_key": self.credentials.api_key,
            "refresh_token": refresh_token,
            "checksum": checksum
        });

        let response = self.client
            .post(&format!("{}/session/refresh_token", self.credentials.base_url))
            .json(&payload)
            .send()
            .await?;

        if !response.status().is_success() {
            return Err(TradingError::AuthError {
                message: format!("Failed to refresh access token: {}", response.status()),
                context: ErrorContext::new("refresh_access_token", "auth"),
            });
        }

        let login_response: LoginResponse = response.json().await?;
        
        if login_response.status != "success" {
            return Err(TradingError::AuthError {
                message: login_response.message.unwrap_or_else(|| "Token refresh failed".to_string()),
                context: ErrorContext::new("refresh_access_token", "auth"),
            });
        }

        let access_token = login_response.data
            .ok_or_else(|| TradingError::AuthError {
                message: "No data in refresh response".to_string(),
                context: ErrorContext::new("refresh_access_token", "auth"),
            })?
            .access_token;

        Ok(access_token)
    }

    /// Invalidate access token
    pub async fn invalidate_access_token(&self, access_token: &str) -> TradingResult<()> {
        let checksum = self.generate_checksum(access_token)?;
        
        let payload = json!({
            "api_key": self.credentials.api_key,
            "access_token": access_token,
            "checksum": checksum
        });

        let response = self.client
            .delete(&format!("{}/session/token", self.credentials.base_url))
            .json(&payload)
            .send()
            .await?;

        if !response.status().is_success() {
            return Err(TradingError::AuthError {
                message: format!("Failed to invalidate access token: {}", response.status()),
                context: ErrorContext::new("invalidate_access_token", "auth"),
            });
        }

        Ok(())
    }
}

