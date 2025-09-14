use anyhow::Result;
use log::{Level, LevelFilter, Log, Metadata, Record};
use std::fs;
use std::path::Path;
use std::sync::Once;
use std::time::SystemTime;
use chrono::Utc;
use std::sync::Mutex;
use std::io::Write;

static INIT: Once = Once::new();

/// Trading system specific log categories
#[derive(Debug, Clone, PartialEq)]
pub enum LogCategory {
    /// Trading operations and signals
    Trading,
    /// API calls and responses
    Api,
    /// WebSocket connections and data
    WebSocket,
    /// Data management and storage
    Data,
    /// Risk management and position sizing
    Risk,
    /// Order execution and management
    Orders,
    /// Strategy execution and analysis
    Strategy,
    /// System startup and shutdown
    System,
    /// Authentication and credentials
    Auth,
    /// Performance metrics and timing
    Performance,
    /// Error handling and recovery
    Error,
    /// Market data processing
    Market,
    /// Backtesting operations
    Backtest,
}

impl LogCategory {
    pub fn as_str(&self) -> &'static str {
        match self {
            LogCategory::Trading => "TRADING",
            LogCategory::Api => "API",
            LogCategory::WebSocket => "WEBSOCKET",
            LogCategory::Data => "DATA",
            LogCategory::Risk => "RISK",
            LogCategory::Orders => "ORDERS",
            LogCategory::Strategy => "STRATEGY",
            LogCategory::System => "SYSTEM",
            LogCategory::Auth => "AUTH",
            LogCategory::Performance => "PERF",
            LogCategory::Error => "ERROR",
            LogCategory::Market => "MARKET",
            LogCategory::Backtest => "BACKTEST",
        }
    }
}

/// Custom logger that writes to both stdout and file
struct DualLogger {
    file: Mutex<fs::File>,
}

impl Log for DualLogger {
    fn enabled(&self, metadata: &Metadata) -> bool {
        metadata.level() <= Level::Info
    }

    fn log(&self, record: &Record) {
        if self.enabled(record.metadata()) {
            let message = format!("{}", record.args());
            println!("{}", message);
            
            if let Ok(mut file) = self.file.lock() {
                let _ = writeln!(file, "{}", message);
            }
        }
    }

    fn flush(&self) {
        if let Ok(mut file) = self.file.lock() {
            let _ = file.flush();
        }
    }
}

/// Centralized logging system for the trading platform
pub struct TradingLogger;

impl TradingLogger {
    /// Initialize the centralized logging system
    pub fn init() -> Result<Self> {
        // Ensure logs directory exists
        fs::create_dir_all("logs")?;
        
        // Create timestamped log file
        let timestamp = Utc::now().format("%Y%m%d_%H%M%S");
        let log_file = format!("logs/trading_{}.log", timestamp);
        
        // Create the log file
        let file = fs::OpenOptions::new()
            .create(true)
            .write(true)
            .append(true)
            .open(&log_file)?;
        
        // Create and set the custom logger
        let logger = DualLogger {
            file: Mutex::new(file),
        };
        
        log::set_boxed_logger(Box::new(logger))?;
        log::set_max_level(LevelFilter::Info);
        
        log::info!("🚀 Trading Logger initialized successfully - Logging to: {}", log_file);
        Ok(Self)
    }
    
    /// Initialize with custom log level
    pub fn init_with_level(level: Level) -> Result<Self> {
        // Ensure logs directory exists
        fs::create_dir_all("logs")?;
        
        // Initialize with custom level
        env_logger::Builder::from_default_env()
            .filter_level(level.to_level_filter())
            .target(env_logger::Target::Stdout)
            .init();
        
        log::info!("🚀 Trading Logger initialized with level: {:?}", level);
        Ok(Self)
    }
    
    /// Clean up old log files (older than specified days)
    pub fn cleanup_old_logs(days: u64) -> Result<()> {
        let logs_dir = Path::new("logs");
        if !logs_dir.exists() {
            return Ok(());
        }
        
        let cutoff_time = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)?
            .as_secs() - (days * 24 * 60 * 60);
        
        for entry in fs::read_dir(logs_dir)? {
            let entry = entry?;
            let path = entry.path();
            
            if path.is_file() {
                let metadata = entry.metadata()?;
                if let Ok(modified) = metadata.modified() {
                    if let Ok(modified_secs) = modified.duration_since(SystemTime::UNIX_EPOCH) {
                        if modified_secs.as_secs() < cutoff_time {
                            fs::remove_file(&path)?;
                            log::info!("Cleaned up old log file: {:?}", path);
                        }
                    }
                }
            }
        }
        
        Ok(())
    }
}

/// Convenience macros for categorized logging
#[macro_export]
macro_rules! trading_log {
    ($level:ident, $category:expr, $($arg:tt)*) => {
        log::$level!("[{}] {}", $category.as_str(), format!($($arg)*))
    };
}

#[macro_export]
macro_rules! trading_info {
    ($category:expr, $($arg:tt)*) => {
        $crate::trading_log!(info, $category, $($arg)*)
    };
}

#[macro_export]
macro_rules! trading_warn {
    ($category:expr, $($arg:tt)*) => {
        $crate::trading_log!(warn, $category, $($arg)*)
    };
}

#[macro_export]
macro_rules! trading_error {
    ($category:expr, $($arg:tt)*) => {
        $crate::trading_log!(error, $category, $($arg)*)
    };
}

#[macro_export]
macro_rules! trading_debug {
    ($category:expr, $($arg:tt)*) => {
        $crate::trading_log!(debug, $category, $($arg)*);
    };
}

#[macro_export]
macro_rules! trading_trace {
    ($category:expr, $($arg:tt)*) => {
        $crate::trading_log!(trace, $category, $($arg)*);
    };
}

/// Performance logging macro
#[macro_export]
macro_rules! perf_log {
    ($operation:expr, $duration:expr, $($arg:tt)*) => {
        log::info!("[PERF] {} took {}ms - {}", $operation, $duration.as_millis(), format!($($arg)*));
    };
}

/// Error logging with context
#[macro_export]
macro_rules! error_with_context {
    ($category:expr, $error:expr, $context:expr, $($arg:tt)*) => {
        log::error!("[{}] Error: {} | Context: {} | {}", $category.as_str(), $error, $context, format!($($arg)*));
    };
}

/// Initialize logging system once
pub fn init_logging() -> Result<TradingLogger> {
    INIT.call_once(|| {
        // This ensures initialization happens only once
    });
    
    TradingLogger::init()
}

/// Initialize logging system with custom level
pub fn init_logging_with_level(level: Level) -> Result<TradingLogger> {
    INIT.call_once(|| {
        // This ensures initialization happens only once
    });
    
    TradingLogger::init_with_level(level)
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_log_categories() {
        assert_eq!(LogCategory::Trading.as_str(), "TRADING");
        assert_eq!(LogCategory::Api.as_str(), "API");
        assert_eq!(LogCategory::WebSocket.as_str(), "WEBSOCKET");
    }
}