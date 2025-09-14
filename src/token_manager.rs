use anyhow::Result;
use crate::logger::LogCategory;
use rayon::prelude::*;
// TokenLoader removed - using symbol_token_sync directly
use crate::core_utils::TradableToken; // Use centralized token structure
use crate::symbol_token_sync::{ensure_symbol_token_sync, get_token_to_symbol_mapping, validate_symbol_token_sync, print_symbol_token_sync_status};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

/// Centralized token management system that uses symbol_token_sync as the single source of truth
/// for all token-symbol mapping operations
pub struct TokenManager {
    tokens: Arc<RwLock<Vec<TradableToken>>>,
    is_loaded: Arc<RwLock<bool>>,
    file_path: String,
}

impl TokenManager {
    /// Create a new TokenManager instance
    pub fn new(file_path: &str) -> Self {
        Self {
            tokens: Arc::new(RwLock::new(Vec::new())),
            is_loaded: Arc::new(RwLock::new(false)),
            file_path: file_path.to_string(),
        }
    }

    /// Load tokens from file - this is the single source of truth for token loading
    pub async fn load_tokens(&self) -> Result<()> {
        let mut tokens = self.tokens.write().await;
        let mut loaded = self.is_loaded.write().await;
        
        if *loaded {
            crate::trading_info!(LogCategory::Data, "🔄 Tokens already loaded, skipping reload");
            return Ok(());
        }

        crate::trading_info!(LogCategory::Data, "📂 Loading tokens from {}", self.file_path);
        
        // Load tokens directly using serde_json (removing TokenLoader dependency)
        let file_content = std::fs::read_to_string(&self.file_path)?;
        let loaded_tokens: Vec<TradableToken> = serde_json::from_str(&file_content)?;
        *tokens = loaded_tokens.clone();
        *loaded = true;
        
        // Ensure symbol-token synchronization using the single system
        let tokens_for_sync = loaded_tokens;
        crate::trading_info!(LogCategory::Data, "🔄 Ensuring symbol-token synchronization for {} tokens", tokens_for_sync.len());
        ensure_symbol_token_sync(&tokens_for_sync).await?;
        
        // Validate synchronization
        let sync_validation = validate_symbol_token_sync();
        if !sync_validation.is_valid {
            crate::trading_warn!(LogCategory::Data, "⚠️ Symbol-token synchronization issues detected");
            print_symbol_token_sync_status();
        } else {
            crate::trading_info!(LogCategory::Data, "✅ Symbol-token synchronization validated");
        }
        
        crate::trading_info!(LogCategory::Data, "✅ Tokens loaded successfully - {} tokens available", tokens.len());
        Ok(())
    }

    /// Ensure tokens are loaded before any operation
    pub async fn ensure_tokens_loaded(&self) -> Result<()> {
        let is_loaded = *self.is_loaded.read().await;
        if !is_loaded {
            self.load_tokens().await?;
        }
        Ok(())
    }

    /// Get all tokens - automatically loads if not already loaded
    pub async fn get_all_tokens(&self) -> Result<Vec<TradableToken>> {
        self.ensure_tokens_loaded().await?;
        let tokens = self.tokens.read().await;
        Ok(tokens.clone())
    }

    /// Get token count - automatically loads if not already loaded
    pub async fn get_token_count(&self) -> Result<usize> {
        self.ensure_tokens_loaded().await?;
        let tokens = self.tokens.read().await;
        Ok(tokens.len())
    }

    /// Get token mapping (token_id -> symbol) - automatically loads if not already loaded
    pub async fn get_token_mapping(&self) -> Result<HashMap<u64, String>> {
        self.ensure_tokens_loaded().await?;
        // Use the synchronized mapping instead of the loader's mapping
        Ok(get_token_to_symbol_mapping())
    }

    /// 🚀 PARALLEL: Get tokens by price range - automatically loads if not already loaded
    pub async fn get_tokens_by_price_range(&self, min_price: f64, max_price: f64) -> Result<Vec<TradableToken>> {
        self.ensure_tokens_loaded().await?;
        let tokens = self.tokens.read().await;
        
        // 🚀 Use parallel iterator for filtering large token lists
        Ok(tokens.par_iter()
            .filter(|token| token.price >= min_price && token.price <= max_price)
            .cloned()
            .collect())
    }

    /// Get token by ID - automatically loads if not already loaded
    pub async fn get_token_by_id(&self, token_id: u32) -> Result<Option<TradableToken>> {
        self.ensure_tokens_loaded().await?;
        let tokens = self.tokens.read().await;
        Ok(tokens.iter().find(|t| t.token == token_id).cloned())
    }

