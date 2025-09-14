use crate::alternative_strategies::AlternativeStrategies;
use crate::data_models::CandleData;
use crate::enhanced_error::TradingResult;
use chrono::{DateTime, Utc, Duration};
use std::fs;
use std::path::Path;
use rayon::prelude::*;
use std::collections::HashMap;

/// Simulated trade for P&L calculation
#[derive(Debug, Clone)]
pub struct SimulatedTrade {
    pub symbol: String,
    pub strategy: String,
    pub entry_time: DateTime<Utc>,
    pub exit_time: Option<DateTime<Utc>>,
    pub entry_price: f64,
    pub exit_price: Option<f64>,
    pub quantity: f64,
    pub side: String, // "BUY" or "SELL"
    pub pnl: f64,
    pub pnl_percentage: f64,
    pub commission: f64,
    pub status: String, // "Open", "Closed", "Stopped"
}

/// Comprehensive backtest results for all tokens
#[derive(Debug)]
pub struct ComprehensiveBacktestResults {
    pub total_tokens_processed: usize,
    pub total_signals_generated: usize,
    pub signals_by_strategy: HashMap<String, usize>,
    pub signals_by_symbol: HashMap<String, usize>,
    pub average_signals_per_token: f64,
    pub processing_time_seconds: f64,
    pub tokens_with_signals: Vec<String>,
    pub market_regime_summary: HashMap<String, usize>,
    pub simulated_trades: Vec<SimulatedTrade>,
    pub total_pnl: f64,
    pub total_pnl_percentage: f64,
    pub winning_trades: usize,
    pub losing_trades: usize,
    pub win_rate: f64,
    pub average_win: f64,
    pub average_loss: f64,
    pub max_drawdown: f64,
    pub sharpe_ratio: f64,
}

impl ComprehensiveBacktestResults {
    pub fn new() -> Self {
        Self {
            total_tokens_processed: 0,
            total_signals_generated: 0,
            signals_by_strategy: HashMap::new(),
            signals_by_symbol: HashMap::new(),
            average_signals_per_token: 0.0,
            processing_time_seconds: 0.0,
            tokens_with_signals: Vec::new(),
            market_regime_summary: HashMap::new(),
            simulated_trades: Vec::new(),
            total_pnl: 0.0,
            total_pnl_percentage: 0.0,
            winning_trades: 0,
            losing_trades: 0,
            win_rate: 0.0,
            average_win: 0.0,
            average_loss: 0.0,
            max_drawdown: 0.0,
            sharpe_ratio: 0.0,
        }
    }

    /// Calculate P&L statistics from simulated trades
    pub fn calculate_pnl_stats(&mut self, initial_capital: f64) {
        if self.simulated_trades.is_empty() {
            return;
        }

        // Calculate basic P&L metrics
        let total_pnl: f64 = self.simulated_trades.iter().map(|t| t.pnl).sum();
        let winning_trades: Vec<_> = self.simulated_trades.iter().filter(|t| t.pnl > 0.0).collect();
        let losing_trades: Vec<_> = self.simulated_trades.iter().filter(|t| t.pnl < 0.0).collect();

        self.total_pnl = total_pnl;
        self.total_pnl_percentage = (total_pnl / initial_capital) * 100.0;
        self.winning_trades = winning_trades.len();
        self.losing_trades = losing_trades.len();

        // Win rate
        let total_closed_trades = winning_trades.len() + losing_trades.len();
        self.win_rate = if total_closed_trades > 0 {
            (winning_trades.len() as f64 / total_closed_trades as f64) * 100.0
        } else {
            0.0
        };

        // Average win/loss
        self.average_win = if !winning_trades.is_empty() {
            winning_trades.iter().map(|t| t.pnl).sum::<f64>() / winning_trades.len() as f64
        } else {
            0.0
        };

        self.average_loss = if !losing_trades.is_empty() {
            losing_trades.iter().map(|t| t.pnl).sum::<f64>() / losing_trades.len() as f64
        } else {
            0.0
        };

        // Basic Sharpe ratio (simplified)
        let returns: Vec<f64> = self.simulated_trades.iter().map(|t| t.pnl_percentage / 100.0).collect();
        if !returns.is_empty() {
            let avg_return = returns.iter().sum::<f64>() / returns.len() as f64;
            let variance = returns.iter()
                .map(|r| (r - avg_return).powi(2))
                .sum::<f64>() / returns.len() as f64;
            let std_dev = variance.sqrt();
            self.sharpe_ratio = if std_dev > 0.0 { avg_return / std_dev } else { 0.0 };
        }

        // Simple max drawdown calculation
        self.max_drawdown = self.calculate_max_drawdown(initial_capital);
    }

