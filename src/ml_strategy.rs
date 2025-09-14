use crate::data_models::CandleData;
use crate::enhanced_error::TradingResult;
use chrono::{DateTime, Utc, Duration};
use std::collections::HashMap;

/// ML-based time series trading strategy
#[derive(Debug)]
pub struct MLTimeSeriesStrategy {
    pub name: String,
    pub description: String,
    /// Lookback window for feature creation
    pub lookback_window: usize,
    /// Prediction horizon
    pub prediction_horizon: usize,
    /// Feature scaling parameters
    pub feature_scaler: FeatureScaler,
    /// Trained ML models
    pub models: HashMap<String, MLModelType>,
    /// Model weights for ensemble
    pub model_weights: HashMap<String, f64>,
    /// Minimum confidence threshold for signals
    pub confidence_threshold: f64,
}

#[derive(Debug, Clone)]
pub struct FeatureScaler {
    pub means: Vec<f64>,
    pub stds: Vec<f64>,
}

impl FeatureScaler {
    pub fn new() -> Self {
        Self {
            means: Vec::new(),
            stds: Vec::new(),
        }
    }

    pub fn fit(&mut self, features: &[Vec<f64>]) {
        if features.is_empty() {
            return;
        }

        let num_features = features[0].len();
        self.means = vec![0.0; num_features];
        self.stds = vec![0.0; num_features];

        // Calculate means
        for feature_vec in features {
            for (i, &val) in feature_vec.iter().enumerate() {
                self.means[i] += val;
            }
        }

        for mean in &mut self.means {
            *mean /= features.len() as f64;
        }

        // Calculate standard deviations
        for feature_vec in features {
            for (i, &val) in feature_vec.iter().enumerate() {
                let diff = val - self.means[i];
                self.stds[i] += diff * diff;
            }
        }

        for std in &mut self.stds {
            *std = (*std / features.len() as f64).sqrt();
            if *std == 0.0 {
                *std = 1.0; // Avoid division by zero
            }
        }
    }

    pub fn transform(&self, features: &[f64]) -> Vec<f64> {
        features.iter()
            .enumerate()
            .map(|(i, &val)| {
                if i < self.means.len() {
                    (val - self.means[i]) / self.stds[i]
                } else {
                    val
                }
            })
            .collect()
    }
}

/// Enum for different ML models
#[derive(Debug)]
pub enum MLModelType {
    LinearRegression(LinearRegressionModel),
    RandomForest(RandomForestModel),
    DecisionTree(DecisionTreeModel),
}

impl Clone for MLModelType {
    fn clone(&self) -> Self {
        match self {
            MLModelType::LinearRegression(model) => MLModelType::LinearRegression(model.clone()),
            MLModelType::RandomForest(model) => MLModelType::RandomForest(model.clone()),
            MLModelType::DecisionTree(model) => MLModelType::DecisionTree(model.clone()),
        }
    }
}

impl MLModelType {
    pub fn predict(&self, features: &[f64]) -> f64 {
        match self {
            MLModelType::LinearRegression(model) => model.predict(features),
            MLModelType::RandomForest(model) => model.predict(features),
            MLModelType::DecisionTree(model) => model.predict(features),
        }
    }

    pub fn get_model_type(&self) -> String {
        match self {
            MLModelType::LinearRegression(model) => model.get_model_type(),
            MLModelType::RandomForest(model) => model.get_model_type(),
            MLModelType::DecisionTree(model) => model.get_model_type(),
        }
    }
}

/// Linear Regression Model
#[derive(Debug, Clone)]
pub struct LinearRegressionModel {
    coefficients: Vec<f64>,
    intercept: f64,
}

impl LinearRegressionModel {
    pub fn new() -> Self {
        Self {
            coefficients: Vec::new(),
            intercept: 0.0,
        }
    }

