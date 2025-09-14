use crate::backtest_models::*;
use crate::data_manager::DataManager;
use crate::data_models::CandleData;
use crate::simple_adx_strategy::{SimpleADXStrategy, MarketData, TradingSignal as ADXTradingSignal};
use crate::dynamic_risk_manager::{DynamicRiskManager, DynamicLevels, MarketConditions as DynamicMarketConditions};
use crate::enhanced_error::{TradingError, ErrorContext, TradingResult};
use crate::backtest_data_loader::BacktestDataLoader;
use chrono::{Utc, DateTime, Duration, Timelike, Datelike, Weekday};
use crate::logger::LogCategory;
use serde_json;
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use uuid::Uuid;
use rayon::prelude::*;

/// 🚀 Parallel processing result structure
#[derive(Debug, Clone)]
struct SymbolProcessingResult {
    symbol: String,
    token: u64,
    signals: Vec<ADXTradingSignal>,
    candle: CandleData,
    timestamp: DateTime<Utc>,
}

/// Dynamic backtest engine that can run any strategy with detailed data capture
pub struct BacktestEngine {
    data_loader: BacktestDataLoader,
    strategy: SimpleADXStrategy,
    dynamic_risk_manager: DynamicRiskManager,
    config: BacktestConfig,
    results: BacktestResults,
    trades: Vec<CompleteTrade>,
    portfolio_history: Vec<PortfolioState>,
    current_portfolio: PortfolioState,
    open_trades: HashMap<String, CompleteTrade>,
    backtest_id: String,
    is_running: bool,
}

impl BacktestEngine {
    /// Create a new backtest engine with configuration
    pub fn new(config: BacktestConfig) -> Self {
        let backtest_id = Uuid::new_v4().to_string();
        let mut data_loader = BacktestDataLoader::new("data");
        let mut strategy = SimpleADXStrategy::new();
        let dynamic_risk_manager = DynamicRiskManager::new();
        
        // Load token mapping for backtest
        if let Err(e) = data_loader.load_token_mapping() {
            crate::trading_warn!(LogCategory::Backtest, "⚠️ Failed to load token mapping: {}", e);
        }
        
        // Initialize strategy with symbols from config
        let mut trading_tokens = HashMap::new();
        for symbol in &config.symbols {
            // Get token ID from data loader
            // Use centralized symbol_token_sync to get token for symbol
            if let Some(token) = crate::symbol_token_sync::get_symbol_to_token_mapping().get(symbol) {
                trading_tokens.insert(symbol.clone(), *token);
            } else {
                crate::trading_warn!(LogCategory::Backtest, "⚠️ Token not found for symbol: {}", symbol);
            }
        }
        strategy.initialize_with_tokens(trading_tokens);
        
        let initial_portfolio = PortfolioState {
            timestamp: config.start_date,
            cash: config.initial_capital,
            total_value: config.initial_capital,
            open_positions: Vec::new(),
            daily_pnl: 0.0,
            cumulative_pnl: 0.0,
            drawdown: 0.0,
            drawdown_percentage: 0.0,
            margin_used: 0.0,
            available_margin: config.initial_capital,
            risk_metrics: RiskMetrics {
                var_95: 0.0,
                var_99: 0.0,
                expected_shortfall: 0.0,
                maximum_leverage: 1.0,
                current_leverage: 0.0,
                portfolio_beta: 0.0,
                portfolio_volatility: 0.0,
                correlation_risk: 0.0,
            },
        };
        
        let results = BacktestResults {
            backtest_id: backtest_id.clone(),
            strategy_name: config.strategy_name.clone(),
            start_time: config.start_date,
            end_time: config.end_date,
            total_trades: 0,
            winning_trades: 0,
            losing_trades: 0,
            win_rate: 0.0,
            total_pnl: 0.0,
            total_commission: 0.0,
            net_pnl: 0.0,
            gross_profit: 0.0,
            gross_loss: 0.0,
            profit_factor: 0.0,
            average_win: 0.0,
            average_loss: 0.0,
            largest_win: 0.0,
            largest_loss: 0.0,
            max_drawdown: 0.0,
            max_drawdown_percentage: 0.0,
            max_consecutive_wins: 0,
            max_consecutive_losses: 0,
            average_trade_duration_minutes: 0.0,
            sharpe_ratio: 0.0,
            sortino_ratio: 0.0,
            calmar_ratio: 0.0,
            risk_reward_ratio: 0.0,
            expectancy: 0.0,
            recovery_factor: 0.0,
            trades_per_day: 0.0,
            symbols_traded: config.symbols.clone(),
            monthly_returns: HashMap::new(),
            daily_returns: Vec::new(),
            trade_analysis: TradeAnalysis {
                best_trading_hour: 0,
                worst_trading_hour: 0,
                best_trading_day: "UNKNOWN".to_string(),
                worst_trading_day: "UNKNOWN".to_string(),
                most_profitable_symbol: "UNKNOWN".to_string(),
                least_profitable_symbol: "UNKNOWN".to_string(),
                average_winning_trade_duration: 0.0,
                average_losing_trade_duration: 0.0,
                signal_accuracy: HashMap::new(),
                exit_reason_analysis: HashMap::new(),
                volatility_analysis: VolatilityAnalysis {
                    low_volatility_trades: TradeStats {
                        count: 0,
                        win_rate: 0.0,
                        average_pnl: 0.0,
                        total_pnl: 0.0,
                        average_duration: 0.0,
                    },
                    medium_volatility_trades: TradeStats {
                        count: 0,
                        win_rate: 0.0,
                        average_pnl: 0.0,
                        total_pnl: 0.0,
                        average_duration: 0.0,
                    },
                    high_volatility_trades: TradeStats {
                        count: 0,
                        win_rate: 0.0,
                        average_pnl: 0.0,
                        total_pnl: 0.0,
                        average_duration: 0.0,
                    },
                },
                volume_analysis: VolumeAnalysis {
                    low_volume_trades: TradeStats {
                        count: 0,
                        win_rate: 0.0,
                        average_pnl: 0.0,
                        total_pnl: 0.0,
                        average_duration: 0.0,
                    },
                    medium_volume_trades: TradeStats {
                        count: 0,
                        win_rate: 0.0,
                        average_pnl: 0.0,
                        total_pnl: 0.0,
                        average_duration: 0.0,
                    },
                    high_volume_trades: TradeStats {
                        count: 0,
                        win_rate: 0.0,
                        average_pnl: 0.0,
                        total_pnl: 0.0,
                        average_duration: 0.0,
                    },
                },
            },
            performance_metrics: PerformanceMetrics {
                total_return: 0.0,
                annualized_return: 0.0,
                volatility: 0.0,
                sharpe_ratio: 0.0,
                sortino_ratio: 0.0,
                calmar_ratio: 0.0,
                max_drawdown: 0.0,
                max_drawdown_duration_days: 0,
                var_95: 0.0,
                var_99: 0.0,
                cvar_95: 0.0,
                cvar_99: 0.0,
                skewness: 0.0,
                kurtosis: 0.0,
                information_ratio: 0.0,
                treynor_ratio: 0.0,
                jensen_alpha: 0.0,
                beta: 0.0,
            },
            created_at: Utc::now(),
        };
        
        Self {
            data_loader,
            strategy,
            dynamic_risk_manager,
            config,
            results,
            trades: Vec::new(),
            portfolio_history: vec![initial_portfolio.clone()],
            current_portfolio: initial_portfolio,
            open_trades: HashMap::new(),
            backtest_id,
            is_running: false,
        }
    }
    
