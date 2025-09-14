use std::env;
use crate::logger::LogCategory;

/// CLI command types supported by the application
#[derive(Debug, PartialEq)]
pub enum CliCommand {
    /// Run the main trading system
    Trading,
    /// Show live logs
    Logs,
    /// Run backtest with Simple ADX strategy
    Backtest,
    /// Run test strategy backtest
    Test,
    /// Run flexible strategy backtest
    Flexible,
    /// Run professional strategy backtest
    Professional,
    /// Run WebSocket test
    WebSocket,
    /// Run Alternative Strategies Backtest Demo
    BacktestDemo,
    /// Run Standalone Alternative Strategies Demo
    StandaloneDemo,
    /// Run Comprehensive Backtest on Multiple Tokens
    ComprehensiveBacktest,
    /// Run Full Comprehensive Backtest on All Tokens
    FullBacktest,
    /// Run ML-Based Comprehensive Backtest
    MLBacktest,
    /// Analyze Data Availability for ML
    AnalyzeData,
    // TestBacktest and MinimalBacktest removed - duplicates moved to unused/
}

/// Parse command line arguments and return the command to execute
pub fn parse_cli_args() -> CliCommand {
    let args: Vec<String> = env::args().collect();
    
    if args.len() > 1 {
        match args[1].as_str() {
            "logs" => CliCommand::Logs,
            "backtest" => CliCommand::Backtest,
            "test" => CliCommand::Test,
            "flexible" => CliCommand::Flexible,
            "professional" => CliCommand::Professional,
            "websocket" => CliCommand::WebSocket,
            "backtest-demo" => CliCommand::BacktestDemo,
            "standalone-demo" => CliCommand::StandaloneDemo,
            "comprehensive-backtest" => CliCommand::ComprehensiveBacktest,
            "full-backtest" => CliCommand::FullBacktest,
            "ml-backtest" => CliCommand::MLBacktest,
            "analyze-data" => CliCommand::AnalyzeData,
            // "test-backtest" and "minimal-backtest" commands removed - moved to unused/
            _ => {
                crate::trading_warn!(LogCategory::System, "Unknown command provided: {}, defaulting to trading", args[1]);
                CliCommand::Trading
            }
        }
    } else {
        CliCommand::Trading
    }
}

/// Check if the command requires process checking
pub fn requires_process_check(command: &CliCommand) -> bool {
    match command {
        CliCommand::Logs => false,
        _ => true,
    }
}