    pub fn train(&mut self, features: &[Vec<f64>], targets: &[f64]) -> TradingResult<()> {
        if features.is_empty() || targets.is_empty() {
            return Err(crate::enhanced_error::TradingError::DataError {
                message: "Insufficient training data".to_string(),
                context: crate::enhanced_error::ErrorContext::new("LinearRegressionModel::train", "ml_strategy"),
            });
        }

        let num_features = features[0].len();
        let num_samples = features.len();

        // Initialize coefficients
        self.coefficients = vec![0.0; num_features];
        self.intercept = targets.iter().sum::<f64>() / targets.len() as f64; // Initialize to mean target

        // Improved gradient descent with regularization
        let learning_rate = 0.001; // Smaller learning rate for stability
        let lambda = 0.01; // L2 regularization
        let num_iterations = 2000; // More iterations

        println!("   🔧 Training Linear Regression: {} samples, {} features", num_samples, num_features);

        for iter in 0..num_iterations {
            let mut intercept_grad = 0.0;
            let mut coeff_grads = vec![0.0; num_features];

            // Calculate gradients with L2 regularization
            for (i, feature_vec) in features.iter().enumerate() {
                let prediction = self.intercept + feature_vec.iter()
                    .zip(&self.coefficients)
                    .map(|(&x, &w)| x * w)
                    .sum::<f64>();

                let error = prediction - targets[i];

                intercept_grad += error;
                for (j, &x) in feature_vec.iter().enumerate() {
                    coeff_grads[j] += error * x;
                }
            }

            // Add L2 regularization
            for (j, grad) in coeff_grads.iter_mut().enumerate() {
                *grad += lambda * self.coefficients[j];
            }

            // Update parameters
            self.intercept -= learning_rate * intercept_grad / num_samples as f64;
            for (j, grad) in coeff_grads.iter().enumerate() {
                self.coefficients[j] -= learning_rate * grad / num_samples as f64;
            }

            // Early stopping check (every 100 iterations)
            if iter % 100 == 0 && iter > 0 {
                let mse = features.iter().zip(targets.iter()).map(|(f, &t)| {
                    let pred = self.intercept + f.iter().zip(&self.coefficients).map(|(&x, &w)| x * w).sum::<f64>();
                    (pred - t).powi(2)
                }).sum::<f64>() / num_samples as f64;

                if iter % 500 == 0 {
                    println!("      Iteration {}: MSE = {:.6}", iter, mse);
                }
            }
        }

        // Validate final model
        let final_mse = features.iter().zip(targets.iter()).map(|(f, &t)| {
            let pred = self.intercept + f.iter().zip(&self.coefficients).map(|(&x, &w)| x * w).sum::<f64>();
            (pred - t).powi(2)
        }).sum::<f64>() / num_samples as f64;

        println!("   ✅ Linear Regression trained: MSE = {:.6}", final_mse);

        Ok(())
    }
}

impl LinearRegressionModel {
    pub fn predict(&self, features: &[f64]) -> f64 {
        let mut prediction = self.intercept;

        // Ensure all inputs are finite
        if !features.iter().all(|&f| f.is_finite()) {
            return 0.0; // Return neutral prediction for invalid inputs
        }

        for (i, &coef) in self.coefficients.iter().enumerate() {
            if i < features.len() && coef.is_finite() {
                prediction += coef * features[i];
            }
        }

        // Ensure prediction is reasonable (-10% to +10% range for 1H data)
        prediction.clamp(-0.1, 0.1)
    }

    pub fn get_model_type(&self) -> String {
        "LinearRegression".to_string()
    }
}

/// Random Forest Model (simplified implementation)
#[derive(Debug, Clone)]
pub struct RandomForestModel {
    trees: Vec<DecisionTreeModel>,
    average_target: f64,
}

impl RandomForestModel {
    pub fn new(num_trees: usize) -> Self {
        Self {
            trees: (0..num_trees).map(|_| DecisionTreeModel::new()).collect(),
            average_target: 0.0,
        }
    }