    /// Calculate maximum drawdown
    fn calculate_max_drawdown(&self, initial_capital: f64) -> f64 {
        let mut peak = initial_capital;
        let mut max_drawdown = 0.0;
        let mut current_capital = initial_capital;

        for trade in &self.simulated_trades {
            current_capital += trade.pnl;
            if current_capital > peak {
                peak = current_capital;
            }
            let drawdown = (peak - current_capital) / peak;
            if drawdown > max_drawdown {
                max_drawdown = drawdown;
            }
        }

        max_drawdown * 100.0 // Return as percentage
    }

    pub fn print_summary(&self) {
        println!("🎉 COMPREHENSIVE BACKTEST RESULTS");
        println!("=================================");
        println!("📊 Total Tokens Processed: {}", self.total_tokens_processed);
        println!("🎯 Total Signals Generated: {}", self.total_signals_generated);
        println!("📈 Average Signals per Token: {:.2}", self.average_signals_per_token);
        println!("⚡ Processing Time: {:.2}s", self.processing_time_seconds);
        println!("🎪 Tokens with Signals: {}/{}", self.tokens_with_signals.len(), self.total_tokens_processed);

        println!("\n💰 PROFIT & LOSS ANALYSIS");
        println!("=========================");
        println!("💵 Total P&L: ₹{:.2} ({:.2}%)", self.total_pnl, self.total_pnl_percentage);
        println!("📊 Total Trades: {}", self.simulated_trades.len());
        println!("✅ Winning Trades: {} ({:.1}%)", self.winning_trades, self.win_rate);
        println!("❌ Losing Trades: {}", self.losing_trades);
        println!("📈 Average Win: ₹{:.2}", self.average_win);
        println!("📉 Average Loss: ₹{:.2}", self.average_loss);
        println!("📊 Max Drawdown: {:.2}%", self.max_drawdown);
        println!("🎯 Sharpe Ratio: {:.3}", self.sharpe_ratio);

        println!("\n📊 Signals by Strategy:");
        for (strategy, count) in &self.signals_by_strategy {
            let percentage = if self.total_signals_generated > 0 {
                (*count as f64 / self.total_signals_generated as f64) * 100.0
            } else { 0.0 };
            println!("  • {}: {} signals ({:.1}%)", strategy, count, percentage);
        }

        println!("\n🏆 Top 10 Tokens by Signals:");
        let mut sorted_tokens: Vec<_> = self.signals_by_symbol.iter().collect();
        sorted_tokens.sort_by(|a, b| b.1.cmp(a.1));

        for (symbol, count) in sorted_tokens.iter().take(10) {
            println!("  • {}: {} signals", symbol, count);
        }

        println!("\n💰 TOP 10 MOST PROFITABLE TRADES:");
        let mut profitable_trades: Vec<_> = self.simulated_trades.iter()
            .filter(|t| t.pnl > 0.0)
            .collect();
        profitable_trades.sort_by(|a, b| b.pnl.partial_cmp(&a.pnl).unwrap());

        for trade in profitable_trades.iter().take(10) {
            println!("  • {} ({}): ₹{:.2} ({:.1}%)", trade.symbol, trade.strategy, trade.pnl, trade.pnl_percentage);
        }

        println!("\n❌ TOP 10 BIGGEST LOSSES:");
        let mut losing_trades: Vec<_> = self.simulated_trades.iter()
            .filter(|t| t.pnl < 0.0)
            .collect();
        losing_trades.sort_by(|a, b| a.pnl.partial_cmp(&b.pnl).unwrap());

        for trade in losing_trades.iter().take(10) {
            println!("  • {} ({}): ₹{:.2} ({:.1}%)", trade.symbol, trade.strategy, trade.pnl, trade.pnl_percentage);
        }

        println!("\n🌍 Market Regime Summary:");
        for (regime, count) in &self.market_regime_summary {
            println!("  • {}: {} tokens", regime, count);
        }

        println!("\n💡 Performance Insights:");
        if self.total_tokens_processed > 0 {
            let signal_rate = (self.tokens_with_signals.len() as f64 / self.total_tokens_processed as f64) * 100.0;
            println!("  • {:.1}% of tokens generated signals", signal_rate);
            println!("  • {:.2} signals per second processing rate", self.total_signals_generated as f64 / self.processing_time_seconds);
        }

        if self.simulated_trades.len() > 0 {
            println!("  • Profit Factor: {:.2}", self.calculate_profit_factor());
            println!("  • Expectancy: ₹{:.2}", self.calculate_expectancy());
        }
    }