    /// Run the complete backtest
    pub async fn run_backtest(&mut self) -> TradingResult<BacktestResults> {
        crate::trading_info!(LogCategory::Backtest, "🚀 Starting backtest: {} from {} to {}", 
              self.config.strategy_name, 
              self.config.start_date.format("%Y-%m-%d %H:%M:%S"),
              self.config.end_date.format("%Y-%m-%d %H:%M:%S"));
        
        self.is_running = true;
        
        // 🔥 FIRST: Discover available symbols if config has empty symbol list
        if self.config.symbols.is_empty() {
            crate::trading_info!(LogCategory::Backtest, "🔍 No symbols specified, discovering available symbols with historical data...");
            let available_symbols = self.data_loader.discover_available_symbols()?;
            crate::trading_info!(LogCategory::Backtest, "✅ Discovered {} symbols with historical data", available_symbols.len());
            
            // Update config with discovered symbols
            self.config.symbols = available_symbols.clone();
            
            // Re-initialize strategy with discovered symbols
            let mut trading_tokens = HashMap::new();
            for symbol in &available_symbols {
                if let Some(token) = crate::symbol_token_sync::get_symbol_to_token_mapping().get(symbol) {
                    trading_tokens.insert(symbol.clone(), *token);
                } else {
                    crate::trading_warn!(LogCategory::Backtest, "⚠️ Token not found for discovered symbol: {}", symbol);
                }
            }
            self.strategy.initialize_with_tokens(trading_tokens);
            crate::trading_info!(LogCategory::Backtest, "🚀 Re-initialized strategy with {} discovered symbols", available_symbols.len());
        }
        
        // 🚀 STEP 3: Auto-discover actual data range from available data
        crate::trading_info!(LogCategory::Backtest, "🔍 Auto-discovering actual data range from files...");
        let actual_range = self.discover_actual_data_range()?;
        if let Some((actual_start, actual_end)) = actual_range {
            crate::trading_info!(LogCategory::Backtest, "📅 Discovered data range: {} to {} ({} days)", 
                  actual_start.format("%Y-%m-%d %H:%M"), actual_end.format("%Y-%m-%d %H:%M"),
                  (actual_end - actual_start).num_days());
            self.config.start_date = actual_start;
            self.config.end_date = actual_end;
        } else {
            crate::trading_warn!(LogCategory::Backtest, "⚠️ Could not discover data range, using configured dates");
        }

        // Load historical data for all symbols
        crate::trading_info!(LogCategory::Backtest, "📂 Loading historical data for {} symbols", self.config.symbols.len());
        match self.load_historical_data().await {
            Ok(_) => crate::trading_info!(LogCategory::Backtest, "✅ Historical data loading completed"),
            Err(e) => {
                crate::trading_error!(LogCategory::Backtest, "❌ Historical data loading failed: {}", e);
                return Err(e);
            }
        }
        
        // Run backtest simulation
        self.run_simulation().await?;
        
        // Calculate final results
        self.calculate_final_results();
        
        // Save results to JSON file
        self.save_results_to_file().await?;
        
        crate::trading_info!(LogCategory::Backtest, "✅ Backtest completed successfully");
        crate::trading_info!(LogCategory::Backtest, "📊 Total trades: {}", self.results.total_trades);
        crate::trading_info!(LogCategory::Backtest, "💰 Net PnL: {:.2}", self.results.net_pnl);
        crate::trading_info!(LogCategory::Backtest, "📈 Win rate: {:.2}%", self.results.win_rate);
        
        Ok(self.results.clone())
    }
    
