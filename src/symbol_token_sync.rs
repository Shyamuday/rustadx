use anyhow::Result;
use crate::logger::LogCategory;
use crate::core_utils::TradableToken; // Use centralized token structure
use std::collections::HashMap;
use std::fs::File;
use rayon::prelude::*;
use std::io::Write;
use serde_json;

/// Symbol-Token synchronization system that ensures consistency between
/// trading symbols and their corresponding instrument tokens
pub struct SymbolTokenSync {
    token_to_symbol: HashMap<u64, String>,
    symbol_to_token: HashMap<String, u64>,
    file_path: String,
}

#[derive(Debug, Clone)]
pub struct SyncValidationResult {
    pub is_valid: bool,
    pub total_tokens: usize,
    pub valid_mappings: usize,
    pub missing_symbols: Vec<u64>,
    pub missing_tokens: Vec<String>,
    pub duplicate_symbols: Vec<String>,
    pub duplicate_tokens: Vec<u64>,
    pub invalid_mappings: Vec<(u64, String)>,
}

impl SymbolTokenSync {
    /// Create a new symbol-token synchronization system
    pub fn new(file_path: &str) -> Self {
        Self {
            token_to_symbol: HashMap::new(),
            symbol_to_token: HashMap::new(),
            file_path: file_path.to_string(),
        }
    }

    /// Load and build the symbol-token mapping from tradable tokens
    pub async fn load_from_tokens(&mut self, tokens: &[TradableToken]) -> Result<()> {
        crate::trading_info!(LogCategory::Data, "🔄 Building symbol-token synchronization mapping from {} tokens", tokens.len());
        
        self.token_to_symbol.clear();
        self.symbol_to_token.clear();
        
        let mut duplicate_symbols = Vec::new();
        let mut duplicate_tokens = Vec::new();
        
        for token in tokens {
            let token_id = token.token as u64;
            let symbol = token.symbol.clone();
            
            // Check for duplicate tokens
            if self.token_to_symbol.contains_key(&token_id) {
                duplicate_tokens.push(token_id);
                crate::trading_warn!(LogCategory::Data, "⚠️ Duplicate token ID found: {}", token_id);
                continue;
            }
            
            // Check for duplicate symbols
            if self.symbol_to_token.contains_key(&symbol) {
                duplicate_symbols.push(symbol.clone());
                crate::trading_warn!(LogCategory::Data, "⚠️ Duplicate symbol found: {}", symbol);
                continue;
            }
            
            // Add the mapping
            self.token_to_symbol.insert(token_id, symbol.clone());
            self.symbol_to_token.insert(symbol, token_id);
        }
        
        if !duplicate_tokens.is_empty() {
            crate::trading_error!(LogCategory::Data, "❌ Found {} duplicate token IDs: {:?}", duplicate_tokens.len(), duplicate_tokens);
        }
        
        if !duplicate_symbols.is_empty() {
            crate::trading_error!(LogCategory::Data, "❌ Found {} duplicate symbols: {:?}", duplicate_symbols.len(), duplicate_symbols);
        }
        
        crate::trading_info!(LogCategory::Data, "✅ Symbol-token sync mapping built: {} valid mappings", self.token_to_symbol.len());
        Ok(())
    }