    /// Calculate profit factor (gross profit / gross loss)
    fn calculate_profit_factor(&self) -> f64 {
        let gross_profit: f64 = self.simulated_trades.iter()
            .filter(|t| t.pnl > 0.0)
            .map(|t| t.pnl)
            .sum();
        let gross_loss: f64 = self.simulated_trades.iter()
            .filter(|t| t.pnl < 0.0)
            .map(|t| t.pnl.abs())
            .sum();

        if gross_loss > 0.0 { gross_profit / gross_loss } else { 0.0 }
    }

    /// Calculate expectancy (average win * win rate - average loss * loss rate)
    fn calculate_expectancy(&self) -> f64 {
        let win_rate = self.win_rate / 100.0;
        let loss_rate = 1.0 - win_rate;
        (self.average_win * win_rate) + (self.average_loss * loss_rate)
    }
}

/// Run comprehensive backtest on all available tokens
pub async fn run_comprehensive_backtest(max_tokens: Option<usize>, parallel_workers: usize) -> TradingResult<ComprehensiveBacktestResults> {
    let start_time = std::time::Instant::now();
    let mut results = ComprehensiveBacktestResults::new();

    println!("🚀 COMPREHENSIVE ALTERNATIVE STRATEGIES BACKTEST");
    println!("===============================================");
    println!("🎯 Processing all available token data...");

    // Discover all available tokens with historical data
    let available_tokens = discover_available_tokens()?;
    let total_available = available_tokens.len();
    println!("📊 Found {} tokens with historical data", total_available);

    // Limit tokens if specified
    let tokens_to_process = if let Some(max) = max_tokens {
        available_tokens.into_iter().take(max).collect::<Vec<_>>()
    } else {
        available_tokens
    };

    println!("🎪 Processing {} tokens{}",
             tokens_to_process.len(),
             if max_tokens.is_some() { &format!(" (limited from {})", total_available) } else { "" });

    // Initialize alternative strategies
    let alt_strategies = AlternativeStrategies::new();

    // Process tokens in parallel batches
    let batch_size = std::cmp::min(parallel_workers * 10, tokens_to_process.len());
    let mut processed_tokens = 0;

    for batch in tokens_to_process.chunks(batch_size) {
        println!("🔄 Processing batch of {} tokens (total processed: {})",
                 batch.len(), processed_tokens);

        // Process tokens sequentially to avoid async issues in parallel processing
        let mut batch_results = Vec::new();
        for symbol in batch {
            match process_single_token(&alt_strategies, symbol).await {
                Ok((signals, regime, trades)) => {
                    batch_results.push((symbol.clone(), signals, regime, trades));
                }
                Err(e) => {
                    eprintln!("⚠️ Failed to process {}: {}", symbol, e);
                }
            }
        }

        // Aggregate batch results
        for (symbol, signals, regime, trades) in batch_results {
            results.total_tokens_processed += 1;
            processed_tokens += 1;

            // Count signals by symbol
            let signal_count = signals.len();
            if signal_count > 0 {
                results.tokens_with_signals.push(symbol.clone());
                results.signals_by_symbol.insert(symbol.clone(), signal_count);
            }

            results.total_signals_generated += signal_count;

            // Count by market regime
            *results.market_regime_summary.entry(regime).or_insert(0) += 1;

            // Count signals by strategy
            for signal in &signals {
                *results.signals_by_strategy.entry(signal.strategy_name.clone()).or_insert(0) += 1;
            }

            // Add simulated trades
            results.simulated_trades.extend(trades);
        }

        // Progress update
        if processed_tokens % 50 == 0 || processed_tokens == tokens_to_process.len() {
            let progress = (processed_tokens as f64 / tokens_to_process.len() as f64) * 100.0;
            println!("📊 Progress: {:.1}% ({}/{})", progress, processed_tokens, tokens_to_process.len());
        }
    }

    // Calculate final statistics
    results.processing_time_seconds = start_time.elapsed().as_secs_f64();
    if results.total_tokens_processed > 0 {
        results.average_signals_per_token = results.total_signals_generated as f64 / results.total_tokens_processed as f64;
    }

    println!("✅ Backtest completed in {:.2}s", results.processing_time_seconds);

    // Calculate P&L statistics
    let initial_capital = 100000.0; // ₹1,00,000 starting capital
    results.calculate_pnl_stats(initial_capital);

    results.print_summary();

    Ok(results)
}