    /// Load historical data for all symbols using the backtest data loader
    async fn load_historical_data(&mut self) -> TradingResult<()> {
        crate::trading_info!(LogCategory::Backtest, "📊 Loading historical data for backtest...");
        crate::trading_info!(LogCategory::Backtest, "🔍 Processing {} symbols (showing first 5): {:?}", 
              self.config.symbols.len(), 
              &self.config.symbols[..std::cmp::min(5, self.config.symbols.len())]);
        
        // Get data statistics first
        crate::trading_info!(LogCategory::Backtest, "📊 Getting data statistics...");
        let stats = self.data_loader.get_data_stats()?;
        crate::trading_info!(LogCategory::Backtest, "📊 Data statistics completed, printing summary...");
        stats.print_summary();
        crate::trading_info!(LogCategory::Backtest, "📊 Starting individual symbol data loading...");
        
        let mut loaded_count = 0;
        let mut failed_count = 0;
        
        // ⚡ TESTING: Limit to first 10 symbols for faster testing
        let symbols_to_process = &self.config.symbols[..std::cmp::min(10, self.config.symbols.len())];
        crate::trading_info!(LogCategory::Backtest, "⚡ TESTING MODE: Processing only {} symbols for performance", symbols_to_process.len());
        
        for (index, symbol) in symbols_to_process.iter().enumerate() {
            crate::trading_info!(LogCategory::Backtest, "📈 [{}/{}] Loading data for symbol: {}", index + 1, symbols_to_process.len(), symbol);
            
            // Load 1H candles using the backtest data loader
            let hourly_candles = self.data_loader.load_1h_candles(
                symbol, 
                Some(self.config.start_date), 
                Some(self.config.end_date)
            )?;
            
            if hourly_candles.is_empty() {
                crate::trading_warn!(LogCategory::Backtest, "⚠️ No historical data found for {}", symbol);
                failed_count += 1;
                continue;
            }
            
            crate::trading_info!(LogCategory::Backtest, "✅ Loaded {} hourly candles for {}", hourly_candles.len(), symbol);
            loaded_count += 1;
            
            // Debug: Show first few candles
            if hourly_candles.len() > 0 {
                let first_candle = &hourly_candles[0];
                crate::trading_info!(LogCategory::Backtest, "   First candle: {} O:{:.2} H:{:.2} L:{:.2} C:{:.2} V:{}", 
                    first_candle.timestamp.format("%Y-%m-%d %H:%M"), 
                    first_candle.open, first_candle.high, first_candle.low, first_candle.close, first_candle.volume);
                    
                if hourly_candles.len() > 1 {
                    let last_candle = &hourly_candles[hourly_candles.len() - 1];
                    crate::trading_info!(LogCategory::Backtest, "   Last candle: {} O:{:.2} H:{:.2} L:{:.2} C:{:.2} V:{}", 
                        last_candle.timestamp.format("%Y-%m-%d %H:%M"), 
                        last_candle.open, last_candle.high, last_candle.low, last_candle.close, last_candle.volume);
                }
            }
        }
        
        crate::trading_info!(LogCategory::Backtest, "📊 Data loading summary: {} loaded, {} failed", loaded_count, failed_count);
        
        if loaded_count == 0 {
            return Err(TradingError::DataError {
                message: "No historical data could be loaded for any symbols".to_string(),
                context: ErrorContext::new("load_historical_data", "backtest_engine"),
            });
        }
        
        Ok(())
    }
    