    /// Validate the current symbol-token mapping
    pub fn validate_mapping(&self) -> SyncValidationResult {
        let total_tokens = self.token_to_symbol.len();
        let mut valid_mappings = 0;
        let mut missing_symbols = Vec::new();
        let mut missing_tokens = Vec::new();
        let mut duplicate_symbols = Vec::new();
        let mut duplicate_tokens = Vec::new();
        let mut invalid_mappings = Vec::new();
        
        // 🚀 PARALLEL: Check token-to-symbol consistency
        let parallel_results: Vec<_> = self.token_to_symbol.par_iter().map(|(token_id, symbol)| {
            if let Some(mapped_token) = self.symbol_to_token.get(symbol) {
                if *mapped_token == *token_id {
                    (1, None, None) // valid, invalid, missing
                } else {
                    (0, Some((*token_id, symbol.clone())), None)
                }
            } else {
                (0, None, Some(symbol.clone()))
            }
        }).collect();
        
        // Process results sequentially to avoid complex parallel reduction
        for (valid, invalid, missing) in parallel_results {
            valid_mappings += valid;
            if let Some(inv) = invalid { invalid_mappings.push(inv); }
            if let Some(miss) = missing { missing_tokens.push(miss); }
        }
        
        // Check symbol-to-token consistency
        for (symbol, token_id) in &self.symbol_to_token {
            if let Some(mapped_symbol) = self.token_to_symbol.get(token_id) {
                if mapped_symbol != symbol {
                    invalid_mappings.push((*token_id, symbol.clone()));
                }
            } else {
                missing_symbols.push(*token_id);
            }
        }
        
        // Check for duplicates
        let mut seen_symbols = std::collections::HashSet::new();
        for symbol in self.symbol_to_token.keys() {
            if !seen_symbols.insert(symbol) {
                duplicate_symbols.push(symbol.clone());
            }
        }
        
        let mut seen_tokens = std::collections::HashSet::new();
        for token in self.token_to_symbol.keys() {
            if !seen_tokens.insert(token) {
                duplicate_tokens.push(*token);
            }
        }
        
        let is_valid = missing_symbols.is_empty() && 
                      missing_tokens.is_empty() && 
                      duplicate_symbols.is_empty() && 
                      duplicate_tokens.is_empty() && 
                      invalid_mappings.is_empty();
        
        SyncValidationResult {
            is_valid,
            total_tokens,
            valid_mappings,
            missing_symbols,
            missing_tokens,
            duplicate_symbols,
            duplicate_tokens,
            invalid_mappings,
        }
    }

    /// Get symbol for a token
    pub fn get_symbol(&self, token: u64) -> Option<&String> {
        self.token_to_symbol.get(&token)
    }

    /// Get token for a symbol
    pub fn get_token(&self, symbol: &str) -> Option<&u64> {
        self.symbol_to_token.get(symbol)
    }

    /// Get all token-to-symbol mappings
    pub fn get_token_to_symbol_mapping(&self) -> &HashMap<u64, String> {
        &self.token_to_symbol
    }

    /// Get all symbol-to-token mappings
    pub fn get_symbol_to_token_mapping(&self) -> &HashMap<String, u64> {
        &self.symbol_to_token
    }

    /// Get all tokens
    pub fn get_all_tokens(&self) -> Vec<u64> {
        self.token_to_symbol.keys().cloned().collect()
    }

    /// Get all symbols
    pub fn get_all_symbols(&self) -> Vec<String> {
        self.symbol_to_token.keys().cloned().collect()
    }

    /// Get token count
    pub fn get_token_count(&self) -> usize {
        self.token_to_symbol.len()
    }

    /// Check if a token exists
    pub fn has_token(&self, token: u64) -> bool {
        self.token_to_symbol.contains_key(&token)
    }

    /// Check if a symbol exists
    pub fn has_symbol(&self, symbol: &str) -> bool {
        self.symbol_to_token.contains_key(symbol)
    }

    /// Add or update a token-symbol mapping
    pub fn add_mapping(&mut self, token: u64, symbol: String) -> Result<()> {
        // Remove old mappings if they exist
        if let Some(old_symbol) = self.token_to_symbol.insert(token, symbol.clone()) {
            self.symbol_to_token.remove(&old_symbol);
        }
        
        if let Some(old_token) = self.symbol_to_token.insert(symbol.clone(), token) {
            self.token_to_symbol.remove(&old_token);
        }
        
        crate::trading_info!(LogCategory::Data, "✅ Added/updated mapping: {} -> {}", token, symbol);
        Ok(())
    }

    /// Remove a token-symbol mapping
    pub fn remove_mapping(&mut self, token: u64) -> Result<()> {
        if let Some(symbol) = self.token_to_symbol.remove(&token) {
            self.symbol_to_token.remove(&symbol);
            crate::trading_info!(LogCategory::Data, "✅ Removed mapping: {} -> {}", token, symbol);
        }
        Ok(())
    }