/// Discover all available tokens with historical data
fn discover_available_tokens() -> TradingResult<Vec<String>> {
    let mut tokens = Vec::new();
    let historical_dir = Path::new("./data/historical");

    if !historical_dir.exists() {
        return Err(crate::enhanced_error::TradingError::DataError {
            message: "Historical data directory not found".to_string(),
            context: crate::enhanced_error::ErrorContext::new("discover_available_tokens", "comprehensive_backtest"),
        });
    }

    for entry in std::fs::read_dir(historical_dir)? {
        let entry = entry?;
        let path = entry.path();

        if path.is_file() {
            if let Some(filename) = path.file_name().and_then(|n| n.to_str()) {
                if filename.ends_with("_1h_candles.json") {
                    if let Some(symbol) = filename.strip_suffix("_1h_candles.json") {
                        tokens.push(symbol.to_string());
                    }
                }
            }
        }
    }

    tokens.sort();
    Ok(tokens)
}

/// Process a single token and return signals, market regime, and simulated trades
async fn process_single_token(
    alt_strategies: &AlternativeStrategies,
    symbol: &str,
) -> TradingResult<(Vec<crate::alternative_strategies::StrategySignal>, String, Vec<SimulatedTrade>)> {
    let file_path = format!("./data/historical/{}_1h_candles.json", symbol);

    if !Path::new(&file_path).exists() {
        return Err(crate::enhanced_error::TradingError::DataError {
            message: format!("Historical data file not found for {}", symbol),
            context: crate::enhanced_error::ErrorContext::new("process_single_token", "comprehensive_backtest"),
        });
    }

    // Load and parse candle data
    let content = fs::read_to_string(&file_path)?;
    let raw_candles: Vec<serde_json::Value> = serde_json::from_str(&content)?;

    let mut candles = Vec::new();
    for raw_candle in raw_candles.into_iter().rev().take(300) { // Last 300 candles for analysis
        let timestamp_str = raw_candle["timestamp"].as_str().unwrap_or("");
        let timestamp_result = DateTime::parse_from_rfc3339(timestamp_str);

        if let Ok(timestamp_parsed) = timestamp_result {
            let timestamp = timestamp_parsed.with_timezone(&Utc);

            let candle = CandleData {
                timestamp,
                open: raw_candle["open"].as_f64().unwrap_or(0.0),
                high: raw_candle["high"].as_f64().unwrap_or(0.0),
                low: raw_candle["low"].as_f64().unwrap_or(0.0),
                close: raw_candle["close"].as_f64().unwrap_or(0.0),
                volume: raw_candle["volume"].as_u64().unwrap_or(0),
            };
            candles.push(candle);
        }
    }

    // Sort by timestamp
    candles.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));

    if candles.is_empty() {
        return Ok((Vec::new(), "No Data".to_string(), Vec::new()));
    }

    // Process with alternative strategies
    let token = 738561; // Default token, would be looked up in production
    let signals = alt_strategies.process_candles_async(symbol, token, &candles).await;

    // Determine market regime from the last 50 candles
    let market_regime = if candles.len() >= 50 {
        let recent_candles = &candles[candles.len().saturating_sub(50)..];
        determine_market_regime(recent_candles)
    } else {
        "Insufficient Data".to_string()
    };

    // Simulate trades based on signals
    let simulated_trades = simulate_trades_from_signals(&signals, &candles, symbol);

    Ok((signals, market_regime, simulated_trades))
}

