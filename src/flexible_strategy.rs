use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlexibleStrategyConfig {
    pub name: String,
    pub use_simple_mode: bool,
    pub trade_frequency: u32,
    pub adx_threshold: f64,
    pub rsi_oversold: f64,
    pub rsi_overbought: f64,
    pub sma_short_period: u32,
    pub sma_long_period: u32,
}

impl Default for FlexibleStrategyConfig {
    fn default() -> Self {
        Self {
            name: "flexible_strategy".to_string(),
            use_simple_mode: true,
            trade_frequency: 3,
            adx_threshold: 25.0,
            rsi_oversold: 30.0,
            rsi_overbought: 70.0,
            sma_short_period: 20,
            sma_long_period: 50,
        }
    }
}