    /// Save the current mapping to file
    pub async fn save_mapping(&self) -> Result<()> {
        let mapping_data = serde_json::to_string_pretty(&self.token_to_symbol)?;
        let mut file = File::create(&self.file_path)?;
        file.write_all(mapping_data.as_bytes())?;
        crate::trading_info!(LogCategory::Data, "✅ Symbol-token mapping saved to {}", self.file_path);
        Ok(())
    }

    /// Load mapping from file
    pub async fn load_mapping(&mut self) -> Result<()> {
        if !std::path::Path::new(&self.file_path).exists() {
            crate::trading_info!(LogCategory::Data, "📁 Mapping file {} does not exist, starting with empty mapping", self.file_path);
            return Ok(());
        }
        
        let file = File::open(&self.file_path)?;
        let token_to_symbol: HashMap<u64, String> = serde_json::from_reader(file)?;
        
        self.token_to_symbol = token_to_symbol.clone();
        self.symbol_to_token.clear();
        
        // Build reverse mapping
        for (token, symbol) in &self.token_to_symbol {
            self.symbol_to_token.insert(symbol.clone(), *token);
        }
        
        crate::trading_info!(LogCategory::Data, "✅ Symbol-token mapping loaded from {}: {} mappings", self.file_path, self.token_to_symbol.len());
        Ok(())
    }

    /// Auto-fix common synchronization issues
    pub async fn auto_fix_issues(&mut self, tokens: &[TradableToken]) -> Result<()> {
        crate::trading_info!(LogCategory::Data, "🔧 Starting auto-fix for symbol-token synchronization issues");
        
        let validation = self.validate_mapping();
        
        if validation.is_valid {
            crate::trading_info!(LogCategory::Data, "✅ No synchronization issues found");
            return Ok(());
        }
        
        crate::trading_warn!(LogCategory::Data, "⚠️ Found synchronization issues:");
        crate::trading_warn!(LogCategory::Data, "  - Missing symbols: {}", validation.missing_symbols.len());
        crate::trading_warn!(LogCategory::Data, "  - Missing tokens: {}", validation.missing_tokens.len());
        crate::trading_warn!(LogCategory::Data, "  - Duplicate symbols: {}", validation.duplicate_symbols.len());
        crate::trading_warn!(LogCategory::Data, "  - Duplicate tokens: {}", validation.duplicate_tokens.len());
        crate::trading_warn!(LogCategory::Data, "  - Invalid mappings: {}", validation.invalid_mappings.len());
        
        // Rebuild mapping from tokens to fix issues
        self.load_from_tokens(tokens).await?;
        
        // Validate again
        let new_validation = self.validate_mapping();
        if new_validation.is_valid {
            crate::trading_info!(LogCategory::Data, "✅ Auto-fix completed successfully");
            self.save_mapping().await?;
        } else {
            crate::trading_error!(LogCategory::Data, "❌ Auto-fix failed, manual intervention required");
        }
        
        Ok(())
    }

    /// Print synchronization status
    pub fn print_status(&self) {
        let validation = self.validate_mapping();
        
        crate::trading_info!(LogCategory::Data, "📊 Symbol-Token Synchronization Status:");
        crate::trading_info!(LogCategory::Data, "  - Total tokens: {}", validation.total_tokens);
        crate::trading_info!(LogCategory::Data, "  - Valid mappings: {}", validation.valid_mappings);
        crate::trading_info!(LogCategory::Data, "  - Status: {}", if validation.is_valid { "✅ VALID" } else { "❌ INVALID" });
        
        if !validation.is_valid {
            crate::trading_warn!(LogCategory::Data, "  - Missing symbols: {:?}", validation.missing_symbols);
            crate::trading_warn!(LogCategory::Data, "  - Missing tokens: {:?}", validation.missing_tokens);
            crate::trading_warn!(LogCategory::Data, "  - Duplicate symbols: {:?}", validation.duplicate_symbols);
            crate::trading_warn!(LogCategory::Data, "  - Duplicate tokens: {:?}", validation.duplicate_tokens);
            crate::trading_warn!(LogCategory::Data, "  - Invalid mappings: {:?}", validation.invalid_mappings);
        }
    }