/// Simulate trades from signals and calculate P&L
fn simulate_trades_from_signals(
    signals: &[crate::alternative_strategies::StrategySignal],
    candles: &[CandleData],
    symbol: &str,
) -> Vec<SimulatedTrade> {
    let mut simulated_trades = Vec::new();
    let commission_per_trade = 0.0001; // 0.01% commission
    let slippage_percentage = 0.0005; // 0.05% slippage

    for signal in signals {
        // Find the candle at the signal timestamp
        let signal_candle_idx = candles.iter().position(|c| {
            c.timestamp.timestamp() as u64 == signal.timestamp / 1000
        });

        if let Some(entry_idx) = signal_candle_idx {
            // Entry price with slippage and action type
            let (entry_price, action_str) = match signal.action {
                crate::alternative_strategies::SignalAction::Buy => {
                    (candles[entry_idx].close * (1.0 + slippage_percentage), "BUY".to_string())
                }
                crate::alternative_strategies::SignalAction::Sell => {
                    (candles[entry_idx].close * (1.0 - slippage_percentage), "SELL".to_string())
                }
                crate::alternative_strategies::SignalAction::Hold => continue,
            };

            // Simulate holding for a fixed number of candles (e.g., 24 hours = 24 candles)
            let exit_idx = (entry_idx + 24).min(candles.len() - 1);
            let exit_candle = &candles[exit_idx];

            // Exit price with slippage (opposite direction)
            let exit_price = match signal.action {
                crate::alternative_strategies::SignalAction::Buy => {
                    exit_candle.close * (1.0 - slippage_percentage) // Sell at bid
                }
                crate::alternative_strategies::SignalAction::Sell => {
                    exit_candle.close * (1.0 + slippage_percentage) // Buy at ask
                }
                crate::alternative_strategies::SignalAction::Hold => continue,
            };

            // Calculate quantity based on position size (simplified - using fixed capital per trade)
            let position_size = 10000.0; // ₹10,000 per trade
            let quantity = (position_size / entry_price).floor();

            // Calculate P&L
            let gross_pnl = match signal.action {
                crate::alternative_strategies::SignalAction::Buy => (exit_price - entry_price) * quantity,
                crate::alternative_strategies::SignalAction::Sell => (entry_price - exit_price) * quantity,
                crate::alternative_strategies::SignalAction::Hold => 0.0,
            };

            // Subtract commission
            let total_commission = (entry_price * quantity * commission_per_trade) +
                                  (exit_price * quantity * commission_per_trade);
            let net_pnl = gross_pnl - total_commission;

            // Calculate percentage return
            let pnl_percentage = if position_size > 0.0 {
                (net_pnl / position_size) * 100.0
            } else {
                0.0
            };

            let trade = SimulatedTrade {
                symbol: symbol.to_string(),
                strategy: signal.strategy_name.clone(),
                entry_time: signal_candle_idx
                    .and_then(|idx| Some(candles[idx].timestamp))
                    .unwrap_or(Utc::now()),
                exit_time: Some(exit_candle.timestamp),
                entry_price,
                exit_price: Some(exit_price),
                quantity,
                side: action_str,
                pnl: net_pnl,
                pnl_percentage,
                commission: total_commission,
                status: "Closed".to_string(),
            };

            simulated_trades.push(trade);
        }
    }

    simulated_trades
}

