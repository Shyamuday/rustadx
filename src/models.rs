use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginResponse {
    pub status: String,
    pub data: Option<LoginData>,
    pub message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginData {
    pub user_id: String,
    pub user_name: String,
    pub email: String,
    pub user_type: String,
    pub broker: String,
    pub exchanges: Vec<String>,
    pub products: Vec<String>,
    pub order_types: Vec<String>,
    pub avatar_url: Option<String>,
    pub meta: Option<serde_json::Value>,
    pub user_shortname: Option<String>,
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub api_key: String,
    pub public_token: Option<String>,
    pub login_time: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfileData {
    pub user_id: String,
    pub user_name: String,
    pub email: String,
    pub user_type: String,
    pub broker: String,
    pub exchanges: Vec<String>,
    pub products: Vec<String>,
    pub order_types: Vec<String>,
    pub avatar_url: Option<String>,
    pub meta: Option<serde_json::Value>,
    pub user_shortname: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Quote {
    pub instrument_token: u64,
    pub last_price: f64,
    pub last_quantity: Option<u64>,
    pub average_price: Option<f64>,
    pub quantity: Option<u64>,
    pub buy_quantity: Option<u64>,
    pub sell_quantity: Option<u64>,
    pub ohlc: Option<OHLC>,
    pub change: Option<f64>,
    pub last_trade_time: Option<DateTime<Utc>>,
    pub oi: Option<f64>,
    pub oi_day_high: Option<f64>,
    pub oi_day_low: Option<f64>,
    pub timestamp: Option<DateTime<Utc>>,
    pub last_price_day_high: Option<f64>,
    pub last_price_day_low: Option<f64>,
    pub net_change: Option<f64>,
    pub depth: Option<Depth>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OHLC {
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Depth {
    pub buy: Vec<DepthItem>,
    pub sell: Vec<DepthItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DepthItem {
    pub quantity: u64,
    pub price: f64,
    pub orders: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Order {
    pub order_id: String,
    pub parent_order_id: Option<String>,
    pub exchange_order_id: Option<String>,
    pub placed_by: String,
    pub variety: String,
    pub status: String,
    pub status_message: Option<String>,
    pub trading_symbol: String,
    pub exchange: String,
    pub instrument_token: u64,
    pub transaction_type: String,
    pub product: String,
    pub order_type: String,
    pub price: Option<f64>,
    pub quantity: u64,
    pub disclosed_quantity: u64,
    pub trigger_price: Option<f64>,
    pub average_price: f64,
    pub filled_quantity: u64,
    pub pending_quantity: u64,
    pub cancelled_quantity: u64,
    pub market_protection: Option<f64>,
    pub order_timestamp: DateTime<Utc>,
    pub exchange_timestamp: Option<DateTime<Utc>>,
    pub status_message_raw: Option<String>,
    pub tag: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Position {
    pub day_buy_quantity: u64,
    pub day_buy_price: f64,
    pub day_buy_value: f64,
    pub day_buy_m2m: f64,
    pub day_sell_quantity: u64,
    pub day_sell_price: f64,
    pub day_sell_value: f64,
    pub day_sell_m2m: f64,
    pub exchange: String,
    pub instrument_token: u64,
    pub m2m: f64,
    pub multiplier: f64,
    pub overnight_quantity: u64,
    pub overnight_price: f64,
    pub overnight_value: f64,
    pub pnl: f64,
    pub product: String,
    pub quantity: u64,
    pub realised: f64,
    pub sell_m2m: f64,
    pub trading_symbol: String,
    pub unrealised: f64,
    pub value: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Instrument {
    pub instrument_token: u64,
    pub exchange_token: u64,
    pub trading_symbol: String,
    pub name: String,
    pub last_price: f64,
    pub expiry: Option<String>,
    pub strike: Option<f64>,
    pub tick_size: f64,
    pub lot_size: u64,
    pub instrument_type: String,
    pub segment: String,
    pub exchange: String,
}

// Event-driven system models
#[derive(Debug, Clone)]
pub enum MarketEvent {
    QuoteUpdate(Quote),
    OrderUpdate(Order),
    PositionUpdate(Position),
    MarketOpen,
    MarketClose,
    ConnectionLost,
    ConnectionRestored,
}

#[derive(Debug, Clone)]
pub enum TradingSignal {
    Buy {
        instrument_token: u64,
        quantity: u64,
        price: Option<f64>,
        reason: String,
    },
    Sell {
        instrument_token: u64,
        quantity: u64,
        price: Option<f64>,
        reason: String,
    },
    Hold {
        instrument_token: u64,
        reason: String,
    },
}

#[derive(Debug, Clone)]
pub enum SystemEvent {
    RiskLimitBreached {
        message: String,
        action: String,
    },
    StrategyTriggered {
        strategy_name: String,
        signal: TradingSignal,
    },
    OrderExecuted {
        order: Order,
    },
    Error {
        error: String,
        context: String,
    },
    SystemStatus {
        status: String,
        message: String,
    },
}

#[derive(Debug, Clone)]
pub enum Event {
    Market(MarketEvent),
    Trading(TradingSignal),
    System(SystemEvent),
}

#[derive(Debug, Clone)]
pub struct TradingConfig {
    pub max_position_size: f64,
    pub max_daily_loss: f64,
    pub max_daily_trades: u32,
    pub risk_per_trade: f64,
    pub stop_loss_percentage: f64,
    pub take_profit_percentage: f64,
    pub trading_enabled: bool,
    pub paper_trading: bool,
}

impl Default for TradingConfig {
    fn default() -> Self {
        Self {
            max_position_size: 100000.0,
            max_daily_loss: 5000.0,
            max_daily_trades: 50,
            risk_per_trade: 0.02, // 2% risk per trade
            stop_loss_percentage: 0.02, // 2% stop loss
            take_profit_percentage: 0.04, // 4% take profit
            trading_enabled: true,
            paper_trading: true, // Start with paper trading for safety
        }
    }
}