    /// Run the main backtest simulation
    async fn run_simulation(&mut self) -> TradingResult<()> {
        let mut current_time = self.config.start_date;
        let mut last_daily_update = current_time.date_naive();
        
        crate::trading_info!(LogCategory::Backtest, "🚀 Starting simulation loop from {} to {}", 
              current_time.format("%Y-%m-%d %H:%M"), self.config.end_date.format("%Y-%m-%d %H:%M"));
        crate::trading_info!(LogCategory::Backtest, "📊 Processing {} symbols: {:?}", 
              self.config.symbols.len(), &self.config.symbols[..std::cmp::min(5, self.config.symbols.len())]);
        
        let mut iteration_count = 0;
        let total_hours = (self.config.end_date - self.config.start_date).num_hours();
        
        while current_time < self.config.end_date && self.is_running {
            iteration_count += 1;
            
            // Log every 50 iterations to track progress
            if iteration_count % 50 == 0 || iteration_count <= 5 {
                crate::trading_info!(LogCategory::Backtest, "⏰ Iteration #{} - Processing time: {} ({:.1}% complete)", 
                      iteration_count, current_time.format("%Y-%m-%d %H:%M"), 
                      (iteration_count as f64 / total_hours as f64) * 100.0);
            }
            
            // 🚀 PARALLEL PROCESSING: Process all symbols simultaneously for this time period
            let symbols = self.config.symbols.clone();
            
            crate::trading_debug!(LogCategory::Backtest, "🔄 Processing {} symbols at {}", 
                  symbols.len(), current_time.format("%H:%M"));
            
            // 🚀 PARALLEL PROCESSING: Collect symbol processing results, gracefully skipping symbols with missing data
            let symbol_results: Vec<SymbolProcessingResult> = symbols
                .par_iter()
                .filter_map(|symbol| {
                    if let Some(token) = self.strategy.get_instrument_token(symbol) {
                        self.process_symbol_at_time_parallel(symbol, token, current_time)
                    } else {
                        crate::trading_debug!(LogCategory::Backtest, "⏭️ Skipping {} at {} - no token mapping", symbol, current_time.format("%Y-%m-%d %H:%M"));
                        None
                    }
                })
                .collect();
            
            // Apply results sequentially to maintain portfolio state consistency
            crate::trading_debug!(LogCategory::Backtest, "📥 Processing {} symbol results", symbol_results.len());
            
            for result in symbol_results {
                match self.apply_symbol_result(result, current_time).await {
                    Ok(_) => {},
                    Err(e) => {
                        crate::trading_error!(LogCategory::Backtest, "❌ Error applying symbol result: {}", e);
                        return Err(e);
                    }
                }
            }
            
            // Update portfolio state
            self.update_portfolio_state(current_time);
            
            // Daily portfolio update
            if current_time.date_naive() != last_daily_update {
                self.update_daily_portfolio(current_time);
                last_daily_update = current_time.date_naive();
            }
            
            // Move to next time period (1 hour for hourly backtest)
            let previous_time = current_time;
            current_time = current_time + Duration::hours(1);
            
            crate::trading_debug!(LogCategory::Backtest, "⏭️ Time advanced from {} to {}", 
                  previous_time.format("%H:%M"), current_time.format("%H:%M"));
            
            // Progress logging every 6 hours
            if current_time.hour() % 6 == 0 && current_time.minute() == 0 && current_time.second() == 0 {
                let progress = ((current_time - self.config.start_date).num_hours() as f64 / 
                              (self.config.end_date - self.config.start_date).num_hours() as f64) * 100.0;
                crate::trading_info!(LogCategory::Backtest, "📊 Backtest progress: {:.1}% - Time: {} - PnL: ₹{:.2} - Open trades: {}", 
                      progress, current_time.format("%Y-%m-%d %H:%M"), 
                      self.current_portfolio.cumulative_pnl, self.open_trades.len());
            }
        }
        
        crate::trading_info!(LogCategory::Backtest, "✅ Simulation loop completed after {} iterations", iteration_count);
        crate::trading_info!(LogCategory::Backtest, "📊 Final time: {} - Total trades executed: {}", 
              current_time.format("%Y-%m-%d %H:%M"), self.trades.len());
        
        // Close all remaining open trades
        if !self.open_trades.is_empty() {
            crate::trading_info!(LogCategory::Backtest, "🔒 Closing {} remaining open trades", self.open_trades.len());
        }
        self.close_all_open_trades().await?;
        
        Ok(())
    }


    /// 🚀 Process symbol in parallel (pure computation, no state mutation)
    fn process_symbol_at_time_parallel(&self, symbol: &str, token: u64, current_time: DateTime<Utc>) -> Option<SymbolProcessingResult> {
        // Get candle data for this time
        let candle = self.get_candle_at_time(symbol, current_time);
        if candle.is_none() {
            // ⚠️ GRACEFUL SKIP: No data available for this symbol at this time - continue with other symbols
            crate::trading_debug!(LogCategory::Backtest, "⏭️ Skipping {} at {} - no candle data available", symbol, current_time.format("%Y-%m-%d %H:%M"));
            return None;
        }
        let candle = candle.unwrap();
        
        // Convert to market data for strategy
        let market_data = MarketData::from(&candle);
        
        // Generate signals (read-only operations on strategy)
        let signals = match self.strategy.generate_signals_parallel(&market_data, symbol) {
            Ok(sigs) => sigs,
            Err(e) => {
                crate::trading_debug!(LogCategory::Backtest, "⏭️ Skipping {} at {} - strategy error: {}", symbol, current_time.format("%Y-%m-%d %H:%M"), e);
                return None;
            }
        };
        
        Some(SymbolProcessingResult {
            symbol: symbol.to_string(),
            token,
            signals,
            candle,
            timestamp: current_time,
        })
    }

    /// 🔍 Auto-discover actual data range from available historical files
    fn discover_actual_data_range(&self) -> TradingResult<Option<(DateTime<Utc>, DateTime<Utc>)>> {
        use std::fs;
        use std::path::Path;
        
        let historical_dir = format!("{}/historical", self.data_loader.get_data_directory());
        let historical_path = Path::new(&historical_dir);
        
        if !historical_path.exists() {
            return Ok(None);
        }
        
        let mut global_start: Option<DateTime<Utc>> = None;
        let mut global_end: Option<DateTime<Utc>> = None;
        let mut files_checked = 0;
        
        // Check first few symbols to discover range (don't need to check all 827)
        for symbol in self.config.symbols.iter().take(5) {
            let file_path = historical_path.join(format!("{}_1h_candles.json", symbol));
            
            if file_path.exists() {
                if let Ok(content) = fs::read_to_string(&file_path) {
                    if let Ok(candles) = serde_json::from_str::<Vec<crate::data_models::CandleData>>(&content) {
                        if !candles.is_empty() {
                            let file_start = candles[0].timestamp;
                            let file_end = candles[candles.len() - 1].timestamp;
                            
                            global_start = Some(global_start.map_or(file_start, |gs| gs.min(file_start)));
                            global_end = Some(global_end.map_or(file_end, |ge| ge.max(file_end)));
                            files_checked += 1;
                        }
                    }
                }
            }
        }
        
        crate::trading_info!(LogCategory::Backtest, "🔍 Checked {} files for data range discovery", files_checked);
        
        if let (Some(start), Some(end)) = (global_start, global_end) {
            Ok(Some((start, end)))
        } else {
            Ok(None)
        }
    }

