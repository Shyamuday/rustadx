use thiserror::Error;

#[derive(Error, Debug)]
pub enum KiteError {
    #[error("HTTP request failed: {0}")]
    HttpError(#[from] reqwest::Error),
    
    #[error("JSON parsing error: {0}")]
    JsonError(#[from] serde_json::Error),
    
    #[error("Authentication failed: {0}")]
    AuthError(String),
    
    #[error("API error: {message} (code: {code})")]
    ApiError { message: String, code: String },
    
    #[error("WebSocket error: {0}")]
    WebSocketError(#[from] tungstenite::Error),
    
    #[error("WebSocket HTTP error: {0}")]
    WebSocketHttpError(#[from] tungstenite::http::Error),
    
    #[error("URL parse error: {0}")]
    UrlParseError(#[from] url::ParseError),
    
    #[error("Invalid credentials")]
    InvalidCredentials,
    
    #[error("Access token not found. Please authenticate first.")]
    NoAccessToken,
    
    #[error("Trading error: {0}")]
    TradingError(String),
    
    #[error("Risk management error: {0}")]
    RiskError(String),
    
    #[error("Strategy error: {0}")]
    StrategyError(String),
    
    #[error("General error: {0}")]
    General(String),
    
    #[error("Browser login error: {0}")]
    BrowserLoginError(#[from] anyhow::Error),
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
    #[error("Parse error: {0}")]
    ParseError(#[from] chrono::format::ParseError),
}

pub type Result<T> = std::result::Result<T, KiteError>;