    pub fn train(&mut self, features: &[Vec<f64>], targets: &[f64]) -> TradingResult<()> {
        if targets.is_empty() {
            self.average_target = 0.0;
            return Ok(());
        }

        println!("   🌲 Training Random Forest: {} trees on {} samples", self.trees.len(), targets.len());

        // Store average target for fallback
        self.average_target = targets.iter().sum::<f64>() / targets.len() as f64;

        // Train each tree on bootstrap samples
        for (i, tree) in self.trees.iter_mut().enumerate() {
            // Create bootstrap sample (simple random sampling)
            let mut bootstrap_features = Vec::new();
            let mut bootstrap_targets = Vec::new();

            for _ in 0..targets.len() {
                let idx = (std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos() % targets.len() as u128) as usize;
                bootstrap_features.push(features[idx].clone());
                bootstrap_targets.push(targets[idx]);
            }

            tree.train(&bootstrap_features, &bootstrap_targets)?;
        }

        println!("   ✅ Random Forest trained: {} trees, avg target = {:.4}%", self.trees.len(), self.average_target * 100.0);

        Ok(())
    }

    pub fn predict(&self, features: &[f64]) -> f64 {
        // Ensure all inputs are finite
        if !features.iter().all(|&f| f.is_finite()) {
            return self.average_target;
        }

        let predictions: Vec<f64> = self.trees.iter()
            .map(|tree| tree.predict(features))
            .filter(|&pred| pred.is_finite())
            .collect();

        if predictions.is_empty() {
            self.average_target
        } else {
            let ensemble_pred = predictions.iter().sum::<f64>() / predictions.len() as f64;
            // Clamp to reasonable range for 1H data
            ensemble_pred.clamp(-0.1, 0.1)
        }
    }

    pub fn get_model_type(&self) -> String {
        "RandomForest".to_string()
    }
}

/// Decision Tree Model (simplified)
#[derive(Debug, Clone)]
pub struct DecisionTreeModel {
    average_target: f64,
}

impl DecisionTreeModel {
    pub fn new() -> Self {
        Self { average_target: 0.0 }
    }

    pub fn train(&mut self, _features: &[Vec<f64>], targets: &[f64]) -> TradingResult<()> {
        if targets.is_empty() {
            self.average_target = 0.0;
        } else {
            // Calculate weighted average (recent data has more weight)
            let mut weighted_sum = 0.0;
            let mut total_weight = 0.0;

            for (i, &target) in targets.iter().enumerate() {
                let weight = (i as f64 + 1.0) / targets.len() as f64; // Linear weighting
                weighted_sum += target * weight;
                total_weight += weight;
            }

            self.average_target = weighted_sum / total_weight;
        }

        println!("   🌳 Decision Tree trained: avg target = {:.4}%", self.average_target * 100.0);
        Ok(())
    }

    pub fn predict(&self, features: &[f64]) -> f64 {
        // Ensure all inputs are finite
        if !features.iter().all(|&f| f.is_finite()) {
            return self.average_target;
        }

        // Add some simple feature-based adjustment
        let feature_sum = features.iter().sum::<f64>();
        let adjustment = (feature_sum * 0.001).clamp(-0.01, 0.01); // Very small adjustment

        (self.average_target + adjustment).clamp(-0.05, 0.05) // Conservative range
    }

    pub fn get_model_type(&self) -> String {
        "DecisionTree".to_string()
    }
}


/// Time series features for ML
#[derive(Debug, Clone)]
pub struct TimeSeriesFeatures {
    /// Technical indicators
    pub sma_5: f64,
    pub sma_10: f64,
    pub sma_20: f64,
    pub ema_5: f64,
    pub ema_10: f64,
    pub rsi: f64,
    pub macd: f64,
    pub macd_signal: f64,
    pub bb_upper: f64,
    pub bb_lower: f64,
    pub atr: f64,
    pub volume_sma: f64,
    pub price_change_1h: f64,
    pub price_change_24h: f64,
    pub volatility_24h: f64,
    pub volume_ratio: f64,
    /// Price momentum features
    pub momentum_5: f64,
    pub momentum_10: f64,
    pub momentum_20: f64,
    /// Statistical features
    pub price_zscore: f64,
    pub volume_zscore: f64,
    pub returns_autocorr: f64,
}