/// Determine market regime from recent candle data
fn determine_market_regime(candles: &[CandleData]) -> String {
    if candles.len() < 20 {
        return "Insufficient Data".to_string();
    }

    // Calculate basic metrics
    let prices: Vec<f64> = candles.iter().map(|c| c.close).collect();
    let returns: Vec<f64> = prices.windows(2)
        .map(|window| (window[1] - window[0]) / window[0])
        .collect();

    let avg_return = returns.iter().sum::<f64>() / returns.len() as f64;
    let volatility = returns.iter()
        .map(|r| (r - avg_return).powi(2))
        .sum::<f64>() / returns.len() as f64;

    let volatility_pct = (volatility.sqrt() * 100.0).abs();
    let trend_strength = avg_return.abs() * 100.0;

    // Classify market regime
    match (volatility_pct, trend_strength, avg_return) {
        (v, _, _) if v > 3.0 => "Volatile".to_string(),
        (_, t, r) if t > 1.0 && r > 0.0 => "Bull Trend".to_string(),
        (_, t, r) if t > 1.0 && r < 0.0 => "Bear Trend".to_string(),
        (v, _, _) if v < 1.0 => "Calm".to_string(),
        _ => "Sideways".to_string(),
    }
}

/// Quick test function for development
pub async fn run_quick_comprehensive_test() -> TradingResult<()> {
    println!("🧪 Quick Comprehensive Backtest Test");
    println!("===================================");

    // Test with just 10 tokens for quick feedback
    let results = run_comprehensive_backtest(Some(10), 4).await?;
    results.print_summary();

    Ok(())
}

/// Run comprehensive backtest with default settings
pub async fn run_full_comprehensive_backtest() -> TradingResult<()> {
    println!("🚀 FULL COMPREHENSIVE BACKTEST - ALL TOKENS");
    println!("===========================================");

    let results = run_comprehensive_backtest(None, 8).await?;
    results.print_summary();

    Ok(())
}