    /// Get all token IDs as Vec<u64> - automatically loads if not already loaded
    pub async fn get_all_token_ids(&self) -> Result<Vec<u64>> {
        self.ensure_tokens_loaded().await?;
        let tokens = self.tokens.read().await;
        Ok(tokens.iter().map(|t| t.token as u64).collect())
    }

    /// Print token summary - automatically loads if not already loaded
    pub async fn print_summary(&self) -> Result<()> {
        self.ensure_tokens_loaded().await?;
        let tokens = self.tokens.read().await;
        // Print token summary using direct access
        let min_price = tokens.iter().map(|t| t.price).fold(f64::INFINITY, f64::min);
        let max_price = tokens.iter().map(|t| t.price).fold(0.0, f64::max);
        crate::trading_info!(LogCategory::Data, "📊 Token Summary: {} tokens, price range: {:.2} - {:.2}", 
            tokens.len(), min_price, max_price);
        Ok(())
    }

    /// Check if tokens are loaded
    pub async fn is_loaded(&self) -> bool {
        *self.is_loaded.read().await
    }

    /// Force reload tokens (useful for development/testing)
    pub async fn force_reload(&self) -> Result<()> {
        let mut loaded = self.is_loaded.write().await;
        *loaded = false;
        drop(loaded);
        self.load_tokens().await
    }

    /// Get price range - automatically loads if not already loaded
    pub async fn get_price_range(&self) -> Result<(f64, f64)> {
        self.ensure_tokens_loaded().await?;
        let tokens = self.tokens.read().await;
        // Calculate price range from tokens
        if tokens.is_empty() {
            Ok((0.0, 0.0))
        } else {
            let min_price = tokens.iter().map(|t| t.price).fold(f64::INFINITY, f64::min);
            let max_price = tokens.iter().map(|t| t.price).fold(0.0, f64::max);
            Ok((min_price, max_price))
        }
    }

    /// Validate that tokens are loaded and not empty
    pub async fn validate_tokens_loaded(&self) -> Result<()> {
        self.ensure_tokens_loaded().await?;
        let count = self.get_token_count().await?;
        
        if count == 0 {
            return Err(anyhow::anyhow!("No tokens loaded from {}", self.file_path));
        }
        
        crate::trading_info!(LogCategory::Data, "✅ Token validation passed - {} tokens loaded", count);
        Ok(())
    }
}

// Global token manager instance - this ensures tokens are loaded once and shared across the application
lazy_static::lazy_static! {
    pub static ref GLOBAL_TOKEN_MANAGER: TokenManager = TokenManager::new("tradable_tokens.json");
}

/// Convenience functions for global token manager
pub async fn get_all_tokens() -> Result<Vec<TradableToken>> {
    GLOBAL_TOKEN_MANAGER.get_all_tokens().await
}

pub async fn get_token_count() -> Result<usize> {
    GLOBAL_TOKEN_MANAGER.get_token_count().await
}

pub async fn get_token_mapping() -> Result<HashMap<u64, String>> {
    GLOBAL_TOKEN_MANAGER.get_token_mapping().await
}

pub async fn get_all_token_ids() -> Result<Vec<u64>> {
    GLOBAL_TOKEN_MANAGER.get_all_token_ids().await
}

pub async fn ensure_tokens_loaded() -> Result<()> {
    GLOBAL_TOKEN_MANAGER.ensure_tokens_loaded().await
}

pub async fn validate_tokens_loaded() -> Result<()> {
    GLOBAL_TOKEN_MANAGER.validate_tokens_loaded().await
}

pub async fn print_token_summary() -> Result<()> {
    GLOBAL_TOKEN_MANAGER.print_summary().await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_token_manager_loading() {
        let manager = TokenManager::new("tradable_tokens.json");
        
        // First call should load tokens
        let count = manager.get_token_count().await.unwrap();
        assert!(count > 0);
        
        // Second call should use cached tokens
        let count2 = manager.get_token_count().await.unwrap();
        assert_eq!(count, count2);
        
        // Should be loaded
        assert!(manager.is_loaded().await);
    }

    #[tokio::test]
    async fn test_global_token_manager() {
        let count = get_token_count().await.unwrap();
        assert!(count > 0);
        
        let tokens = get_all_tokens().await.unwrap();
        assert_eq!(tokens.len(), count);
    }
}
