use crate::credentials::KiteCredentials;
use crate::enhanced_error::{TradingError, ErrorContext, TradingResult};
use crate::models::{Quote, Order, Position, Instrument, ProfileData};
use reqwest::Client;
use serde_json::json;
use std::collections::HashMap;

#[derive(Clone)]
pub struct KiteApi {
    credentials: KiteCredentials,
    client: Client,
}

impl KiteApi {
    pub fn new(credentials: KiteCredentials) -> Self {
        Self {
            credentials,
            client: Client::new(),
        }
    }

    pub fn get_client(&self) -> &Client {
        &self.client
    }

    /// Update access token
    pub fn update_access_token(&mut self, access_token: &str) {
        self.credentials.access_token = Some(access_token.to_string());
        crate::trading_info!(crate::logger::LogCategory::Api, "🔑 API access token updated");
    }

    pub fn get_credentials(&self) -> &KiteCredentials {
        &self.credentials
    }

    /// Get user profile
    pub async fn get_profile(&self) -> TradingResult<ProfileData> {
        crate::trading_info!(crate::logger::LogCategory::Api, "🔍 Fetching user profile");
        
        let access_token = self.credentials.access_token
            .as_ref()
            .ok_or(TradingError::AuthError {
                message: "Access token not found. Please authenticate first.".to_string(),
                context: ErrorContext::new("get_profile", "api"),
            })?;

        let response = self.client
            .get(&format!("{}/user/profile", self.credentials.base_url))
            .header("Authorization", format!("token {}:{}", self.credentials.api_key, access_token))
            .send()
            .await?;

        if !response.status().is_success() {
            crate::trading_error!(crate::logger::LogCategory::Api, "❌ Failed to get profile: {}", response.status());
            return Err(TradingError::ApiError {
                message: "Failed to get profile".to_string(),
                code: response.status().to_string(),
                context: ErrorContext::new("get_profile", "api"),
            });
        }

        let profile: ProfileData = response.json().await?;
        crate::trading_info!(crate::logger::LogCategory::Api, "✅ User profile fetched successfully");
        Ok(profile)
    }

    /// Get quotes for instruments
    pub async fn get_quotes(&self, instruments: &[String]) -> TradingResult<HashMap<String, Quote>> {
        crate::trading_info!(crate::logger::LogCategory::Api, "📊 Fetching quotes for {} instruments", instruments.len());
        
        let access_token = self.credentials.access_token
            .as_ref()
            .ok_or(TradingError::AuthError {
                message: "Access token not found. Please authenticate first.".to_string(),
                context: ErrorContext::new("get_quotes", "api"),
            })?;

        let instruments_str = instruments.join(",");
        let url = format!("{}/quote?i={}", self.credentials.base_url, instruments_str);

        let response = self.client
            .get(&url)
            .header("Authorization", format!("token {}:{}", self.credentials.api_key, access_token))
            .send()
            .await?;

        if !response.status().is_success() {
            crate::trading_error!(crate::logger::LogCategory::Api, "❌ Failed to get quotes: {}", response.status());
            return Err(TradingError::ApiError {
                message: "Failed to get quotes".to_string(),
                code: response.status().to_string(),
                context: ErrorContext::new("get_quotes", "api"),
            });
        }

        let quotes: HashMap<String, Quote> = response.json().await?;
        crate::trading_info!(crate::logger::LogCategory::Api, "✅ Successfully fetched {} quotes", quotes.len());
        Ok(quotes)
    }

    /// Get historical data
    pub async fn get_historical_data(
        &self,
        instrument_token: u64,
        from_date: &str,
        to_date: &str,
        interval: &str,
    ) -> TradingResult<serde_json::Value> {
        crate::trading_info!(crate::logger::LogCategory::Api, "📈 Fetching historical data for token {} ({} to {}, interval: {})", 
            instrument_token, from_date, to_date, interval);
        
        let access_token = self.credentials.access_token
            .as_ref()
            .ok_or(TradingError::AuthError {
                message: "Access token not found. Please authenticate first.".to_string(),
                context: ErrorContext::new("get_historical_data", "api"),
            })?;

        let url = format!(
            "{}/instruments/historical/{}/{}?from={}&to={}&continuous=0&oi=0",
            self.credentials.base_url,
            instrument_token,
            interval,
            from_date,
            to_date
        );

        let response = self.client
            .get(&url)
            .header("Authorization", format!("token {}:{}", self.credentials.api_key, access_token))
            .send()
            .await?;

        if !response.status().is_success() {
            crate::trading_error!(crate::logger::LogCategory::Api, "❌ Failed to get historical data for token {}: {}", 
                instrument_token, response.status());
            return Err(TradingError::ApiError {
                message: "Failed to get historical data".to_string(),
                code: response.status().to_string(),
                context: ErrorContext::new("get_historical_data", "api"),
            });
        }

        let data: serde_json::Value = response.json().await?;
        crate::trading_info!(crate::logger::LogCategory::Api, "✅ Successfully fetched historical data for token {}", instrument_token);
        Ok(data)
    }