/// Run ML-based comprehensive backtest
pub async fn run_ml_comprehensive_backtest(max_tokens: Option<usize>) -> TradingResult<()> {
    println!("🤖 ML-BASED COMPREHENSIVE BACKTEST");
    println!("==================================");

    // Discover all available tokens with historical data
    let available_tokens = discover_available_tokens()?;
    let total_available = available_tokens.len();
    println!("📊 Found {} tokens with historical data", total_available);

    // Limit tokens if specified
    let tokens_to_process = if let Some(max) = max_tokens {
        available_tokens.into_iter().take(max).collect::<Vec<_>>()
    } else {
        available_tokens
    };

    println!("🎪 Processing {} tokens for ML training and backtest{}",
             tokens_to_process.len(),
             if max_tokens.is_some() { &format!(" (limited from {})", total_available) } else { "" });

    // Initialize ML strategy
    let mut ml_strategy = crate::ml_strategy::MLTimeSeriesStrategy::new();

    // Use first 20 tokens for training
    let training_tokens: Vec<_> = tokens_to_process.iter().take(20).collect();
    let mut training_data = Vec::new();

    println!("🎓 Training ML models on {} tokens...", training_tokens.len());

    // Collect training data from multiple tokens
    for symbol in &training_tokens {
        if let Ok(candles) = load_candles_for_symbol(symbol) {
            if candles.len() > 50 { // Need minimum data
                training_data.push((symbol.clone(), candles));
            }
        }
    }

    if training_data.is_empty() {
        return Err(crate::enhanced_error::TradingError::DataError {
            message: "Insufficient training data".to_string(),
            context: crate::enhanced_error::ErrorContext::new("run_ml_comprehensive_backtest", "comprehensive_backtest"),
        });
    }

    // Use the largest dataset for training
    let (best_symbol, best_candles) = training_data.iter()
        .max_by_key(|(_, candles)| candles.len())
        .unwrap();

    println!("🎯 Training on {} with {} candles", best_symbol, best_candles.len());

    // Train ML models
    ml_strategy.train(&best_candles)?;

    // Test on remaining tokens
    let test_tokens = tokens_to_process.iter().skip(20).collect::<Vec<_>>();
    println!("🧪 Testing ML models on {} tokens...", test_tokens.len());

    let mut ml_signals = Vec::new();
    let mut successful_tests = 0;

    for symbol in test_tokens {
        if let Ok(candles) = load_candles_for_symbol(symbol) {
            if candles.len() > 50 {
                if let Some(signal) = ml_strategy.generate_signal(&candles) {
                    ml_signals.push(signal);
                    successful_tests += 1;
                }
            }
        }
    }

    println!("✅ ML Backtest Results:");
    println!("=======================");
    println!("🤖 ML Strategy: {}", ml_strategy.name);
    println!("📚 Training Tokens: {}", training_tokens.len());
    println!("🧪 Test Tokens: {}", successful_tests);
    println!("🎯 ML Signals Generated: {}", ml_signals.len());

    if !ml_signals.is_empty() {
        println!("\n📊 Signal Analysis:");
        let buy_signals = ml_signals.iter().filter(|s| s.direction == "BUY").count();
        let sell_signals = ml_signals.iter().filter(|s| s.direction == "SELL").count();
        let avg_confidence = ml_signals.iter().map(|s| s.confidence).sum::<f64>() / ml_signals.len() as f64;
        let avg_prediction = ml_signals.iter().map(|s| s.predicted_return).sum::<f64>() / ml_signals.len() as f64;

        println!("📈 BUY Signals: {}", buy_signals);
        println!("📉 SELL Signals: {}", sell_signals);
        println!("🎯 Average Confidence: {:.1}%", avg_confidence * 100.0);
        println!("💰 Average Predicted Return: {:.2}%", avg_prediction * 100.0);

        println!("\n🏆 Top ML Signals:");
        let mut sorted_signals = ml_signals.clone();
        sorted_signals.sort_by(|a, b| b.confidence.partial_cmp(&a.confidence).unwrap());

        for (i, signal) in sorted_signals.iter().take(5).enumerate() {
            println!("  {}. {} - {:.1}% confidence - {:.2}% predicted return",
                     i + 1, signal.direction, signal.confidence * 100.0, signal.predicted_return * 100.0);
        }
    }

    // Show model info
    let model_info = ml_strategy.get_model_info();
    println!("\n🤖 ML Model Configuration:");
    for (key, value) in model_info {
        println!("  • {}: {}", key, value);
    }

    Ok(())
}