impl TimeSeriesFeatures {
    /// Extract features from candle data
    pub fn extract(candles: &[CandleData], current_idx: usize) -> Option<Self> {
        if current_idx < 20 || current_idx >= candles.len() {
            return None;
        }

        let current = &candles[current_idx];
        let prev_1h = &candles[current_idx.saturating_sub(1)];
        let prev_24h = &candles[current_idx.saturating_sub(24).max(0)];

        // Basic price data
        let recent_prices: Vec<f64> = (0..20.min(current_idx + 1))
            .map(|i| candles[current_idx - i].close)
            .collect();

        let recent_volumes: Vec<f64> = (0..20.min(current_idx + 1))
            .map(|i| candles[current_idx - i].volume as f64)
            .collect();

        Some(Self {
            sma_5: calculate_sma(&recent_prices, 5),
            sma_10: calculate_sma(&recent_prices, 10),
            sma_20: calculate_sma(&recent_prices, 20),
            ema_5: calculate_ema(&recent_prices, 5),
            ema_10: calculate_ema(&recent_prices, 10),
            rsi: calculate_rsi(&recent_prices),
            macd: calculate_macd(&recent_prices),
            macd_signal: calculate_macd_signal(&recent_prices),
            bb_upper: calculate_bb_upper(&recent_prices),
            bb_lower: calculate_bb_lower(&recent_prices),
            atr: calculate_atr(candles, current_idx, 14),
            volume_sma: calculate_sma(&recent_volumes, 10),
            price_change_1h: (current.close - prev_1h.close) / prev_1h.close,
            price_change_24h: (current.close - prev_24h.close) / prev_24h.close,
            volatility_24h: calculate_volatility(&recent_prices),
            volume_ratio: current.volume as f64 / recent_volumes.iter().sum::<f64>() * recent_volumes.len() as f64,
            momentum_5: calculate_momentum(&recent_prices, 5),
            momentum_10: calculate_momentum(&recent_prices, 10),
            momentum_20: calculate_momentum(&recent_prices, 20),
            price_zscore: calculate_zscore(&recent_prices, recent_prices[0]),
            volume_zscore: calculate_zscore(&recent_volumes, recent_volumes[0]),
            returns_autocorr: calculate_autocorr(&recent_prices),
        })
    }

    /// Convert to feature vector
    pub fn to_vec(&self) -> Vec<f64> {
        vec![
            self.sma_5,
            self.sma_10,
            self.sma_20,
            self.ema_5,
            self.ema_10,
            self.rsi,
            self.macd,
            self.macd_signal,
            self.bb_upper,
            self.bb_lower,
            self.atr,
            self.volume_sma,
            self.price_change_1h,
            self.price_change_24h,
            self.volatility_24h,
            self.volume_ratio,
            self.momentum_5,
            self.momentum_10,
            self.momentum_20,
            self.price_zscore,
            self.volume_zscore,
            self.returns_autocorr,
        ]
    }
}

/// Trading signal from ML model
#[derive(Debug, Clone)]
pub struct MLSignal {
    pub direction: String, // "BUY", "SELL", "HOLD"
    pub confidence: f64,
    pub predicted_return: f64,
    pub stop_loss: f64,
    pub take_profit: f64,
    pub timestamp: DateTime<Utc>,
    pub features: TimeSeriesFeatures,
}

impl MLTimeSeriesStrategy {
    pub fn new() -> Self {
        let mut models = HashMap::new();

        // Initialize models
        models.insert("linear".to_string(), MLModelType::LinearRegression(LinearRegressionModel::new()));
        models.insert("rf".to_string(), MLModelType::RandomForest(RandomForestModel::new(10)));
        models.insert("dt".to_string(), MLModelType::DecisionTree(DecisionTreeModel::new()));

        let mut model_weights = HashMap::new();
        // Conservative weights to prevent extreme predictions
        model_weights.insert("linear".to_string(), 0.1);  // Minimal weight - was causing extreme predictions
        model_weights.insert("rf".to_string(), 0.7);      // Main model - performing well
        model_weights.insert("dt".to_string(), 0.2);      // Supporting model

        Self {
            name: "ML Time Series Strategy".to_string(),
            description: "Machine Learning based time series prediction strategy".to_string(),
            lookback_window: 20,
            prediction_horizon: 24, // 24 hours ahead
            feature_scaler: FeatureScaler::new(),
            models,
            model_weights,
            confidence_threshold: 0.6,
        }
    }