    /// Place order
    pub async fn place_order(
        &self,
        variety: &str,
        exchange: &str,
        trading_symbol: &str,
        transaction_type: &str,
        product: &str,
        order_type: &str,
        quantity: u64,
        price: Option<f64>,
        trigger_price: Option<f64>,
    ) -> TradingResult<String> {
        crate::trading_info!(crate::logger::LogCategory::Orders, "📝 Placing order: {} {} {} {} (Qty: {}, Price: {:?})", 
            transaction_type, trading_symbol, order_type, product, quantity, price);
        
        let access_token = self.credentials.access_token
            .as_ref()
            .ok_or(TradingError::AuthError {
                message: "Access token not found. Please authenticate first.".to_string(),
                context: ErrorContext::new("place_order", "api"),
            })?;

        let mut payload = json!({
            "variety": variety,
            "exchange": exchange,
            "trading_symbol": trading_symbol,
            "transaction_type": transaction_type,
            "product": product,
            "order_type": order_type,
            "quantity": quantity
        });

        if let Some(p) = price {
            payload["price"] = json!(p);
        }

        if let Some(tp) = trigger_price {
            payload["trigger_price"] = json!(tp);
        }

        let response = self.client
            .post(&format!("{}/orders/regular", self.credentials.base_url))
            .header("Authorization", format!("token {}:{}", self.credentials.api_key, access_token))
            .json(&payload)
            .send()
            .await?;

        if !response.status().is_success() {
            crate::trading_error!(crate::logger::LogCategory::Orders, "❌ Failed to place order: {}", response.status());
            return Err(TradingError::ApiError {
                message: "Failed to place order".to_string(),
                code: response.status().to_string(),
                context: ErrorContext::new("place_order", "api"),
            });
        }

        let response_data: serde_json::Value = response.json().await?;
        let order_id = response_data["data"]["order_id"]
            .as_str()
            .ok_or_else(|| TradingError::ApiError {
                message: "No order ID in response".to_string(),
                code: "NO_ORDER_ID".to_string(),
                context: ErrorContext::new("place_order", "api"),
            })?;

        crate::trading_info!(crate::logger::LogCategory::Orders, "✅ Order placed successfully with ID: {}", order_id);
        Ok(order_id.to_string())
    }

    /// Get orders
    pub async fn get_orders(&self) -> TradingResult<Vec<Order>> {
        let access_token = self.credentials.access_token
            .as_ref()
            .ok_or(TradingError::AuthError {
                message: "Access token not found. Please authenticate first.".to_string(),
                context: ErrorContext::new("get_quotes", "api"),
            })?;

        let response = self.client
            .get(&format!("{}/orders", self.credentials.base_url))
            .header("Authorization", format!("token {}:{}", self.credentials.api_key, access_token))
            .send()
            .await?;

        if !response.status().is_success() {
            return Err(TradingError::ApiError {
                message: "Failed to get orders".to_string(),
                code: response.status().to_string(),
                context: ErrorContext::new("get_orders", "api"),
            });
        }

        let orders: Vec<Order> = response.json().await?;
        Ok(orders)
    }

    /// Get positions
    pub async fn get_positions(&self) -> TradingResult<Vec<Position>> {
        let access_token = self.credentials.access_token
            .as_ref()
            .ok_or(TradingError::AuthError {
                message: "Access token not found. Please authenticate first.".to_string(),
                context: ErrorContext::new("get_quotes", "api"),
            })?;

        let response = self.client
            .get(&format!("{}/portfolio/positions", self.credentials.base_url))
            .header("Authorization", format!("token {}:{}", self.credentials.api_key, access_token))
            .send()
            .await?;

        if !response.status().is_success() {
            return Err(TradingError::ApiError {
                message: "Failed to get positions".to_string(),
                code: response.status().to_string(),
                context: ErrorContext::new("get_positions", "api"),
            });
        }

        let response_data: serde_json::Value = response.json().await?;
        let positions: Vec<Position> = serde_json::from_value(response_data["data"]["day"].clone())?;
        Ok(positions)
    }

    /// Get instruments
    pub async fn get_instruments(&self, exchange: &str) -> TradingResult<Vec<Instrument>> {
        let response = self.client
            .get(&format!("{}/instruments/{}", self.credentials.base_url, exchange))
            .send()
            .await?;

        if !response.status().is_success() {
            return Err(TradingError::ApiError {
                message: "Failed to get instruments".to_string(),
                code: response.status().to_string(),
                context: ErrorContext::new("get_instruments", "api"),
            });
        }

        let instruments: Vec<Instrument> = response.json().await?;
        Ok(instruments)
    }

    /// Cancel order
    pub async fn cancel_order(&self, order_id: &str, variety: &str) -> TradingResult<()> {
        let access_token = self.credentials.access_token
            .as_ref()
            .ok_or(TradingError::AuthError {
                message: "Access token not found. Please authenticate first.".to_string(),
                context: ErrorContext::new("get_quotes", "api"),
            })?;

        let payload = json!({
            "order_id": order_id,
            "variety": variety
        });

        let response = self.client
            .delete(&format!("{}/orders/regular/{}", self.credentials.base_url, order_id))
            .header("Authorization", format!("token {}:{}", self.credentials.api_key, access_token))
            .json(&payload)
            .send()
            .await?;

        if !response.status().is_success() {
            return Err(TradingError::ApiError {
                message: "Failed to cancel order".to_string(),
                code: response.status().to_string(),
                context: ErrorContext::new("cancel_order", "api"),
            });
        }

        Ok(())
    }
}
