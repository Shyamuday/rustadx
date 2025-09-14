#!/bin/bash

echo "🚀 Testing Minimal Backtest System with Real Data"
echo "================================================="

echo "📊 Available 1H data files:"
find data/ -name "*_1h_candles.json" | head -3

echo ""
echo "📁 Sample data file structure:"
if [ -f "data/historical/SWIGGY_1h_candles.json" ]; then
    echo "✅ Found SWIGGY_1h_candles.json"
    echo "📄 File size: $(wc -l < data/historical/SWIGGY_1h_candles.json) lines"
    echo "📊 First few lines:"
    head -5 data/historical/SWIGGY_1h_candles.json
else
    echo "❌ No 1H data files found"
fi

echo ""
echo "🎯 What the backtest system will do:"
echo "1. Scan data/ directory for symbols with 1H data"
echo "2. Load historical candles from JSON files"
echo "3. Run Simple ADX strategy on each symbol"
echo "4. Show buy/sell signals in real-time"
echo "5. Display summary results"
echo "6. Save detailed results to JSON files"

echo ""
echo "💾 Example output files that will be created:"
echo "- backtest_results_minimal_SWIGGY_$(date +%Y%m%d_%H%M%S).json"
echo "- backtest_results_minimal_BAJAJHCARE_$(date +%Y%m%d_%H%M%S).json"
echo "- backtest_results_minimal_RAMRAT_$(date +%Y%m%d_%H%M%S).json"

echo ""
echo "🚀 To run the actual backtest:"
echo "cargo run --release minimal-backtest"

echo ""
echo "📊 Expected console output:"
echo "🚀 Minimal Backtest System"
echo "=========================="
echo "📊 Found X symbols with 1H data"
echo "🔍 Backtesting: SWIGGY"
echo "📁 Loading data from: data/historical/SWIGGY_1h_candles.json"
echo "📊 Loaded XXX candles"
echo "🟢 BUY 2025-01-12T10:00:00Z @ 2500.00 (Qty: 4.00)"
echo "🔴 SELL 2025-01-12T11:00:00Z @ 2550.00 (PnL: 200.00)"
echo "📊 BACKTEST RESULTS"
echo "=================="
echo "💰 Final Capital: 105000.00"
echo "📈 Total Trades: 12"
echo "💵 Total PnL: 5000.00"
echo "🎯 Win Rate: 66.7%"
echo "💾 Results saved to: backtest_results_minimal_SWIGGY_20250112_143022.json"
echo "✅ Backtest completed!"