    /// 🚀 Apply symbol processing result to portfolio (sequential, state-mutating)
    async fn apply_symbol_result(&mut self, result: SymbolProcessingResult, current_time: DateTime<Utc>) -> TradingResult<()> {
        // Process signals sequentially to maintain state consistency
        for signal in result.signals {
            if let Err(e) = self.process_signal(signal, &result.symbol, result.token, &result.candle, current_time).await {
                crate::trading_warn!(LogCategory::Backtest, "Failed to process signal for {}: {}", result.symbol, e);
            }
        }
        
        // Update existing open trades
        if let Err(e) = self.update_open_trades(&result.symbol, result.token, &result.candle, current_time).await {
            crate::trading_warn!(LogCategory::Backtest, "Failed to update trades for {}: {}", result.symbol, e);
        }
        
        Ok(())
    }
    
    /// Process a specific symbol at a specific time
    async fn process_symbol_at_time(&mut self, symbol: &str, token: u64, current_time: DateTime<Utc>) -> TradingResult<()> {
        // Get candle data for this time
        let candle = self.get_candle_at_time(symbol, current_time);
        if candle.is_none() {
            return Ok(());
        }
        let candle = candle.unwrap();
        
        // Convert to market data for strategy
        let market_data = MarketData::from(&candle);
        
        // Add market data to strategy
        self.strategy.add_market_data(symbol, market_data);
        
        // Generate signals
        let signals = self.strategy.generate_signals(symbol);
        
        // Process signals
        for signal in signals {
            self.process_signal(signal, symbol, token, &candle, current_time).await?;
        }
        
        // Update existing open trades
        self.update_open_trades(symbol, token, &candle, current_time).await?;
        
        Ok(())
    }
    
    /// Get candle data at specific time using backtest data loader
    fn get_candle_at_time(&self, symbol: &str, time: DateTime<Utc>) -> Option<CandleData> {
        // Load candles for the symbol (this is cached in practice)
        match self.data_loader.load_1h_candles(symbol, None, None) {
            Ok(hourly_candles) => {
                // Find the candle closest to the requested time
                hourly_candles.iter()
                    .filter(|c| c.timestamp <= time)
                    .max_by_key(|c| c.timestamp)
                    .cloned()
            }
            Err(_) => None,
        }
    }
    
    /// Process a trading signal
    async fn process_signal(&mut self, signal: ADXTradingSignal, symbol: &str, token: u64, 
                           candle: &CandleData, current_time: DateTime<Utc>) -> TradingResult<()> {
        if signal.confidence < 0.6 {
            return Ok(());
        }
        
        // Check if we can open a new trade
        if self.open_trades.len() >= self.config.max_open_trades as usize {
            return Ok(());
        }
        
        // Check if we already have an open position for this symbol
        if self.has_open_position(symbol) {
            return Ok(());
        }
        
        // Calculate position size
        let position_size = self.calculate_position_size(signal.price);
        if position_size == 0 {
            return Ok(());
        }
        
        // Create trade entry
        let trade_id = Uuid::new_v4().to_string();
        let entry = TradeEntry {
            trade_id: trade_id.clone(),
            symbol: symbol.to_string(),
            instrument_token: token,
            action: signal.action.clone(),
            entry_price: signal.price,
            entry_time: current_time,
            quantity: position_size,
            strategy_name: self.config.strategy_name.clone(),
            signal_confidence: signal.confidence,
            signal_reason: signal.metadata.get("signal_reason")
                .and_then(|v| v.as_str())
                .unwrap_or("Unknown")
                .to_string(),
            signal_metadata: signal.metadata.clone(),
            market_conditions: self.get_market_conditions(current_time, candle),
            technical_indicators: self.get_technical_indicators(symbol, &signal.metadata),
        };
        
        // Create complete trade
        let mut trade = CompleteTrade::new(trade_id.clone(), symbol.to_string(), token, entry);
        trade.commission = self.config.commission_per_trade;
        
        // Add to open trades
        self.open_trades.insert(trade_id.clone(), trade);
        
        crate::trading_info!(LogCategory::Backtest, "🎯 New trade opened: {} {} {} at {:.2} (confidence: {:.2})", 
              symbol, signal.action, position_size, signal.price, signal.confidence);
        
        Ok(())
    }
    
    /// Check if we have an open position for a symbol
    fn has_open_position(&self, symbol: &str) -> bool {
        self.open_trades.values()
            .any(|trade| trade.symbol == symbol && matches!(trade.status, TradeStatus::Open))
    }
    
    /// Calculate position size based on risk management
    fn calculate_position_size(&self, price: f64) -> u64 {
        let risk_amount = self.current_portfolio.cash * self.config.risk_per_trade;
        let stop_loss_amount = price * self.config.stop_loss_percentage;
        let position_size = (risk_amount / stop_loss_amount) as u64;
        
        // Apply maximum position size limit
        let max_position_value = self.config.max_position_size;
        let max_position_size = (max_position_value / price) as u64;
        
        position_size.min(max_position_size).min(1000) // Cap at 1000 shares
    }
    