/// Analyze available data for ML training
pub fn analyze_ml_data_availability() -> TradingResult<()> {
    println!("📊 ML DATA AVAILABILITY ANALYSIS");
    println!("================================");

    let available_tokens = discover_available_tokens()?;
    println!("📁 Total symbols available: {}", available_tokens.len());

    // Check sample data
    let mut total_1h_candles = 0;
    let mut total_1m_candles = 0;
    let mut sample_sizes = Vec::new();

    for symbol in available_tokens.iter().take(10) { // Check first 10
        // Check 1h data
        let h1_path = format!("./data/historical/{}_1h_candles.json", symbol);
        if let Ok(content) = std::fs::read_to_string(&h1_path) {
            if let Ok(candles) = load_candles_for_symbol(symbol) {
                total_1h_candles += candles.len();
                sample_sizes.push(candles.len());
            }
        }

        // Check 1m data
        let m1_path = format!("./data/historical/{}_1m_candles.json", symbol);
        if std::path::Path::new(&m1_path).exists() {
            if let Ok(content) = std::fs::read_to_string(&m1_path) {
                if let Ok(lines) = serde_json::from_str::<Vec<serde_json::Value>>(&content) {
                    total_1m_candles += lines.len();
                }
            }
        }
    }

    println!("📈 Average 1H candles per symbol: {:.0}", total_1h_candles as f64 / 10.0);
    println!("📈 Average 1M candles per symbol: {:.0}", total_1m_candles as f64 / 10.0);

    let avg_candles = total_1h_candles as f64 / 10.0;
    let total_symbols = available_tokens.len();

    println!("\n🎯 ML TRAINING CAPACITY:");
    println!("• Total training samples: {:.0}", avg_candles * total_symbols as f64);
    println!("• Effective training samples (after feature extraction): {:.0}",
             (avg_candles - 25.0) * total_symbols as f64); // Subtract lookback window

    if avg_candles >= 500.0 {
        println!("✅ EXCELLENT: Enough data for sophisticated ML models");
    } else if avg_candles >= 200.0 {
        println!("📊 GOOD: Sufficient for basic ML models");
    } else if avg_candles >= 100.0 {
        println!("⚠️ ADEQUATE: Minimum viable for ML training");
    } else {
        println!("❌ INSUFFICIENT: Need more historical data");
    }

    println!("\n💡 RECOMMENDATIONS:");
    if total_symbols < 100 {
        println!("• Add more symbols (target: 500+) for better generalization");
    }
    if avg_candles < 500.0 {
        println!("• Get longer historical data (target: 1000+ candles per symbol)");
    }
    println!("• Consider using 1M data for intraday patterns");
    println!("• Use cross-validation for model evaluation");

    Ok(())
}

/// Load candles for a specific symbol
fn load_candles_for_symbol(symbol: &str) -> TradingResult<Vec<CandleData>> {
    let file_path = format!("./data/historical/{}_1h_candles.json", symbol);

    if !std::path::Path::new(&file_path).exists() {
        return Err(crate::enhanced_error::TradingError::DataError {
            message: format!("Historical data file not found for {}", symbol),
            context: crate::enhanced_error::ErrorContext::new("load_candles_for_symbol", "comprehensive_backtest"),
        });
    }

    let content = std::fs::read_to_string(&file_path)?;
    let raw_candles: Vec<serde_json::Value> = serde_json::from_str(&content)?;

    let mut candles = Vec::new();
    for raw_candle in raw_candles.into_iter().rev().take(500) { // Last 500 candles for ML training
        let timestamp_str = raw_candle["timestamp"].as_str().unwrap_or("");
        let timestamp_result = DateTime::parse_from_rfc3339(timestamp_str);

        if let Ok(timestamp_parsed) = timestamp_result {
            let timestamp = timestamp_parsed.with_timezone(&Utc);

            let candle = CandleData {
                timestamp,
                open: raw_candle["open"].as_f64().unwrap_or(0.0),
                high: raw_candle["high"].as_f64().unwrap_or(0.0),
                low: raw_candle["low"].as_f64().unwrap_or(0.0),
                close: raw_candle["close"].as_f64().unwrap_or(0.0),
                volume: raw_candle["volume"].as_u64().unwrap_or(0),
            };
            candles.push(candle);
        }
    }

    // Sort by timestamp
    candles.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));

    Ok(candles)
}