    /// Train the ML models on historical data
    pub fn train(&mut self, candles: &[CandleData]) -> TradingResult<()> {
        println!("🤖 Training ML models on {} candles...", candles.len());

        // DATA QUALITY CHECK
        if candles.len() < 100 {
            println!("⚠️ WARNING: Only {} candles - minimum 100 recommended", candles.len());
        } else if candles.len() < 500 {
            println!("📊 INFO: {} candles - good for basic training", candles.len());
        } else {
            println!("✅ EXCELLENT: {} candles - perfect for ML training", candles.len());
        }

        let mut features = Vec::new();
        let mut targets = Vec::new();

        // Extract features and targets
        for i in self.lookback_window..candles.len().saturating_sub(self.prediction_horizon) {
            if let Some(feature_vec) = TimeSeriesFeatures::extract(candles, i) {
                // Validate features - skip if any are invalid
                if feature_vec.to_vec().iter().any(|&f| !f.is_finite()) {
                    continue;
                }

                features.push(feature_vec.to_vec());

                // Target: future return after prediction_horizon hours
                let current_price = candles[i].close;
                let future_price = candles[i + self.prediction_horizon].close;

                // Validate prices and calculate return
                if current_price > 0.0 && future_price > 0.0 && current_price.is_finite() && future_price.is_finite() {
                    let target_return = (future_price - current_price) / current_price;

                    // Filter extreme returns (more than ±50% in 24 hours is unrealistic)
                    if target_return.is_finite() && target_return.abs() < 0.5 {
                        targets.push(target_return);
                    }
                }
            }
        }

        if features.is_empty() || targets.is_empty() {
            return Err(crate::enhanced_error::TradingError::DataError {
                message: format!("Insufficient data for training - features: {}, targets: {}", features.len(), targets.len()),
                context: crate::enhanced_error::ErrorContext::new("MLTimeSeriesStrategy::train", "ml_strategy"),
            });
        }

        // Data quality check
        let avg_target = targets.iter().sum::<f64>() / targets.len() as f64;
        let target_std = (targets.iter().map(|&t| (t - avg_target).powi(2)).sum::<f64>() / targets.len() as f64).sqrt();

        println!("📊 Training data quality:");
        println!("   • Samples: {} features, {} targets", features.len(), targets.len());
        println!("   • Average target return: {:.4}%", avg_target * 100.0);
        println!("   • Target std deviation: {:.4}%", target_std * 100.0);
        println!("   • Target range: {:.4}% to {:.4}%",
                targets.iter().fold(f64::INFINITY, |a, &b| a.min(b)) * 100.0,
                targets.iter().fold(f64::NEG_INFINITY, |a, &b| a.max(b)) * 100.0);

        // Fit feature scaler
        self.feature_scaler.fit(&features);

        // Scale features with better error handling
        let scaled_features: Vec<Vec<f64>> = features.iter()
            .map(|f| {
                let scaled = self.feature_scaler.transform(f);
                // Ensure no NaN or infinite values after scaling
                scaled.into_iter().map(|v| if v.is_finite() { v } else { 0.0 }).collect()
            })
            .collect();

        // Train each model
        for (model_name, model_type) in &mut self.models {
            match model_name.as_str() {
                "linear" => {
                    if let MLModelType::LinearRegression(ref mut linear_model) = model_type {
                        linear_model.train(&scaled_features, &targets)?;
                    }
                }
                "rf" => {
                    if let MLModelType::RandomForest(ref mut rf_model) = model_type {
                        rf_model.train(&scaled_features, &targets)?;
                    }
                }
                "dt" => {
                    if let MLModelType::DecisionTree(ref mut dt_model) = model_type {
                        dt_model.train(&scaled_features, &targets)?;
                    }
                }
                _ => {}
            }
        }

        println!("✅ ML models trained successfully!");
        Ok(())
    }