    /// Update existing open trades
    async fn update_open_trades(&mut self, symbol: &str, token: u64, candle: &CandleData, 
                               current_time: DateTime<Utc>) -> TradingResult<()> {
        let mut trades_to_close = Vec::new();
        
        // First pass: collect trades to close
        for (trade_id, trade) in self.open_trades.iter() {
            if trade.symbol == symbol && matches!(trade.status, TradeStatus::Open) {
                // Check for exit conditions
                if let Some(_exit_reason) = self.check_exit_conditions(trade, candle, current_time) {
                    trades_to_close.push(trade_id.clone());
                }
            }
        }
        
        // Second pass: update max profit/loss and close trades
        for (trade_id, trade) in self.open_trades.iter_mut() {
            if trade.symbol == symbol && matches!(trade.status, TradeStatus::Open) {
                // Update max profit/loss
                trade.update_max_profit_loss(candle.close);
            }
        }
        
        // Close trades that met exit conditions
        for trade_id in trades_to_close {
            if let Some(trade) = self.open_trades.remove(&trade_id) {
                self.close_trade(trade, current_time).await?;
            }
        }
        
        Ok(())
    }
    
    /// Check exit conditions for a trade
    fn check_exit_conditions(&self, trade: &CompleteTrade, candle: &CandleData, 
                            current_time: DateTime<Utc>) -> Option<String> {
        if let Some(entry) = &trade.entry {
            let current_price = candle.close;
            let price_diff = if entry.action == "BUY" {
                current_price - entry.entry_price
            } else {
                entry.entry_price - current_price
            };
            
            let pnl_percentage = (price_diff / entry.entry_price) * 100.0;
            
            // Take profit condition
            if pnl_percentage >= self.config.take_profit_percentage * 100.0 {
                return Some("TAKE_PROFIT".to_string());
            }
            
            // Stop loss condition
            if pnl_percentage <= -self.config.stop_loss_percentage * 100.0 {
                return Some("STOP_LOSS".to_string());
            }
            
            // Time-based exit (e.g., end of trading day)
            if self.should_exit_at_end_of_day(current_time) {
                return Some("END_OF_DAY".to_string());
            }
            
            // Generate new signal for exit
            if let Some(exit_signal) = self.generate_exit_signal(trade, candle) {
                if exit_signal.confidence > 0.6 {
                    return Some("SIGNAL_EXIT".to_string());
                }
            }
        }
        
        None
    }
    
    /// Check if we should exit at end of trading day
    fn should_exit_at_end_of_day(&self, current_time: DateTime<Utc>) -> bool {
        let hour = current_time.hour();
        let minute = current_time.minute();
        
        // Exit at 3:30 PM (market close)
        hour == 15 && minute >= 30
    }
    
    /// Generate exit signal based on strategy
    fn generate_exit_signal(&self, trade: &CompleteTrade, candle: &CandleData) -> Option<ADXTradingSignal> {
        // This is a simplified exit signal generation
        // In a real implementation, you'd use the strategy to generate exit signals
        None
    }
    
    /// Close a trade
    async fn close_trade(&mut self, mut trade: CompleteTrade, current_time: DateTime<Utc>) -> TradingResult<()> {
        if let Some(entry) = &trade.entry {
            // Get current price (simplified - in real implementation, get from candle data)
            let current_price = entry.entry_price; // This should be the actual current price
            
            let exit = TradeExit {
                trade_id: trade.trade_id.clone(),
                exit_price: current_price,
                exit_time: current_time,
                exit_reason: "SIGNAL_EXIT".to_string(), // This should be the actual exit reason
                exit_metadata: HashMap::new(),
                market_conditions: self.get_market_conditions(current_time, &CandleData {
                    timestamp: current_time,
                    open: current_price,
                    high: current_price,
                    low: current_price,
                    close: current_price,
                    volume: 0,
                }),
                technical_indicators: TechnicalIndicators::default(),
            };
            
            trade.close_trade(exit);
            
            // Add to completed trades
            let symbol = trade.symbol.clone();
            let pnl = trade.pnl.unwrap_or(0.0);
            self.trades.push(trade);
            
            crate::trading_info!(LogCategory::Backtest, "🔚 Trade closed: {} - PnL: {:.2}", symbol, pnl);
        }
        
        Ok(())
    }
    
    /// Close all remaining open trades
    async fn close_all_open_trades(&mut self) -> TradingResult<()> {
        let mut trades_to_close = Vec::new();
        
        for (trade_id, trade) in self.open_trades.iter() {
            trades_to_close.push(trade_id.clone());
        }
        
        for trade_id in trades_to_close {
            if let Some(trade) = self.open_trades.remove(&trade_id) {
                self.close_trade(trade, self.config.end_date).await?;
            }
        }
        
        Ok(())
    }
    
