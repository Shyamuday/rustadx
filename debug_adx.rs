use std::collections::HashMap;

// Simple ADX calculation for debugging
fn calculate_adx_debug(highs: &[f64], lows: &[f64], closes: &[f64], period: usize) -> Vec<f64> {
    if highs.len() < period + 1 {
        return Vec::new();
    }
    
    let mut true_ranges = Vec::new();
    let mut plus_dm = Vec::new();
    let mut minus_dm = Vec::new();
    
    // Calculate True Range and Directional Movement
    for i in 1..highs.len() {
        let tr = (highs[i] - lows[i])
            .max((highs[i] - closes[i-1]).abs())
            .max((lows[i] - closes[i-1]).abs());
        true_ranges.push(tr);
        
        let high_diff = highs[i] - highs[i-1];
        let low_diff = lows[i-1] - lows[i];
        
        if high_diff > low_diff && high_diff > 0.0 {
            plus_dm.push(high_diff);
            minus_dm.push(0.0);
        } else if low_diff > high_diff && low_diff > 0.0 {
            plus_dm.push(0.0);
            minus_dm.push(low_diff);
        } else {
            plus_dm.push(0.0);
            minus_dm.push(0.0);
        }
    }
    
    if true_ranges.len() < period {
        return Vec::new();
    }
    
    // Calculate smoothed values
    let mut smoothed_tr = true_ranges[..period].iter().sum::<f64>();
    let mut smoothed_plus_dm = plus_dm[..period].iter().sum::<f64>();
    let mut smoothed_minus_dm = minus_dm[..period].iter().sum::<f64>();
    
    let mut adx_values = Vec::new();
    
    for i in period..true_ranges.len() {
        // Smoothed values using Wilder's smoothing
        smoothed_tr = (smoothed_tr * (period - 1) as f64 + true_ranges[i]) / period as f64;
        smoothed_plus_dm = (smoothed_plus_dm * (period - 1) as f64 + plus_dm[i]) / period as f64;
        smoothed_minus_dm = (smoothed_minus_dm * (period - 1) as f64 + minus_dm[i]) / period as f64;
        
        // Calculate DI values
        let plus_di = if smoothed_tr > 0.0 {
            100.0 * smoothed_plus_dm / smoothed_tr
        } else {
            0.0
        };
        
        let minus_di = if smoothed_tr > 0.0 {
            100.0 * smoothed_minus_dm / smoothed_tr
        } else {
            0.0
        };
        
        // Calculate DX
        let di_sum = plus_di + minus_di;
        let dx = if di_sum > 0.0 {
            100.0 * (plus_di - minus_di).abs() / di_sum
        } else {
            0.0
        };
        
        adx_values.push(dx);
    }
    
    // Calculate ADX (smoothed DX)
    if adx_values.len() < period {
        return Vec::new();
    }
    
    let mut adx = adx_values[..period].iter().sum::<f64>() / period as f64;
    let mut final_adx = vec![adx];
    
    for i in period..adx_values.len() {
        adx = (adx * (period - 1) as f64 + adx_values[i]) / period as f64;
        final_adx.push(adx);
    }
    
    final_adx
}

fn main() {
    // Test with some sample data - need more data points for ADX calculation
    let highs = vec![100.0, 102.0, 101.0, 103.0, 105.0, 104.0, 106.0, 108.0, 107.0, 109.0, 111.0, 110.0, 112.0, 114.0, 113.0, 115.0, 117.0, 116.0, 118.0, 120.0, 119.0, 121.0, 123.0, 122.0, 124.0, 126.0, 125.0, 127.0, 129.0, 128.0];
    let lows = vec![99.0, 100.0, 100.0, 101.0, 102.0, 103.0, 104.0, 105.0, 106.0, 107.0, 108.0, 109.0, 110.0, 111.0, 112.0, 113.0, 114.0, 115.0, 116.0, 117.0, 118.0, 119.0, 120.0, 121.0, 122.0, 123.0, 124.0, 125.0, 126.0, 127.0];
    let closes = vec![100.0, 101.0, 102.0, 103.0, 104.0, 105.0, 106.0, 107.0, 108.0, 109.0, 110.0, 111.0, 112.0, 113.0, 114.0, 115.0, 116.0, 117.0, 118.0, 119.0, 120.0, 121.0, 122.0, 123.0, 124.0, 125.0, 126.0, 127.0, 128.0, 129.0];
    
    let adx_values = calculate_adx_debug(&highs, &lows, &closes, 14);
    
    println!("ADX Values: {:?}", adx_values);
    println!("Number of ADX values: {}", adx_values.len());
    
    if !adx_values.is_empty() {
        println!("Latest ADX: {:.2}", adx_values[adx_values.len() - 1]);
        println!("Max ADX: {:.2}", adx_values.iter().fold(0.0_f64, |a, &b| a.max(b)));
        println!("Min ADX: {:.2}", adx_values.iter().fold(f64::INFINITY, |a, &b| a.min(b)));
    }
}
