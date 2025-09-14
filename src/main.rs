mod credentials;
mod error;
mod enhanced_error;
mod models;
mod auth;
mod api;
mod events;
mod risk_manager;
mod websocket;
mod browser_login;
mod data_manager;
mod rate_limiter;
mod simple_adx_strategy;
// mod token_loader; // Moved to unused/ - functionality consolidated into symbol_token_sync
mod token_manager;
// Backtest system moved to standalone_backtest/
// mod backtest_fix_test; // Moved to unused/
// mod minimal_backtest; // Moved to unused/
mod dynamic_risk_manager;
// mod dynamic_backtest_runner; // Moved to unused/
// mod timezone_utils; // Moved to unused/
mod flexible_strategy;
mod professional_strategy;
// mod timestamp_utils; // Moved to unused/
mod websocket_manager;
mod market_validator;
mod live_data_processor;
mod data_downloader;
mod order_manager;
mod dynamic_order_manager;
mod simple_enhanced_engine_v2;
mod cli;
mod process_manager;
mod binary_parser;
mod websocket_test;
mod logger;

// New modular data management components
mod data_models;
// mod market_calendar; // Moved to unused/
mod market_utils;
// mod data_storage; // Moved to unused/
mod data_persistence;
mod data_statistics;
mod candle_operations;
// mod candle_aggregator; // Moved to unused/
mod gap_analyzer;
mod hourly_candle_builder;
mod symbol_token_sync;
mod core_utils;
mod alternative_strategies;
mod test_alternative_backtest;
mod backtest;
mod simple_backtest_demo;
mod standalone_demo;
mod comprehensive_backtest;
mod ml_strategy;

use anyhow::Result;
use tokio::time::{sleep, Duration};

use crate::token_manager::TokenManager;
use crate::credentials::load_trading_credentials;
use simple_enhanced_engine_v2::SimpleEnhancedEngineV2;
use cli::{CliCommand, parse_cli_args, requires_process_check};
use process_manager::ProcessManager;
use websocket_test::WebSocketTest;
use logger::{init_logging, LogCategory, TradingLogger};
use enhanced_error::{TradingError, ErrorContext, ErrorHandler, log_error_with_context};

/// Handle different CLI commands
async fn handle_command(command: CliCommand) -> Result<()> {
    match command {
        CliCommand::Logs => {
            crate::trading_info!(LogCategory::System, "📺 Starting Live Log Monitor");
            
            let running_processes = ProcessManager::find_running_processes_for_logs()?;
            
            if running_processes.is_empty() {
                crate::trading_error!(LogCategory::System, "❌ No running trading processes found");
                return Ok(());
            }
        
        // Get the first running process PID
        let first_process = &running_processes[0];
        let parts: Vec<&str> = first_process.split_whitespace().collect();
        if parts.len() > 1 {
            if let Ok(pid) = parts[1].parse::<u32>() {
                    ProcessManager::show_live_logs(pid)?;
                }
            }
            Ok(())
        }
        CliCommand::Backtest => {
            crate::trading_error!(LogCategory::System, "❌ Backtest functionality has been removed from main trading system. Use standalone backtest instead.");
            Ok(())
        }
        CliCommand::Test => {
            crate::trading_info!(LogCategory::System, "❌ Simple test backtest has been removed");
            crate::trading_info!(LogCategory::System, "💡 Use professional backtest instead");
            Ok(())
        }
        CliCommand::Flexible => {
            crate::trading_info!(LogCategory::System, "❌ Simple flexible backtest has been removed");
            crate::trading_info!(LogCategory::System, "💡 Use professional backtest instead");
            Ok(())
        }
        CliCommand::Professional => {
            crate::trading_info!(LogCategory::System, "❌ Simple professional backtest has been removed");
            crate::trading_info!(LogCategory::System, "💡 Use the main backtest engine directly");
            Ok(())
        }
        CliCommand::WebSocket => {
            crate::trading_info!(LogCategory::System, "🧪 Starting WebSocket Connection Test");
            WebSocketTest::run_websocket_test().await?;
            Ok(())
        }
        // TestBacktest and MinimalBacktest commands removed - moved to unused/
        CliCommand::Trading => {
            run_trading_system().await
        }
        CliCommand::BacktestDemo => {
            crate::simple_backtest_demo::run_simple_backtest_demo().await?;
            Ok(())
        }
        CliCommand::StandaloneDemo => {
            crate::standalone_demo::run_standalone_demo().await?;
            Ok(())
        }
        CliCommand::ComprehensiveBacktest => {
            crate::comprehensive_backtest::run_quick_comprehensive_test().await?;
            Ok(())
        }
        CliCommand::FullBacktest => {
            crate::comprehensive_backtest::run_full_comprehensive_backtest().await?;
            Ok(())
        }
        CliCommand::MLBacktest => {
            crate::comprehensive_backtest::run_ml_comprehensive_backtest(Some(50)).await?;
            Ok(())
        }
        CliCommand::AnalyzeData => {
            crate::comprehensive_backtest::analyze_ml_data_availability()?;
            Ok(())
        }
    }
}