    /// Get statistics about the mapping
    pub fn get_statistics(&self) -> HashMap<String, usize> {
        let mut stats = HashMap::new();
        stats.insert("total_tokens".to_string(), self.token_to_symbol.len());
        stats.insert("total_symbols".to_string(), self.symbol_to_token.len());
        
        let validation = self.validate_mapping();
        stats.insert("valid_mappings".to_string(), validation.valid_mappings);
        stats.insert("missing_symbols".to_string(), validation.missing_symbols.len());
        stats.insert("missing_tokens".to_string(), validation.missing_tokens.len());
        stats.insert("duplicate_symbols".to_string(), validation.duplicate_symbols.len());
        stats.insert("duplicate_tokens".to_string(), validation.duplicate_tokens.len());
        stats.insert("invalid_mappings".to_string(), validation.invalid_mappings.len());
        
        stats
    }
}

// Global symbol-token synchronization manager
lazy_static::lazy_static! {
    pub static ref GLOBAL_SYMBOL_TOKEN_SYNC: std::sync::Mutex<SymbolTokenSync> = 
        std::sync::Mutex::new(SymbolTokenSync::new("symbol_token_mapping.json"));
}

/// Convenience functions for global symbol-token sync
pub async fn ensure_symbol_token_sync(tokens: &[TradableToken]) -> Result<()> {
    let mut sync = GLOBAL_SYMBOL_TOKEN_SYNC.lock().unwrap();
    sync.load_from_tokens(tokens).await?;
    sync.auto_fix_issues(tokens).await?;
    Ok(())
}

pub fn get_symbol_for_token(token: u64) -> Option<String> {
    let sync = GLOBAL_SYMBOL_TOKEN_SYNC.lock().unwrap();
    sync.get_symbol(token).cloned()
}

pub fn get_token_for_symbol(symbol: &str) -> Option<u64> {
    let sync = GLOBAL_SYMBOL_TOKEN_SYNC.lock().unwrap();
    sync.get_token(symbol).cloned()
}

pub fn get_token_to_symbol_mapping() -> HashMap<u64, String> {
    let sync = GLOBAL_SYMBOL_TOKEN_SYNC.lock().unwrap();
    sync.get_token_to_symbol_mapping().clone()
}

pub fn get_symbol_to_token_mapping() -> HashMap<String, u64> {
    let sync = GLOBAL_SYMBOL_TOKEN_SYNC.lock().unwrap();
    sync.get_symbol_to_token_mapping().clone()
}

pub fn validate_symbol_token_sync() -> SyncValidationResult {
    let sync = GLOBAL_SYMBOL_TOKEN_SYNC.lock().unwrap();
    sync.validate_mapping()
}

pub fn print_symbol_token_sync_status() {
    let sync = GLOBAL_SYMBOL_TOKEN_SYNC.lock().unwrap();
    sync.print_status();
}