    /// Get market conditions at a specific time
    fn get_market_conditions(&self, time: DateTime<Utc>, candle: &CandleData) -> MarketConditions {
        let is_market_open = self.is_market_hours(time);
        
        // Calculate volatility (simplified)
        let volatility = (candle.high - candle.low) / candle.close * 100.0; // Convert to percentage
        
        // Determine market sentiment based on price action
        let market_sentiment = if volatility > 3.0 {
            "VOLATILE".to_string()
        } else if candle.close > candle.open {
            "BULLISH".to_string()
        } else {
            "BEARISH".to_string()
        };
        
        // Determine trend direction
        let trend_direction = if candle.close > candle.open {
            "UP".to_string()
        } else {
            "DOWN".to_string()
        };
        
        // Determine volume profile
        let volume_profile = if candle.volume > 1000000 {
            "HIGH".to_string()
        } else if candle.volume < 100000 {
            "LOW".to_string()
        } else {
            "NORMAL".to_string()
        };
        
        MarketConditions {
            market_hour: time.hour() as u8,
            market_minute: time.minute() as u8,
            is_market_open,
            volatility,
            volume_ratio: 1.0,
            trend_direction,
            market_sentiment,
        }
    }
    
    /// Get technical indicators for a symbol
    fn get_technical_indicators(&self, symbol: &str, metadata: &HashMap<String, serde_json::Value>) -> TechnicalIndicators {
        let mut indicators = TechnicalIndicators::default();
        
        // Extract indicators from metadata
        if let Some(adx) = metadata.get("adx").and_then(|v| v.as_f64()) {
            indicators.adx = Some(adx);
        }
        if let Some(rsi) = metadata.get("rsi").and_then(|v| v.as_f64()) {
            indicators.rsi = Some(rsi);
        }
        if let Some(sma20) = metadata.get("sma20").and_then(|v| v.as_f64()) {
            indicators.sma_20 = Some(sma20);
        }
        if let Some(sma50) = metadata.get("sma50").and_then(|v| v.as_f64()) {
            indicators.sma_50 = Some(sma50);
        }
        
        indicators
    }
    
    /// Check if time is within market hours
    fn is_market_hours(&self, time: DateTime<Utc>) -> bool {
        let weekday = time.weekday();
        if weekday == Weekday::Sat || weekday == Weekday::Sun {
            return false;
        }
        
        let hour = time.hour();
        let minute = time.minute();
        
        // Market hours: 9:15 AM to 3:30 PM
        if hour < 9 || hour > 15 {
            return false;
        }
        if hour == 9 && minute < 15 {
            return false;
        }
        if hour == 15 && minute > 30 {
            return false;
        }
        
        true
    }
    
    /// Update portfolio state
    fn update_portfolio_state(&mut self, current_time: DateTime<Utc>) {
        self.current_portfolio.timestamp = current_time;
        
        // Calculate current portfolio value
        let mut total_value = self.current_portfolio.cash;
        let mut open_positions = Vec::new();
        
        for trade in self.open_trades.values() {
            if matches!(trade.status, TradeStatus::Open) {
                open_positions.push(trade.clone());
                // Add unrealized PnL to total value
                if let Some(pnl) = trade.pnl {
                    total_value += pnl;
                }
            }
        }
        
        self.current_portfolio.total_value = total_value;
        self.current_portfolio.open_positions = open_positions;
        
        // Calculate PnL
        let initial_value = self.config.initial_capital;
        self.current_portfolio.cumulative_pnl = total_value - initial_value;
        
        // Calculate drawdown
        let peak_value = self.portfolio_history.iter()
            .map(|p| p.total_value)
            .fold(initial_value, f64::max);
        
        self.current_portfolio.drawdown = peak_value - total_value;
        self.current_portfolio.drawdown_percentage = if peak_value > 0.0 {
            (self.current_portfolio.drawdown / peak_value) * 100.0
        } else {
            0.0
        };
    }
    
    /// Update daily portfolio
    fn update_daily_portfolio(&mut self, current_time: DateTime<Utc>) {
        let daily_pnl = self.current_portfolio.cumulative_pnl - 
            self.portfolio_history.last().map(|p| p.cumulative_pnl).unwrap_or(0.0);
        
        self.current_portfolio.daily_pnl = daily_pnl;
        
        // Add to portfolio history
        self.portfolio_history.push(self.current_portfolio.clone());
        
        // Add to daily returns
        let daily_return = DailyReturn {
            date: current_time.format("%Y-%m-%d").to_string(),
            pnl: daily_pnl,
            trades: self.trades.len() as u32,
            win_rate: self.calculate_win_rate(),
            cumulative_pnl: self.current_portfolio.cumulative_pnl,
        };
        
        self.results.daily_returns.push(daily_return);
    }
    
    /// Calculate win rate
    fn calculate_win_rate(&self) -> f64 {
        if self.trades.is_empty() {
            return 0.0;
        }
        
        let winning_trades = self.trades.iter()
            .filter(|t| t.pnl.unwrap_or(0.0) > 0.0)
            .count();
        
        (winning_trades as f64 / self.trades.len() as f64) * 100.0
    }
    