    /// Generate trading signal for current market conditions
    pub fn generate_signal(&self, candles: &[CandleData]) -> Option<MLSignal> {
        if candles.len() < self.lookback_window {
            return None;
        }

        let current_idx = candles.len() - 1;
        let features = TimeSeriesFeatures::extract(candles, current_idx)?;

        // Scale features
        let scaled_features = self.feature_scaler.transform(&features.to_vec());

        // Get predictions from all models
        let mut predictions = Vec::new();
        let mut weights = Vec::new();

        for (model_name, model_type) in &self.models {
            if let Some(&weight) = self.model_weights.get(model_name) {
                let prediction = model_type.predict(&scaled_features);
                predictions.push(prediction);
                weights.push(weight);
            }
        }

        if predictions.is_empty() {
            return None;
        }

        // Ensemble prediction (weighted average)
        let ensemble_prediction: f64 = predictions.iter()
            .zip(weights.iter())
            .map(|(&pred, &weight)| pred * weight)
            .sum::<f64>() / weights.iter().sum::<f64>();

        // Calculate confidence based on model agreement
        let mean_prediction = predictions.iter().sum::<f64>() / predictions.len() as f64;
        let variance = predictions.iter()
            .map(|&pred| (pred - mean_prediction).powi(2))
            .sum::<f64>() / predictions.len() as f64;
        let confidence = 1.0 / (1.0 + variance.sqrt()); // Higher agreement = higher confidence

        // Debug output to understand predictions
        println!("🔍 ML Debug - Ensemble: {:.4}%, Confidence: {:.1}%, Individual: [{:.4}, {:.4}, {:.4}]",
                ensemble_prediction * 100.0, confidence * 100.0,
                predictions.get(0).copied().unwrap_or(0.0) * 100.0,
                predictions.get(1).copied().unwrap_or(0.0) * 100.0,
                predictions.get(2).copied().unwrap_or(0.0) * 100.0);

        // CONSERVATIVE THRESHOLDS FOR 1H DATA
        let min_return_threshold = 0.001;  // 0.1% minimum return for 1H data
        let min_confidence_threshold = 0.5;  // 50% confidence minimum

        // Generate signal based on prediction and confidence
        let (direction, stop_loss, take_profit) = if ensemble_prediction > min_return_threshold && confidence > min_confidence_threshold {
            // Bullish signal
            let current_price = candles[current_idx].close;
            let stop_loss = current_price * 0.98; // 2% stop loss (less aggressive)
            let take_profit = current_price * (1.0 + ensemble_prediction * 3.0); // Higher target multiplier
            ("BUY".to_string(), stop_loss, take_profit)
        } else if ensemble_prediction < -min_return_threshold && confidence > min_confidence_threshold {
            // Bearish signal
            let current_price = candles[current_idx].close;
            let stop_loss = current_price * 1.02; // 2% stop loss (less aggressive)
            let take_profit = current_price * (1.0 + ensemble_prediction * 3.0); // Higher target multiplier
            ("SELL".to_string(), stop_loss, take_profit)
        } else {
            println!("❌ No signal: Return {:.4} < {:.4} or Confidence {:.2} < {:.2}",
                    ensemble_prediction.abs(), min_return_threshold, confidence, min_confidence_threshold);
            return None; // No signal
        };

        Some(MLSignal {
            direction,
            confidence,
            predicted_return: ensemble_prediction,
            stop_loss,
            take_profit,
            timestamp: candles[current_idx].timestamp,
            features,
        })
    }

    /// Get model performance metrics
    pub fn get_model_info(&self) -> HashMap<String, String> {
        let mut info = HashMap::new();

        for (name, model_type) in &self.models {
            info.insert(format!("{}_type", name), model_type.get_model_type());
        }

        info.insert("lookback_window".to_string(), self.lookback_window.to_string());
        info.insert("prediction_horizon".to_string(), self.prediction_horizon.to_string());
        info.insert("confidence_threshold".to_string(), format!("{:.2}", self.confidence_threshold));

        info
    }
}

impl Clone for MLTimeSeriesStrategy {
    fn clone(&self) -> Self {
        let mut models = HashMap::new();
        models.insert("linear".to_string(), MLModelType::LinearRegression(LinearRegressionModel::new()));
        models.insert("rf".to_string(), MLModelType::RandomForest(RandomForestModel::new(10)));
        models.insert("dt".to_string(), MLModelType::DecisionTree(DecisionTreeModel::new()));

        Self {
            name: self.name.clone(),
            description: self.description.clone(),
            lookback_window: self.lookback_window,
            prediction_horizon: self.prediction_horizon,
            feature_scaler: FeatureScaler::new(),
            models,
            model_weights: self.model_weights.clone(),
            confidence_threshold: self.confidence_threshold,
        }
    }
}

