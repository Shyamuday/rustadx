use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::backtrace::Backtrace;
use std::time::{Duration, SystemTime};
use thiserror::Error;

/// Enhanced error context for trading operations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorContext {
    pub timestamp: SystemTime,
    pub operation: String,
    pub component: String,
    pub token: Option<u64>,
    pub symbol: Option<String>,
    pub request_id: Option<String>,
    pub user_id: Option<String>,
    pub additional_data: serde_json::Value,
}

impl ErrorContext {
    pub fn new(operation: &str, component: &str) -> Self {
        Self {
            timestamp: SystemTime::now(),
            operation: operation.to_string(),
            component: component.to_string(),
            token: None,
            symbol: None,
            request_id: None,
            user_id: None,
            additional_data: serde_json::Value::Null,
        }
    }
    
    pub fn with_token(mut self, token: u64) -> Self {
        self.token = Some(token);
        self
    }
    
    pub fn with_symbol(mut self, symbol: &str) -> Self {
        self.symbol = Some(symbol.to_string());
        self
    }
    
    pub fn with_request_id(mut self, request_id: &str) -> Self {
        self.request_id = Some(request_id.to_string());
        self
    }
    
    pub fn with_user_id(mut self, user_id: &str) -> Self {
        self.user_id = Some(user_id.to_string());
        self
    }
    
    pub fn with_data<T: Serialize>(mut self, data: &T) -> Self {
        self.additional_data = serde_json::to_value(data).unwrap_or_default();
        self
    }
}

