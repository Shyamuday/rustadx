use tokio::sync::broadcast;
use crate::models::Event;
use crate::logger::LogCategory;

pub struct EventBus {
    sender: broadcast::Sender<Event>,
}

impl EventBus {
    pub fn new() -> Self {
        let (sender, _) = broadcast::channel(10000); // Increased buffer size
        Self { sender }
    }

    pub fn subscribe(&self) -> broadcast::Receiver<Event> {
        let receiver = self.sender.subscribe();
        crate::trading_info!(LogCategory::System, "🔧 Event receiver created, current receiver count: {}", self.sender.receiver_count());
        receiver
    }

    pub fn publish(&self, event: Event) -> Result<usize, broadcast::error::SendError<Event>> {
        match self.sender.send(event) {
            Ok(receiver_count) => {
                crate::trading_debug!(LogCategory::System, "📤 Event published successfully to {} receivers", receiver_count);
                Ok(receiver_count)
            },
            Err(e) => {
                crate::trading_error!(LogCategory::System, "❌ Failed to publish event: {}", e);
                crate::trading_error!(LogCategory::System, "🔧 Channel details: sender_closed={}, receiver_count={}", 
                       self.sender.receiver_count(), self.sender.receiver_count());
                Err(e)
            }
        }
    }

    pub fn publish_market_event(&self, event: crate::models::MarketEvent) -> Result<usize, broadcast::error::SendError<Event>> {
        self.publish(Event::Market(event))
    }

    pub fn publish_trading_signal(&self, signal: crate::models::TradingSignal) -> Result<usize, broadcast::error::SendError<Event>> {
        crate::trading_info!(LogCategory::Trading, "Publishing trading signal: {:?}", signal);
        self.publish(Event::Trading(signal))
    }

    pub fn publish_system_event(&self, event: crate::models::SystemEvent) -> Result<usize, broadcast::error::SendError<Event>> {
        match &event {
            crate::models::SystemEvent::Error { error, context } => {
                crate::trading_error!(LogCategory::Error, "System error: {} - Context: {}", error, context);
            },
            crate::models::SystemEvent::RiskLimitBreached { message, action } => {
                crate::trading_warn!(LogCategory::Risk, "Risk limit breached: {} - Action: {}", message, action);
            },
            _ => {
                crate::trading_info!(LogCategory::System, "System event: {:?}", event);
            }
        }
        self.publish(Event::System(event))
    }
}

impl Clone for EventBus {
    fn clone(&self) -> Self {
        Self {
            sender: self.sender.clone(),
        }
    }
}