/// Check symbol-token synchronization status (CLI command)
pub async fn check_symbol_token_sync_status() -> Result<()> {
    use crate::token_manager::{ensure_tokens_loaded, get_token_count};
    
    crate::trading_info!(LogCategory::Data, "📊 Checking Symbol-Token Synchronization Status");
    
    // Ensure tokens are loaded first
    ensure_tokens_loaded().await?;
    let token_count = get_token_count().await?;
    crate::trading_info!(LogCategory::Data, "✅ {} tokens loaded for synchronization check", token_count);
    
    // Get the synchronized mapping
    let token_to_symbol = get_token_to_symbol_mapping();
    crate::trading_info!(LogCategory::Data, "📊 Token-to-Symbol Mapping: {} entries", token_to_symbol.len());
    
    // Validate synchronization
    let validation = validate_symbol_token_sync();
    
    println!("\n🔗 SYMBOL-TOKEN SYNCHRONIZATION STATUS");
    println!("=====================================");
    println!("📊 Total Tokens: {}", validation.total_tokens);
    println!("✅ Valid Mappings: {}", validation.valid_mappings);
    println!("📈 Synchronization Status: {}", if validation.is_valid { "✅ VALID" } else { "❌ INVALID" });
    
    if !validation.is_valid {
        println!("\n⚠️  SYNCHRONIZATION ISSUES DETECTED:");
        if !validation.missing_symbols.is_empty() {
            println!("   - Missing Symbols: {} tokens", validation.missing_symbols.len());
            println!("     Tokens: {:?}", validation.missing_symbols);
        }
        if !validation.missing_tokens.is_empty() {
            println!("   - Missing Tokens: {} symbols", validation.missing_tokens.len());
            println!("     Symbols: {:?}", validation.missing_tokens);
        }
        if !validation.duplicate_symbols.is_empty() {
            println!("   - Duplicate Symbols: {}", validation.duplicate_symbols.len());
            println!("     Symbols: {:?}", validation.duplicate_symbols);
        }
        if !validation.duplicate_tokens.is_empty() {
            println!("   - Duplicate Tokens: {}", validation.duplicate_tokens.len());
            println!("     Tokens: {:?}", validation.duplicate_tokens);
        }
        if !validation.invalid_mappings.is_empty() {
            println!("   - Invalid Mappings: {}", validation.invalid_mappings.len());
            for (token, symbol) in &validation.invalid_mappings {
                println!("     {} -> {}", token, symbol);
            }
        }
    } else {
        println!("\n✅ All symbol-token mappings are valid and synchronized!");
    }
    
    // Show sample mappings
    println!("\n📋 SAMPLE MAPPINGS:");
    let mut _count = 0;
    for (token, symbol) in token_to_symbol.iter().take(10) {
        println!("   {} -> {}", token, symbol);
        _count += 1;
    }
    if token_to_symbol.len() > 10 {
        println!("   ... and {} more mappings", token_to_symbol.len() - 10);
    }
    
    println!("\n📈 SUMMARY:");
    println!("===========");
    println!("• Synchronization Status: {}", if validation.is_valid { "✅ VALID" } else { "❌ INVALID" });
    println!("• Total Mappings: {}", validation.total_tokens);
    println!("• Valid Mappings: {}", validation.valid_mappings);
    if validation.is_valid {
        println!("• All symbol-token pairs are properly synchronized");
    } else {
        println!("• {} issues need to be resolved", 
                 validation.missing_symbols.len() + 
                 validation.missing_tokens.len() + 
                 validation.duplicate_symbols.len() + 
                 validation.duplicate_tokens.len() + 
                 validation.invalid_mappings.len());
    }
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_symbol_token_sync() {
        let mut sync = SymbolTokenSync::new("test_mapping.json");
        
        let tokens = vec![
            TradableToken { symbol: "RELIANCE".to_string(), token: 1003009, price: 2500.0, name: "Reliance Industries".to_string() },
            TradableToken { symbol: "TCS".to_string(), token: 1003001, price: 3500.0, name: "Tata Consultancy Services".to_string() },
        ];
        
        sync.load_from_tokens(&tokens).await.unwrap();
        
        assert_eq!(sync.get_token_count(), 2);
        assert_eq!(sync.get_symbol(1003009), Some(&"RELIANCE".to_string()));
        assert_eq!(sync.get_token("TCS"), Some(&1003001));
        
        let validation = sync.validate_mapping();
        assert!(validation.is_valid);
    }

    #[tokio::test]
    async fn test_duplicate_detection() {
        let mut sync = SymbolTokenSync::new("test_mapping.json");
        
        let tokens = vec![
            TradableToken { symbol: "RELIANCE".to_string(), token: 1003009, price: 2500.0, name: "Reliance Industries".to_string() },
            TradableToken { symbol: "RELIANCE".to_string(), token: 1003010, price: 2500.0, name: "Reliance Industries".to_string() }, // Duplicate symbol
        ];
        
        sync.load_from_tokens(&tokens).await.unwrap();
        
        let validation = sync.validate_mapping();
        assert!(!validation.is_valid);
        assert!(!validation.duplicate_symbols.is_empty());
    }
}