/// Trading system specific error types
#[derive(Error, Debug)]
pub enum TradingError {
    // HTTP and network errors
    #[error("HTTP request failed: {0}")]
    HttpError(#[from] reqwest::Error),
    
    #[error("JSON parsing error: {0}")]
    JsonError(#[from] serde_json::Error),
    
    #[error("WebSocket error: {0}")]
    WebSocketTungsteniteError(#[from] tungstenite::Error),
    
    #[error("WebSocket HTTP error: {0}")]
    WebSocketHttpError(#[from] tungstenite::http::Error),
    
    #[error("URL parse error: {0}")]
    UrlParseError(#[from] url::ParseError),
    
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
    
    #[error("Browser login error: {0}")]
    BrowserLoginError(#[from] anyhow::Error),
    #[error("API Error: {message} (Code: {code})")]
    ApiError {
        message: String,
        code: String,
        context: ErrorContext,
    },
    
    #[error("Authentication Error: {message}")]
    AuthError {
        message: String,
        context: ErrorContext,
    },
    
    #[error("WebSocket Connection Error: {message}")]
    WebSocketConnectionError {
        message: String,
        context: ErrorContext,
    },
    
    #[error("Data Error: {message}")]
    DataError {
        message: String,
        context: ErrorContext,
    },
    
    #[error("Trading Error: {message}")]
    TradingError {
        message: String,
        context: ErrorContext,
    },
    
    #[error("Risk Management Error: {message}")]
    RiskError {
        message: String,
        context: ErrorContext,
    },
    
    #[error("Strategy Error: {message}")]
    StrategyError {
        message: String,
        context: ErrorContext,
    },
    
    #[error("Order Error: {message}")]
    OrderError {
        message: String,
        context: ErrorContext,
    },
    
    #[error("Market Error: {message}")]
    MarketError {
        message: String,
        context: ErrorContext,
    },
    
    #[error("Configuration Error: {message}")]
    ConfigError {
        message: String,
        context: ErrorContext,
    },
    
    #[error("System Error: {message}")]
    SystemError {
        message: String,
        context: ErrorContext,
    },
    
    #[error("Performance Error: {message} (Duration: {duration:?})")]
    PerformanceError {
        message: String,
        duration: Duration,
        context: ErrorContext,
    },
    
    #[error("General Error: {message}")]
    General {
        message: String,
        context: ErrorContext,
    },
    
    #[error("No Access Token")]
    NoAccessToken {
        context: ErrorContext,
    },
}

impl TradingError {
    /// Get the error context
    pub fn context(&self) -> ErrorContext {
        match self {
            TradingError::ApiError { context, .. } => context.clone(),
            TradingError::AuthError { context, .. } => context.clone(),
            TradingError::WebSocketConnectionError { context, .. } => context.clone(),
            TradingError::DataError { context, .. } => context.clone(),
            TradingError::TradingError { context, .. } => context.clone(),
            TradingError::RiskError { context, .. } => context.clone(),
            TradingError::StrategyError { context, .. } => context.clone(),
            TradingError::OrderError { context, .. } => context.clone(),
            TradingError::MarketError { context, .. } => context.clone(),
            TradingError::ConfigError { context, .. } => context.clone(),
            TradingError::SystemError { context, .. } => context.clone(),
            TradingError::PerformanceError { context, .. } => context.clone(),
            TradingError::HttpError(_) => ErrorContext::new("http_request", "network"),
            TradingError::JsonError(_) => ErrorContext::new("json_parsing", "data"),
            TradingError::WebSocketTungsteniteError(_) => ErrorContext::new("websocket_connection", "network"),
            TradingError::WebSocketHttpError(_) => ErrorContext::new("websocket_http", "network"),
            TradingError::UrlParseError(_) => ErrorContext::new("url_parsing", "network"),
            TradingError::IoError(_) => ErrorContext::new("io_operation", "system"),
            TradingError::BrowserLoginError(_) => ErrorContext::new("browser_login", "auth"),
            TradingError::General { context, .. } => context.clone(),
            TradingError::NoAccessToken { context, .. } => context.clone(),
        }
    }
    
    /// Get the error category for logging
    pub fn category(&self) -> &'static str {
        match self {
            TradingError::ApiError { .. } => "API",
            TradingError::AuthError { .. } => "AUTH",
            TradingError::WebSocketConnectionError { .. } => "WEBSOCKET",
            TradingError::DataError { .. } => "DATA",
            TradingError::TradingError { .. } => "TRADING",
            TradingError::RiskError { .. } => "RISK",
            TradingError::StrategyError { .. } => "STRATEGY",
            TradingError::OrderError { .. } => "ORDERS",
            TradingError::MarketError { .. } => "MARKET",
            TradingError::ConfigError { .. } => "CONFIG",
            TradingError::SystemError { .. } => "SYSTEM",
            TradingError::PerformanceError { .. } => "PERFORMANCE",
            TradingError::HttpError(_) => "HTTP",
            TradingError::JsonError(_) => "JSON",
            TradingError::WebSocketTungsteniteError(_) => "WEBSOCKET",
            TradingError::WebSocketHttpError(_) => "WEBSOCKET",
            TradingError::UrlParseError(_) => "URL",
            TradingError::IoError(_) => "IO",
            TradingError::BrowserLoginError(_) => "BROWSER",
            TradingError::General { .. } => "GENERAL",
            TradingError::NoAccessToken { .. } => "AUTH",
        }
    }
    
    /// Create a detailed error report
    pub fn detailed_report(&self) -> String {
        let context = self.context();
        let backtrace = Backtrace::capture();
        
        format!(
            "ERROR REPORT\n\
            ============\n\
            Type: {}\n\
            Message: {}\n\
            Component: {}\n\
            Operation: {}\n\
            Timestamp: {:?}\n\
            Token: {:?}\n\
            Symbol: {:?}\n\
            Request ID: {:?}\n\
            User ID: {:?}\n\
            Additional Data: {}\n\
            Backtrace:\n{}",
            self.category(),
            self,
            context.component,
            context.operation,
            context.timestamp,
            context.token,
            context.symbol,
            context.request_id,
            context.user_id,
            context.additional_data,
            backtrace
        )
    }
}

/// Enhanced Result type with trading context
pub type TradingResult<T> = Result<T, TradingError>;

/// Macro for creating API errors with context
#[macro_export]
macro_rules! api_error {
    ($message:expr, $operation:expr, $component:expr) => {
        TradingError::ApiError {
            message: $message.to_string(),
            code: "UNKNOWN".to_string(),
            context: ErrorContext::new($operation, $component),
        }
    };
    ($message:expr, $code:expr, $operation:expr, $component:expr) => {
        TradingError::ApiError {
            message: $message.to_string(),
            code: $code.to_string(),
            context: ErrorContext::new($operation, $component),
        }
    };
}

/// Macro for creating trading errors with context
#[macro_export]
macro_rules! trading_error_context {
    ($message:expr, $operation:expr, $component:expr) => {
        TradingError::TradingError {
            message: $message.to_string(),
            context: ErrorContext::new($operation, $component),
        }
    };
}

/// Macro for creating data errors with context
#[macro_export]
macro_rules! data_error {
    ($message:expr, $operation:expr, $component:expr) => {
        TradingError::DataError {
            message: $message.to_string(),
            context: ErrorContext::new($operation, $component),
        }
    };
}

/// Macro for creating WebSocket errors with context
#[macro_export]
macro_rules! websocket_error {
    ($message:expr, $operation:expr, $component:expr) => {
        TradingError::WebSocketError {
            message: $message.to_string(),
            context: ErrorContext::new($operation, $component),
        }
    };
}

/// Macro for creating order errors with context
#[macro_export]
macro_rules! order_error {
    ($message:expr, $operation:expr, $component:expr) => {
        TradingError::OrderError {
            message: $message.to_string(),
            context: ErrorContext::new($operation, $component),
        }
    };
}

/// Error recovery strategies
#[derive(Debug, Clone)]
pub enum RecoveryStrategy {
    /// Retry the operation
    Retry { max_attempts: u32, delay: Duration },
    /// Fallback to alternative operation
    Fallback { alternative: String },
    /// Skip the operation and continue
    Skip,
    /// Stop execution and report error
    Stop,
    /// Use cached data if available
    UseCache,
    /// Switch to paper trading mode
    SwitchToPaper,
    /// Reduce position size and retry
    ReducePositionSize { factor: f64 },
}

/// Error handler with recovery strategies
pub struct ErrorHandler {
    pub max_retry_attempts: u32,
    pub retry_delay: Duration,
    pub enable_fallback: bool,
    pub enable_paper_trading_fallback: bool,
}

impl Default for ErrorHandler {
    fn default() -> Self {
        Self {
            max_retry_attempts: 3,
            retry_delay: Duration::from_secs(1),
            enable_fallback: true,
            enable_paper_trading_fallback: true,
        }
    }
}

impl ErrorHandler {
    pub fn new() -> Self {
        Self::default()
    }
    
    /// Handle an error with appropriate recovery strategy
    pub fn handle_error(&self, error: &TradingError) -> RecoveryStrategy {
        match error {
            TradingError::ApiError { .. } => {
                RecoveryStrategy::Retry {
                    max_attempts: self.max_retry_attempts,
                    delay: self.retry_delay,
                }
            }
            TradingError::WebSocketConnectionError { .. } => {
                RecoveryStrategy::Retry {
                    max_attempts: self.max_retry_attempts,
                    delay: self.retry_delay,
                }
            }
            TradingError::OrderError { .. } => {
                if self.enable_paper_trading_fallback {
                    RecoveryStrategy::SwitchToPaper
                } else {
                    RecoveryStrategy::Stop
                }
            }
            TradingError::RiskError { .. } => {
                RecoveryStrategy::ReducePositionSize { factor: 0.5 }
            }
            TradingError::SystemError { .. } => {
                RecoveryStrategy::Stop
            }
            _ => RecoveryStrategy::Skip,
        }
    }
    
    /// Execute recovery strategy
    pub async fn execute_recovery(&self, strategy: RecoveryStrategy) -> Result<()> {
        match strategy {
            RecoveryStrategy::Retry { max_attempts: _max_attempts, delay } => {
                tokio::time::sleep(delay).await;
                Ok(())
            }
            RecoveryStrategy::Fallback { alternative } => {
                tracing::warn!("Using fallback strategy: {}", alternative);
                Ok(())
            }
            RecoveryStrategy::Skip => {
                tracing::warn!("Skipping operation due to error");
                Ok(())
            }
            RecoveryStrategy::Stop => {
                Err(anyhow::anyhow!("Stopping execution due to critical error"))
            }
            RecoveryStrategy::UseCache => {
                tracing::info!("Using cached data due to error");
                Ok(())
            }
            RecoveryStrategy::SwitchToPaper => {
                tracing::warn!("Switching to paper trading mode due to error");
                Ok(())
            }
            RecoveryStrategy::ReducePositionSize { factor } => {
                tracing::warn!("Reducing position size by factor: {}", factor);
                Ok(())
            }
        }
    }
}

/// Context-aware error logging
pub fn log_error_with_context(error: &TradingError) {
    let context = error.context();
    let category = error.category();
    
    tracing::error!(
        target = "trading_system::error",
        category = %category,
        operation = %context.operation,
        component = %context.component,
        token = ?context.token,
        symbol = ?context.symbol,
        request_id = ?context.request_id,
        user_id = ?context.user_id,
        additional_data = %context.additional_data,
        error = %error,
        "Trading system error occurred"
    );
    
    // Also log the detailed report for debugging
    tracing::debug!(
        target = "trading_system::error",
        "Detailed error report:\n{}",
        error.detailed_report()
    );
}

/// Performance monitoring wrapper
pub async fn monitor_performance<F, T>(
    operation: &str,
    component: &str,
    f: F,
) -> Result<T, TradingError>
where
    F: std::future::Future<Output = Result<T, TradingError>>,
{
    let start = std::time::Instant::now();
    let context = ErrorContext::new(operation, component);
    
    match f.await {
        Ok(result) => {
            let duration = start.elapsed();
            tracing::info!(
                target = "trading_system::performance",
                operation = %operation,
                component = %component,
                duration_ms = duration.as_millis(),
                "Operation completed successfully"
            );
            Ok(result)
        }
        Err(error) => {
            let duration = start.elapsed();
            if duration > Duration::from_secs(5) {
                let perf_error = TradingError::PerformanceError {
                    message: format!("Operation took too long: {:?}", duration),
                    duration,
                    context,
                };
                log_error_with_context(&perf_error);
                Err(perf_error)
            } else {
                Err(error)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_error_context() {
        let context = ErrorContext::new("test_operation", "test_component")
            .with_token(12345)
            .with_symbol("TEST");
        
        assert_eq!(context.operation, "test_operation");
        assert_eq!(context.component, "test_component");
        assert_eq!(context.token, Some(12345));
        assert_eq!(context.symbol, Some("TEST".to_string()));
    }
    
    #[test]
    fn test_error_categories() {
        let api_error = api_error!("Test message", "test_op", "test_comp");
        assert_eq!(api_error.category(), "API");
        
        let trading_error = trading_error_context!("Test message", "test_op", "test_comp");
        assert_eq!(trading_error.category(), "TRADING");
    }
}