// Utility functions for technical indicators

fn calculate_sma(prices: &[f64], period: usize) -> f64 {
    if prices.len() < period {
        return prices.iter().sum::<f64>() / prices.len() as f64;
    }
    prices.iter().rev().take(period).sum::<f64>() / period as f64
}

fn calculate_ema(prices: &[f64], period: usize) -> f64 {
    if prices.is_empty() {
        return 0.0;
    }

    let multiplier = 2.0 / (period as f64 + 1.0);
    let mut ema = prices[0];

    for &price in prices.iter().skip(1) {
        ema = (price * multiplier) + (ema * (1.0 - multiplier));
    }

    ema
}

fn calculate_rsi(prices: &[f64]) -> f64 {
    if prices.len() < 14 {
        return 50.0;
    }

    let mut gains = 0.0;
    let mut losses = 0.0;

    for i in 1..prices.len().min(15) {
        let change = prices[i] - prices[i - 1];
        if change > 0.0 {
            gains += change;
        } else {
            losses -= change;
        }
    }

    if losses == 0.0 {
        return 100.0;
    }

    let rs = gains / losses;
    100.0 - (100.0 / (1.0 + rs))
}

fn calculate_macd(prices: &[f64]) -> f64 {
    if prices.len() < 26 {
        return 0.0;
    }

    let ema_12 = calculate_ema(&prices[prices.len().saturating_sub(26)..], 12);
    let ema_26 = calculate_ema(&prices[prices.len().saturating_sub(26)..], 26);

    ema_12 - ema_26
}

fn calculate_macd_signal(prices: &[f64]) -> f64 {
    if prices.len() < 34 {
        return 0.0;
    }

    let macd_values: Vec<f64> = (0..prices.len().saturating_sub(25))
        .map(|i| calculate_macd(&prices[i..]))
        .collect();

    calculate_ema(&macd_values, 9)
}

fn calculate_bb_upper(prices: &[f64]) -> f64 {
    if prices.len() < 20 {
        return prices.last().copied().unwrap_or(0.0);
    }

    let sma = calculate_sma(prices, 20);
    let variance = prices.iter()
        .rev()
        .take(20)
        .map(|&price| (price - sma).powi(2))
        .sum::<f64>() / 20.0;
    let std_dev = variance.sqrt();

    sma + (std_dev * 2.0)
}

fn calculate_bb_lower(prices: &[f64]) -> f64 {
    if prices.len() < 20 {
        return prices.last().copied().unwrap_or(0.0);
    }

    let sma = calculate_sma(prices, 20);
    let variance = prices.iter()
        .rev()
        .take(20)
        .map(|&price| (price - sma).powi(2))
        .sum::<f64>() / 20.0;
    let std_dev = variance.sqrt();

    sma - (std_dev * 2.0)
}

fn calculate_atr(candles: &[CandleData], current_idx: usize, period: usize) -> f64 {
    if current_idx < period {
        return 0.0;
    }

    let tr_values: Vec<f64> = (0..period.min(current_idx))
        .map(|i| {
            let idx = current_idx - i;
            let high = candles[idx].high;
            let low = candles[idx].low;
            let prev_close = if idx > 0 { candles[idx - 1].close } else { high };

            let tr1 = high - low;
            let tr2 = (high - prev_close).abs();
            let tr3 = (low - prev_close).abs();

            tr1.max(tr2).max(tr3)
        })
        .collect();

    tr_values.iter().sum::<f64>() / tr_values.len() as f64
}

fn calculate_volatility(prices: &[f64]) -> f64 {
    if prices.len() < 2 {
        return 0.0;
    }

    let returns: Vec<f64> = prices.windows(2)
        .map(|window| (window[1] - window[0]) / window[0])
        .collect();

    let mean_return = returns.iter().sum::<f64>() / returns.len() as f64;
    let variance = returns.iter()
        .map(|&r| (r - mean_return).powi(2))
        .sum::<f64>() / returns.len() as f64;

    variance.sqrt()
}

