use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfessionalStrategyConfig {
    pub name: String,
    pub description: String,
    pub rsi_period: u32,
    pub rsi_oversold: f64,
    pub rsi_overbought: f64,
    pub ema_short_period: u32,
    pub ema_long_period: u32,
    pub bb_period: u32,
    pub bb_std_dev: f64,
    pub macd_fast: u32,
    pub macd_slow: u32,
    pub macd_signal: u32,
    pub stoch_k_period: u32,
    pub stoch_d_period: u32,
    pub atr_period: u32,
    pub trade_frequency: u32,
    pub use_simple_mode: bool,
}