    /// Calculate final results
    fn calculate_final_results(&mut self) {
        self.results.total_trades = self.trades.len() as u32;
        
        if self.trades.is_empty() {
            return;
        }
        
        let winning_trades = self.trades.iter()
            .filter(|t| t.pnl.unwrap_or(0.0) > 0.0)
            .count();
        let losing_trades = self.trades.len() - winning_trades;
        
        self.results.winning_trades = winning_trades as u32;
        self.results.losing_trades = losing_trades as u32;
        self.results.win_rate = (winning_trades as f64 / self.trades.len() as f64) * 100.0;
        
        // Calculate PnL metrics
        let total_pnl: f64 = self.trades.iter()
            .map(|t| t.pnl.unwrap_or(0.0))
            .sum();
        let total_commission: f64 = self.trades.iter()
            .map(|t| t.commission)
            .sum();
        
        self.results.total_pnl = total_pnl;
        self.results.total_commission = total_commission;
        self.results.net_pnl = total_pnl - total_commission;
        
        // Calculate profit/loss metrics
        let gross_profit: f64 = self.trades.iter()
            .filter(|t| t.pnl.unwrap_or(0.0) > 0.0)
            .map(|t| t.pnl.unwrap())
            .sum();
        let gross_loss: f64 = self.trades.iter()
            .filter(|t| t.pnl.unwrap_or(0.0) < 0.0)
            .map(|t| t.pnl.unwrap().abs())
            .sum();
        
        self.results.gross_profit = gross_profit;
        self.results.gross_loss = gross_loss;
        self.results.profit_factor = if gross_loss > 0.0 { gross_profit / gross_loss } else { 0.0 };
        
        // Calculate average win/loss
        if winning_trades > 0 {
            self.results.average_win = gross_profit / winning_trades as f64;
        }
        if losing_trades > 0 {
            self.results.average_loss = gross_loss / losing_trades as f64;
        }
        
        // Calculate largest win/loss
        self.results.largest_win = self.trades.iter()
            .map(|t| t.pnl.unwrap_or(0.0))
            .fold(0.0, f64::max);
        self.results.largest_loss = self.trades.iter()
            .map(|t| t.pnl.unwrap_or(0.0))
            .fold(0.0, f64::min);
        
        // Calculate max drawdown
        self.results.max_drawdown = self.portfolio_history.iter()
            .map(|p| p.drawdown)
            .fold(0.0, f64::max);
        self.results.max_drawdown_percentage = self.portfolio_history.iter()
            .map(|p| p.drawdown_percentage)
            .fold(0.0, f64::max);
        
        // Calculate other metrics
        self.results.expectancy = if self.results.total_trades > 0 {
            self.results.net_pnl / self.results.total_trades as f64
        } else {
            0.0
        };
        
        // Calculate trades per day
        let duration_days = (self.config.end_date - self.config.start_date).num_days() as f64;
        self.results.trades_per_day = self.results.total_trades as f64 / duration_days.max(1.0);
        
        crate::trading_info!(LogCategory::Backtest, "📊 Final results calculated:");
        crate::trading_info!(LogCategory::Backtest, "   Total trades: {}", self.results.total_trades);
        crate::trading_info!(LogCategory::Backtest, "   Win rate: {:.2}%", self.results.win_rate);
        crate::trading_info!(LogCategory::Backtest, "   Net PnL: {:.2}", self.results.net_pnl);
        crate::trading_info!(LogCategory::Backtest, "   Max drawdown: {:.2}%", self.results.max_drawdown_percentage);
    }
    
    /// Save results to JSON file
    async fn save_results_to_file(&self) -> TradingResult<()> {
        let backtest_data = BacktestData {
            config: self.config.clone(),
            results: self.results.clone(),
            trades: self.trades.clone(),
            portfolio_history: self.portfolio_history.clone(),
            status: BacktestStatus {
                backtest_id: self.backtest_id.clone(),
                status: BacktestStatusType::Completed,
                progress_percentage: 100.0,
                current_date: self.config.end_date,
                processed_trades: self.trades.len() as u32,
                current_pnl: self.results.net_pnl,
                current_drawdown: self.results.max_drawdown,
                estimated_completion: Some(self.config.end_date),
                last_update: Utc::now(),
            },
            metadata: BacktestMetadata {
                created_at: Utc::now(),
                updated_at: Utc::now(),
                version: "1.0.0".to_string(),
                data_source: "Zerodha Kite".to_string(),
                strategy_version: "1.0.0".to_string(),
                notes: Some(format!("Backtest run for {} strategy", self.config.strategy_name)),
                tags: vec!["backtest".to_string(), "automated".to_string()],
            },
        };
        
        let filename = format!("backtest_results_{}_{}.json", 
                              self.config.strategy_name, 
                              self.backtest_id);
        let filepath = Path::new("results/backtest").join(&filename);
        
        let json_data = serde_json::to_string_pretty(&backtest_data)?;
        fs::write(filepath, json_data)?;
        
        crate::trading_info!(LogCategory::Backtest, "💾 Backtest results saved to: results/backtest/{}", filename);
        Ok(())
    }
    
    /// Get current backtest status
    pub fn get_status(&self) -> BacktestStatus {
        let progress = if self.config.end_date > self.config.start_date {
            let elapsed = Utc::now() - self.config.start_date;
            let total = self.config.end_date - self.config.start_date;
            (elapsed.num_seconds() as f64 / total.num_seconds() as f64) * 100.0
        } else {
            0.0
        };
        
        BacktestStatus {
            backtest_id: self.backtest_id.clone(),
            status: if self.is_running { 
                BacktestStatusType::InProgress 
            } else { 
                BacktestStatusType::Completed 
            },
            progress_percentage: progress.min(100.0),
            current_date: Utc::now(),
            processed_trades: self.trades.len() as u32,
            current_pnl: self.current_portfolio.cumulative_pnl,
            current_drawdown: self.current_portfolio.drawdown,
            estimated_completion: if self.is_running {
                Some(self.config.end_date)
            } else {
                None
            },
            last_update: Utc::now(),
        }
    }
    
    /// Stop the backtest
    pub fn stop(&mut self) {
        self.is_running = false;
        crate::trading_info!(LogCategory::Backtest, "🛑 Backtest stopped by user");
    }
}