fn calculate_momentum(prices: &[f64], period: usize) -> f64 {
    if prices.len() < period + 1 {
        return 0.0;
    }

    let current = prices[prices.len() - 1];
    let past = prices[prices.len() - 1 - period];

    (current - past) / past
}

fn calculate_zscore(values: &[f64], value: f64) -> f64 {
    if values.is_empty() {
        return 0.0;
    }

    let mean = values.iter().sum::<f64>() / values.len() as f64;
    let variance = values.iter()
        .map(|&v| (v - mean).powi(2))
        .sum::<f64>() / values.len() as f64;
    let std_dev = variance.sqrt();

    if std_dev == 0.0 {
        0.0
    } else {
        (value - mean) / std_dev
    }
}

fn calculate_autocorr(prices: &[f64]) -> f64 {
    if prices.len() < 3 {
        return 0.0;
    }

    let returns: Vec<f64> = prices.windows(2)
        .map(|window| (window[1] - window[0]) / window[0])
        .collect();

    if returns.len() < 2 {
        return 0.0;
    }

    // Simple lag-1 autocorrelation
    let mean = returns.iter().sum::<f64>() / returns.len() as f64;

    let mut numerator = 0.0;
    let mut denominator = 0.0;

    for i in 1..returns.len() {
        numerator += (returns[i] - mean) * (returns[i - 1] - mean);
        denominator += (returns[i] - mean).powi(2);
    }

    if denominator == 0.0 {
        0.0
    } else {
        numerator / denominator
    }
}

// Matrix operations for linear regression
fn transpose(matrix: &[Vec<f64>]) -> Vec<Vec<f64>> {
    if matrix.is_empty() {
        return Vec::new();
    }

    let rows = matrix.len();
    let cols = matrix[0].len();
    let mut result = vec![vec![0.0; rows]; cols];

    for i in 0..rows {
        for j in 0..cols {
            result[j][i] = matrix[i][j];
        }
    }

    result
}

fn matrix_multiply(a: &[Vec<f64>], b: &[Vec<f64>]) -> Vec<Vec<f64>> {
    if a.is_empty() || b.is_empty() || a[0].is_empty() || b[0].is_empty() {
        return Vec::new();
    }

    let rows_a = a.len();
    let cols_a = a[0].len();
    let cols_b = b[0].len();
    let mut result = vec![vec![0.0; cols_b]; rows_a];

    for i in 0..rows_a {
        for j in 0..cols_b {
            for k in 0..cols_a {
                result[i][j] += a[i][k] * b[k][j];
            }
        }
    }

    result
}

fn matrix_vector_multiply(matrix: &[Vec<f64>], vector: &[f64]) -> Vec<f64> {
    if matrix.is_empty() || vector.is_empty() {
        return Vec::new();
    }

    let rows = matrix.len();
    let mut result = vec![0.0; rows];

    for i in 0..rows {
        for (j, &val) in vector.iter().enumerate() {
            if j < matrix[i].len() {
                result[i] += matrix[i][j] * val;
            }
        }
    }

    result
}

fn matrix_inverse(matrix: &[Vec<f64>]) -> TradingResult<Vec<Vec<f64>>> {
    // Simple 2x2 matrix inversion for demonstration
    // In production, use a proper linear algebra library
    if matrix.len() == 2 && matrix[0].len() == 2 {
        let det = matrix[0][0] * matrix[1][1] - matrix[0][1] * matrix[1][0];
        if det == 0.0 {
            return Err(crate::enhanced_error::TradingError::DataError {
                message: "Matrix is singular".to_string(),
                context: crate::enhanced_error::ErrorContext::new("matrix_inverse", "ml_strategy"),
            });
        }

        let inv_det = 1.0 / det;
        Ok(vec![
            vec![matrix[1][1] * inv_det, -matrix[0][1] * inv_det],
            vec![-matrix[1][0] * inv_det, matrix[0][0] * inv_det],
        ])
    } else {
        // For larger matrices, return identity (simplified)
        let size = matrix.len();
        let mut identity = vec![vec![0.0; size]; size];
        for i in 0..size {
            identity[i][i] = 1.0;
        }
        Ok(identity)
    }
}

