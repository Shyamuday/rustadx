/// Comprehensive Backtest System
///
/// A modular, professional backtesting framework with:
/// - Clean architecture with separated concerns
/// - Parallel processing capabilities
/// - Multiple strategy support
/// - Comprehensive performance metrics
/// - Flexible data handling
/// - Professional reporting
/// - Integration with Simple ADX Strategy and Alternative Strategies

pub mod engine;
pub mod data_loader;
pub mod models;
pub mod strategy;
pub mod config;
pub mod alternative_strategies_backtest;

pub use engine::BacktestEngine;
pub use models::*;
pub use models::BacktestConfig;
pub use strategy::{BacktestStrategy, StrategyFactory, SimpleADXBacktestStrategy};
pub use alternative_strategies_backtest::{
    AlternativeStrategiesBacktestEngine,
    AlternativeStrategiesBacktestConfig,
    AlternativeStrategiesBacktestResult,
    run_alternative_strategies_backtest,
    quick_backtest_alternative_strategies,
};

/// Re-export main backtest functionality
pub use engine::run_backtest;