/// Run the main trading system
async fn run_trading_system() -> Result<()> {
    crate::trading_info!(LogCategory::System, "🚀 Starting Zerodha Kite Trading System");
    
    // Load trading credentials from JSON file
    crate::trading_info!(LogCategory::Auth, "📋 Loading trading credentials");
    let credentials = load_trading_credentials("trading_credentials.json").await?;
    crate::trading_info!(LogCategory::Auth, "✅ Trading credentials loaded successfully");
    
    // Load tradable tokens from JSON file
    crate::trading_info!(LogCategory::Data, "📋 Loading tradable tokens");
    let token_manager = TokenManager::new("tradable_tokens.json");
    token_manager.load_tokens().await?;
    token_manager.print_summary().await?;
    crate::trading_info!(LogCategory::Data, "✅ Tradable tokens loaded successfully");
    
    // Initialize the complete trading system (Modular Version)
    crate::trading_info!(LogCategory::System, "🔧 Initializing modular trading system");
    let mut trading_system = SimpleEnhancedEngineV2::new(credentials);
    crate::trading_info!(LogCategory::System, "✅ Modular trading system initialized");
    
    // Note: Token loading is now handled internally by the modular system
    crate::trading_info!(LogCategory::Data, "✅ Trading tokens loaded into system");
    
    crate::trading_info!(LogCategory::System, "✅ Trading system initialized successfully");
    
    // Start the complete trading system with all 6 steps
    crate::trading_info!(LogCategory::Trading, "🚀 Starting trading system (this may take a few minutes for authentication and data download)");
    if let Err(e) = trading_system.start().await {
        let trading_error = TradingError::TradingError {
            message: format!("Failed to start trading system: {}", e),
            context: ErrorContext::new("start_trading_system", "main"),
        };
        log_error_with_context(&trading_error);
        return Err(anyhow::Error::from(e));
    }
    
    crate::trading_info!(LogCategory::Trading, "✅ Trading system started successfully");
    
    // Keep the system running
    loop {
        sleep(Duration::from_secs(1)).await;
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize advanced logging system
    let _logger = init_logging()?;
    
    // Clean up old log files (older than 30 days)
    if let Err(e) = TradingLogger::cleanup_old_logs(30) {
        crate::trading_warn!(LogCategory::System, "Failed to cleanup old logs: {}", e);
    }
    
    crate::trading_info!(LogCategory::System, "🚀 Starting Zerodha Kite Trading System with Enhanced Logging");
    
    // Parse CLI arguments
    let command = parse_cli_args();
    
    crate::trading_info!(LogCategory::System, "CLI command parsed: {:?}", command);
    
    // Check for running processes if required
    if requires_process_check(&command) {
        if let Err(e) = ProcessManager::check_running_processes() {
            let trading_error = TradingError::SystemError {
                message: format!("Process check failed: {}", e),
                context: ErrorContext::new("process_check", "main"),
            };
            log_error_with_context(&trading_error);
            return Err(e);
        }
    }
    
    // Handle the command with error recovery
    let error_handler = ErrorHandler::new();
    
    match handle_command(command).await {
        Ok(()) => {
            crate::trading_info!(LogCategory::System, "✅ Application completed successfully");
            Ok(())
        }
        Err(e) => {
            let trading_error = TradingError::SystemError {
                message: format!("Application error: {}", e),
                context: ErrorContext::new("main_execution", "main"),
            };
            log_error_with_context(&trading_error);
            
            let recovery_strategy = error_handler.handle_error(&trading_error);
            crate::trading_warn!(LogCategory::System, "Error occurred, attempting recovery: {:?}", recovery_strategy);
            
            Err(e)
        }
    }
}