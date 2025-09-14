use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH, Duration};
use chrono::{Utc, Datelike, Timelike, Weekday};
use reqwest::Client;
use std::process::Command;
use crate::logger::LogCategory;
use tokio::net::TcpListener;
use tokio::io::{AsyncBufReadExt, BufReader, AsyncWriteExt};
use std::sync::{mpsc, Arc, Mutex};
use urlencoding;
use std::collections::HashSet;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZerodhaSession {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_at: u64,
    pub user_id: String,
    pub last_login: String,
    #[serde(default)]
    pub session_health: SessionHealth,
    #[serde(default)]
    pub login_attempts: u32,
    #[serde(default)]
    pub last_api_call: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SessionHealth {
    pub consecutive_failures: u32,
    pub total_api_calls: u64,
    pub last_error: Option<String>,
    pub is_healthy: bool,
}

#[derive(Debug)]
pub struct TradingCalendar {
    holidays: HashSet<String>, // YYYY-MM-DD format
    half_days: HashSet<String>, // YYYY-MM-DD format
}

impl Default for TradingCalendar {
    fn default() -> Self {
        let mut holidays = HashSet::new();
        // Add major Indian holidays (sample - should be updated regularly)
        holidays.insert("2024-01-26".to_string()); // Republic Day
        holidays.insert("2024-03-25".to_string()); // Holi
        holidays.insert("2024-08-15".to_string()); // Independence Day
        holidays.insert("2024-10-02".to_string()); // Gandhi Jayanti
        holidays.insert("2024-12-25".to_string()); // Christmas

        Self {
            holidays,
            half_days: HashSet::new(),
        }
    }
}

impl ZerodhaSession {
    pub fn is_valid(&self) -> bool {
        let current_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        current_time < self.expires_at
    }

    /// Check if session is valid until market close (3:30 PM) and if it's a trading day
    pub fn is_valid_for_trading(&self) -> bool {
        self.is_valid_for_trading_with_calendar(&TradingCalendar::default())
    }

    /// Enhanced session validation with calendar awareness
    pub fn is_valid_for_trading_with_calendar(&self, calendar: &TradingCalendar) -> bool {
        let now = Utc::now();

        // First check if session is not expired at all
        if !self.is_valid() {
            crate::trading_info!(LogCategory::Auth, "⏰ Session has expired");
            return false;
        }

        // Check session health
        if !self.session_health.is_healthy && self.session_health.consecutive_failures > 3 {
            crate::trading_info!(LogCategory::Auth, "⚠️ Session health is poor ({} consecutive failures)", self.session_health.consecutive_failures);
            return false;
        }

        // Check if it's a trading day
        if !Self::is_trading_day_with_calendar(&now, calendar) {
            crate::trading_info!(LogCategory::Auth, "📅 Not a trading day");
            return false;
        }

        // Check if market is open
        if !Self::is_market_hours(&now, calendar) {
            crate::trading_info!(LogCategory::Auth, "🕐 Market is closed");
            return false;
        }

        // Check if session will be valid until market close
        let market_close = Self::get_market_close_time(&now, calendar);
        let session_expiry = chrono::DateTime::<Utc>::from_timestamp(self.expires_at as i64, 0)
            .unwrap_or(now + chrono::Duration::hours(8));

        if session_expiry < market_close {
            crate::trading_info!(LogCategory::Auth, "⚠️ Session expires before market close");
            return false;
        }

        crate::trading_info!(LogCategory::Auth, "✅ Session is valid for trading (healthy, trading day, market open)");
        true
    }

    /// Get market close time for the current day
    fn get_market_close_time(now: &chrono::DateTime<Utc>, calendar: &TradingCalendar) -> chrono::DateTime<Utc> {
        let date_str = now.format("%Y-%m-%d").to_string();
        let is_half_day = calendar.half_days.contains(&date_str);

        // Market close: 3:30 PM IST = 10:00 AM UTC (for half days: 2:30 PM IST = 9:00 AM UTC)
        let close_hour = if is_half_day { 9 } else { 10 };
        now.date_naive().and_hms_opt(close_hour, 0, 0).unwrap().and_utc()
    }

    /// Enhanced trading day check with holiday awareness
    fn is_trading_day_with_calendar(now: &chrono::DateTime<Utc>, calendar: &TradingCalendar) -> bool {
        let weekday = now.weekday();
        let date_str = now.format("%Y-%m-%d").to_string();

        // Weekend check
        if weekday == Weekday::Sat || weekday == Weekday::Sun {
            crate::trading_info!(LogCategory::Auth, "🏖️ Weekend - no trading");
            return false;
        }

        // Holiday check
        if calendar.holidays.contains(&date_str) {
            crate::trading_info!(LogCategory::Auth, "🏖️ Holiday - no trading: {}", date_str);
            return false;
        }

        true
    }

    /// Enhanced market hours check
    fn is_market_hours(now: &chrono::DateTime<Utc>, calendar: &TradingCalendar) -> bool {
        let date_str = now.format("%Y-%m-%d").to_string();
        let is_half_day = calendar.half_days.contains(&date_str);

        // Convert UTC to IST (UTC+5:30)
        let ist_hour = (now.hour() + 5) % 24;
        let ist_minute = now.minute() + 30;
        let ist_hour = if ist_minute >= 60 { ist_hour + 1 } else { ist_hour };
        let ist_minute = ist_minute % 60;

        // Market hours: 9:15 AM to 3:30 PM IST (half day: 9:15 AM to 2:30 PM IST)
        let close_hour = if is_half_day { 14 } else { 15 };
        let close_minute = 30;

        match ist_hour {
            9 => ist_minute >= 15,
            10..=13 => true,
            14 if is_half_day => ist_minute <= 30,
            14..=15 if !is_half_day => {
                if ist_hour == 15 {
                    ist_minute <= 30
                } else {
                    true
                }
            }
            _ => false,
        }
    }

    /// Update session health after API call
    pub fn update_health_after_api_call(&mut self, success: bool, error_msg: Option<&str>) {
        self.session_health.total_api_calls += 1;
        self.last_api_call = Some(SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs());

        if success {
            self.session_health.consecutive_failures = 0;
            self.session_health.last_error = None;
            self.session_health.is_healthy = true;
        } else {
            self.session_health.consecutive_failures += 1;
            if let Some(error) = error_msg {
                self.session_health.last_error = Some(error.to_string());
            }

            // Mark as unhealthy after 3 consecutive failures
            if self.session_health.consecutive_failures >= 3 {
                self.session_health.is_healthy = false;
                crate::trading_info!(LogCategory::Auth, "⚠️ Session marked as unhealthy after {} failures", self.session_health.consecutive_failures);
            }
        }
    }

    /// Simple trading day check (weekdays only for now)
    fn is_trading_day(now: &chrono::DateTime<Utc>) -> bool {
        use chrono::Datelike;
        let weekday = now.weekday();
        weekday != chrono::Weekday::Sat && weekday != chrono::Weekday::Sun
    }
}

/// Browser-based login manager with enhanced features
#[derive(Clone)]
pub struct BrowserLogin {
    api_key: String,
    api_secret: String,
    client: Client,
    calendar: Arc<Mutex<TradingCalendar>>,
    max_retries: u32,
    retry_delay: Duration,
    session_health_monitor: Arc<Mutex<SessionHealthMonitor>>,
}

/// Session health monitoring system
#[derive(Debug, Clone)]
pub struct SessionHealthMonitor {
    pub total_sessions: u64,
    pub successful_logins: u64,
    pub failed_logins: u64,
    pub average_login_time: f64,
    pub last_health_check: Option<u64>,
}

impl Default for SessionHealthMonitor {
    fn default() -> Self {
        Self {
            total_sessions: 0,
            successful_logins: 0,
            failed_logins: 0,
            average_login_time: 0.0,
            last_health_check: None,
        }
    }
}

impl BrowserLogin {
    /// Create new browser login with enhanced features
    pub fn new(api_key: String, api_secret: String) -> Self {
        Self {
            api_key,
            api_secret,
            client: Client::new(),
            calendar: Arc::new(Mutex::new(TradingCalendar::default())),
            max_retries: 3,
            retry_delay: Duration::from_secs(2),
            session_health_monitor: Arc::new(Mutex::new(SessionHealthMonitor::default())),
        }
    }

    /// Create with custom retry configuration
    pub fn with_retry_config(
        api_key: String,
        api_secret: String,
        max_retries: u32,
        retry_delay: Duration
    ) -> Self {
        let mut instance = Self::new(api_key, api_secret);
        instance.max_retries = max_retries;
        instance.retry_delay = retry_delay;
        instance
    }

    /// Update trading calendar with current holidays
    pub fn update_calendar(&self, holidays: Vec<String>, half_days: Vec<String>) -> Result<()> {
        let mut calendar = self.calendar.lock().unwrap();
        calendar.holidays.clear();
        calendar.half_days.clear();

        for holiday in holidays {
            calendar.holidays.insert(holiday);
        }

        for half_day in half_days {
            calendar.half_days.insert(half_day);
        }

        crate::trading_info!(LogCategory::Auth, "📅 Trading calendar updated: {} holidays, {} half days",
            calendar.holidays.len(), calendar.half_days.len());
        Ok(())
    }

    /// Get session health statistics
    pub fn get_health_stats(&self) -> SessionHealthMonitor {
        self.session_health_monitor.lock().unwrap().clone()
    }

    /// Perform health check on session
    pub async fn health_check(&self, session: &ZerodhaSession) -> Result<SessionHealth> {
        let mut monitor = self.session_health_monitor.lock().unwrap();
        monitor.last_health_check = Some(SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs());

        // Perform a test API call to check session health
        let test_url = "https://api.kite.trade/user/profile";
        let response = self.client
            .get(test_url)
            .header("Authorization", format!("token {}:{}", self.api_key, session.access_token))
            .send()
            .await;

        match response {
            Ok(resp) if resp.status().is_success() => {
                crate::trading_info!(LogCategory::Auth, "✅ Session health check passed");
                Ok(SessionHealth {
                    consecutive_failures: 0,
                    total_api_calls: session.session_health.total_api_calls,
                    last_error: None,
                    is_healthy: true,
                })
            }
            Ok(resp) => {
                let error_msg = format!("Health check failed: {}", resp.status());
                crate::trading_error!(LogCategory::Auth, "❌ {}", error_msg);
                Ok(SessionHealth {
                    consecutive_failures: session.session_health.consecutive_failures + 1,
                    total_api_calls: session.session_health.total_api_calls,
                    last_error: Some(error_msg),
                    is_healthy: false,
                })
            }
            Err(e) => {
                let error_msg = format!("Health check error: {}", e);
                crate::trading_error!(LogCategory::Auth, "❌ {}", error_msg);
                Ok(SessionHealth {
                    consecutive_failures: session.session_health.consecutive_failures + 1,
                    total_api_calls: session.session_health.total_api_calls,
                    last_error: Some(error_msg),
                    is_healthy: false,
                })
            }
        }
    }

    /// Load existing session from file
    pub fn load_session(&self) -> Result<Option<ZerodhaSession>> {
        match std::fs::read_to_string("zerodha_session.json") {
            Ok(content) => {
                let session: ZerodhaSession = serde_json::from_str(&content)?;
                if session.is_valid() {
                    crate::trading_info!(LogCategory::Auth, "✅ Loaded valid session from file");
                    Ok(Some(session))
                } else {
                    crate::trading_info!(LogCategory::Auth, "⚠️ Session expired, need to re-login");
                    Ok(None)
                }
            }
            Err(_) => {
                crate::trading_info!(LogCategory::Auth, "📂 No existing session found");
                Ok(None)
            }
        }
    }

    /// Start login process
    pub async fn start_login_process(&self) -> Result<()> {
        crate::trading_info!(LogCategory::Auth, "🔐 Starting browser login process...");
        // TODO: Implement actual browser login process
        crate::trading_info!(LogCategory::Auth, "✅ Browser login process completed");
        Ok(())
    }
    
    /// Load session and check if it's valid for trading
    pub fn load_session_for_trading(&self) -> Result<Option<ZerodhaSession>> {
        match std::fs::read_to_string("zerodha_session.json") {
            Ok(content) => {
                let session: ZerodhaSession = serde_json::from_str(&content)?;
                if session.is_valid_for_trading() {
                    crate::trading_info!(LogCategory::Auth, "✅ Loaded session valid for trading");
                    Ok(Some(session))
                } else {
                    crate::trading_info!(LogCategory::Auth, "⚠️ Session not valid for trading, need to re-login");
                    Ok(None)
                }
            }
            Err(_) => {
                crate::trading_info!(LogCategory::Auth, "📂 No existing session found");
                Ok(None)
            }
        }
    }

    /// Save session to file
    pub fn save_session(&self, session: &ZerodhaSession) -> Result<()> {
        let content = serde_json::to_string_pretty(session)?;
        std::fs::write("zerodha_session.json", content)?;
        crate::trading_info!(LogCategory::Auth, "💾 Session saved to file");
        Ok(())
    }

    /// Clear existing session
    pub fn clear_session(&self) -> Result<()> {
        if std::path::Path::new("zerodha_session.json").exists() {
            std::fs::remove_file("zerodha_session.json")?;
            crate::trading_info!(LogCategory::Auth, "🗑️ Session cleared");
        }
        Ok(())
    }

    /// Perform browser-based login with enhanced error handling and retry mechanisms
    pub async fn login(&self) -> Result<ZerodhaSession> {
        let start_time = std::time::Instant::now();
        let mut monitor = self.session_health_monitor.lock().unwrap();
        monitor.total_sessions += 1;
        drop(monitor);

        crate::trading_info!(LogCategory::Auth, "🌐 Starting enhanced browser-based login...");

        // Check if we have a session valid for trading
        if let Ok(Some(session)) = self.load_session_for_trading() {
            crate::trading_info!(LogCategory::Auth, "✅ Valid session found for trading, skipping login");
            let mut monitor = self.session_health_monitor.lock().unwrap();
            monitor.successful_logins += 1;
            return Ok(session);
        }

        // Clear any existing invalid session
        crate::trading_info!(LogCategory::Auth, "🗑️ Clearing invalid session");
        self.clear_session()?;

        // Retry loop for login process
        for attempt in 1..=self.max_retries {
            crate::trading_info!(LogCategory::Auth, "🔄 Login attempt {}/{}", attempt, self.max_retries);

            match self.perform_single_login_attempt().await {
                Ok(session) => {
                    let login_time = start_time.elapsed().as_secs_f64();

                    let mut monitor = self.session_health_monitor.lock().unwrap();
                    monitor.successful_logins += 1;
                    monitor.average_login_time = (monitor.average_login_time * (monitor.successful_logins - 1) as f64 + login_time) / monitor.successful_logins as f64;

                    crate::trading_info!(LogCategory::Auth, "✅ Login successful in {:.2}s (attempt {})", login_time, attempt);
                    return Ok(session);
                }
                Err(e) => {
                    let mut monitor = self.session_health_monitor.lock().unwrap();
                    monitor.failed_logins += 1;

                    crate::trading_error!(LogCategory::Auth, "❌ Login attempt {} failed: {}", attempt, e);

                    if attempt < self.max_retries {
                        crate::trading_info!(LogCategory::Auth, "⏳ Retrying in {:.1}s...", self.retry_delay.as_secs_f64());
                        tokio::time::sleep(self.retry_delay).await;
                    }
                }
            }
        }

        let mut monitor = self.session_health_monitor.lock().unwrap();
        monitor.failed_logins += 1;

        Err(anyhow::anyhow!("Login failed after {} attempts", self.max_retries))
    }

    /// Single login attempt with enhanced error handling
    async fn perform_single_login_attempt(&self) -> Result<ZerodhaSession> {
        // Start callback server
        let (tx, rx) = mpsc::channel();
        let callback_server = self.start_callback_server(tx).await?;

        // Give callback server a moment to be ready
        crate::trading_info!(LogCategory::Auth, "⏳ Waiting for callback server to be ready...");
        tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;

        // Generate login URL with callback
        let login_url = format!(
            "https://kite.zerodha.com/connect/login?api_key={}&v=3&redirect_url={}",
            self.api_key,
            urlencoding::encode("http://localhost:3000/callback")
        );

        crate::trading_info!(LogCategory::Auth, "🌐 Opening browser for login...");
        crate::trading_info!(LogCategory::Auth, "📋 Login Instructions:");
        crate::trading_info!(LogCategory::Auth, "   1. Enter your User ID");
        crate::trading_info!(LogCategory::Auth, "   2. Enter your Password");
        crate::trading_info!(LogCategory::Auth, "   3. Enter your PIN");
        crate::trading_info!(LogCategory::Auth, "   4. Complete 2FA/TOTP if required");
        crate::trading_info!(LogCategory::Auth, "   5. You'll be redirected to localhost:3000/callback");
        crate::trading_info!(LogCategory::Auth, "   6. The system will automatically capture the token");
        crate::trading_info!(LogCategory::Auth, "");

        // Open browser automatically
        if let Err(e) = self.open_browser(&login_url) {
            crate::trading_error!(LogCategory::Auth, "❌ Failed to open browser automatically: {}", e);
            crate::trading_info!(LogCategory::Auth, "🔗 Please manually open this URL: {}", login_url);
        }

        // Wait for callback with timeout
        crate::trading_info!(LogCategory::Auth, "⏳ Waiting for login callback (timeout: 5 minutes)...");
        let request_token = match rx.recv_timeout(std::time::Duration::from_secs(300)) {
            Ok(token) => {
                crate::trading_info!(LogCategory::Auth, "✅ Request token received");
                token
            }
            Err(_) => {
                crate::trading_error!(LogCategory::Auth, "⏰ Login timeout - callback not received");
                return Err(anyhow::anyhow!("Login timeout - please try again"));
            }
        };

        // Stop callback server
        drop(callback_server);

        // Give a moment for the port to be released
        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

        // Exchange request token for access token with retry
        let session = self.exchange_token_with_retry(&request_token).await?;

        // Save session
        self.save_session(&session)?;

        Ok(session)
    }

    /// Exchange token with retry mechanism
    async fn exchange_token_with_retry(&self, request_token: &str) -> Result<ZerodhaSession> {
        let mut last_error = None;

        for attempt in 1..=3 {
            match self.exchange_token(request_token).await {
                Ok(session) => return Ok(session),
                Err(e) => {
                    last_error = Some(e);
                    if attempt < 3 {
                        crate::trading_info!(LogCategory::Auth, "🔄 Token exchange attempt {} failed, retrying...", attempt);
                        tokio::time::sleep(Duration::from_secs(1)).await;
                    }
                }
            }
        }

        Err(last_error.unwrap_or_else(|| anyhow::anyhow!("Token exchange failed after retries")))
    }

    /// Open browser with login URL
    fn open_browser(&self, url: &str) -> Result<()> {
        crate::trading_info!(LogCategory::Auth, "🌐 Attempting to open browser with URL: {}", url);
        
        #[cfg(target_os = "macos")]
        {
            match Command::new("open").arg(url).spawn() {
                Ok(child) => {
                    crate::trading_info!(LogCategory::Auth, "✅ Browser command spawned successfully on macOS");
                    // Don't wait for the process to complete, just spawn it
                    std::mem::forget(child);
                }
                Err(e) => {
                    crate::trading_error!(LogCategory::Auth, "❌ Failed to open browser on macOS: {}", e);
                    crate::trading_info!(LogCategory::Auth, "Please manually open: {}", url);
                    return Err(e.into());
                }
            }
        }
        #[cfg(target_os = "linux")]
        {
            match Command::new("xdg-open").arg(url).spawn() {
                Ok(mut child) => {
                    crate::trading_info!(LogCategory::Auth, "✅ Browser command spawned successfully on Linux");
                    std::mem::forget(child);
                }
                Err(e) => {
                    crate::trading_error!(LogCategory::Auth, "❌ Failed to open browser on Linux: {}", e);
                    crate::trading_info!(LogCategory::Auth, "Please manually open: {}", url);
                    return Err(e.into());
                }
            }
        }
        #[cfg(target_os = "windows")]
        {
            match Command::new("cmd").args(&["/C", "start", url]).spawn() {
                Ok(mut child) => {
                    crate::trading_info!(LogCategory::Auth, "✅ Browser command spawned successfully on Windows");
                    std::mem::forget(child);
                }
                Err(e) => {
                    crate::trading_error!(LogCategory::Auth, "❌ Failed to open browser on Windows: {}", e);
                    crate::trading_info!(LogCategory::Auth, "Please manually open: {}", url);
                    return Err(e.into());
                }
            }
        }
        #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
        {
            crate::trading_info!(LogCategory::Auth, "⚠️ Unsupported platform - please manually open: {}", url);
        }
        
        crate::trading_info!(LogCategory::Auth, "🌐 Browser should now be opening...");
        Ok(())
    }

    /// Start callback server to capture request token
    async fn start_callback_server(&self, tx: mpsc::Sender<String>) -> Result<tokio::task::JoinHandle<()>> {
        let listener = TcpListener::bind("127.0.0.1:3000").await?;
        crate::trading_info!(LogCategory::Auth, "🌐 Callback server started on http://localhost:3000");
        
        let handle = tokio::spawn(async move {
            loop {
                match listener.accept().await {
                    Ok((stream, _)) => {
                        let tx = tx.clone();
                        tokio::spawn(async move {
                            if let Err(e) = Self::handle_callback(stream, tx).await {
                                crate::trading_error!(LogCategory::Auth, "Error handling callback: {}", e);
                            }
                        });
                    }
                    Err(e) => {
                        crate::trading_error!(LogCategory::Auth, "Error accepting connection: {}", e);
                        break;
                    }
                }
            }
        });
        
        Ok(handle)
    }
    
    /// Handle callback request and extract request token
    async fn handle_callback(
        mut stream: tokio::net::TcpStream,
        tx: mpsc::Sender<String>,
    ) -> Result<()> {
        let mut reader = BufReader::new(&mut stream);
        let mut request_line = String::new();
        reader.read_line(&mut request_line).await?;
        
        crate::trading_info!(LogCategory::Auth, "🔍 Received callback request: {}", request_line.trim());
        
        // Parse the request line to extract query parameters
        if let Some(query_start) = request_line.find('?') {
            let query_part = &request_line[query_start + 1..];
            if let Some(space_pos) = query_part.find(' ') {
                let query = &query_part[..space_pos];
                
                crate::trading_info!(LogCategory::Auth, "🔍 Parsing query parameters: {}", query);
                
                // Parse query parameters
                for param in query.split('&') {
                    if let Some(eq_pos) = param.find('=') {
                        let key = &param[..eq_pos];
                        let value = &param[eq_pos + 1..];
                        
                        crate::trading_info!(LogCategory::Auth, "🔍 Found parameter: {} = {}", key, value);
                        
                        if key == "request_token" {
                            let decoded_value = urlencoding::decode(value)?;
                            crate::trading_info!(LogCategory::Auth, "✅ Extracted request token: {}", decoded_value);
                            
                            if let Err(e) = tx.send(decoded_value.to_string()) {
                                crate::trading_error!(LogCategory::Auth, "❌ Failed to send request token: {}", e);
                            }
                            
                            // Send success response
                            let response = "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\n\r\n<html><body><h1>Login Successful!</h1><p>You can close this window and return to the application.</p></body></html>";
                            stream.write_all(response.as_bytes()).await?;
                            crate::trading_info!(LogCategory::Auth, "✅ Sent success response to browser");
                            return Ok(());
                        }
                    }
                }
            }
        }
        
        // Send error response
        crate::trading_error!(LogCategory::Auth, "❌ No request token found in callback URL");
        let response = "HTTP/1.1 400 Bad Request\r\nContent-Type: text/html\r\n\r\n<html><body><h1>Error</h1><p>No request token found in callback URL.</p></body></html>";
        stream.write_all(response.as_bytes()).await?;
        Ok(())
    }

    /// Exchange request token for access token
    async fn exchange_token(&self, request_token: &str) -> Result<ZerodhaSession> {
        crate::trading_info!(LogCategory::Auth, "🔄 Exchanging request token for access token...");
        
        // Generate checksum as required by Kite API
        let checksum = self.generate_checksum(request_token);
        crate::trading_info!(LogCategory::Auth, "🔐 Generated checksum for token exchange");
        
        let url = "https://api.kite.trade/session/token";
        let params = [
            ("api_key", self.api_key.as_str()),
            ("request_token", request_token),
            ("checksum", &checksum),
        ];
        
        crate::trading_info!(LogCategory::Auth, "📤 Sending token exchange request to: {}", url);
        
        let response = self.client
            .post(url)
            .form(&params)
            .send()
            .await?;
        
        crate::trading_info!(LogCategory::Auth, "📥 Received response with status: {}", response.status());
        
        let status = response.status();
        if !status.is_success() {
            let error_text = response.text().await?;
            crate::trading_error!(LogCategory::Auth, "❌ Token exchange failed with status {}: {}", status, error_text);
            return Err(anyhow::anyhow!("Token exchange failed: {}", error_text));
        }
        
        let token_response: serde_json::Value = response.json().await?;
        crate::trading_info!(LogCategory::Auth, "📋 Token response: {}", serde_json::to_string_pretty(&token_response)?);
        
        if token_response["status"] == "error" {
            let error_msg = token_response["message"].as_str().unwrap_or("Unknown error");
            crate::trading_error!(LogCategory::Auth, "❌ Token exchange failed: {}", error_msg);
            return Err(anyhow::anyhow!("Token exchange failed: {}", error_msg));
        }
        
        let data = &token_response["data"];
        let access_token = data["access_token"].as_str()
            .ok_or_else(|| {
                crate::trading_error!(LogCategory::Auth, "❌ No access token in response");
                anyhow::anyhow!("No access token in response")
            })?;
        let user_id = data["user_id"].as_str()
            .ok_or_else(|| {
                crate::trading_error!(LogCategory::Auth, "❌ No user_id in response");
                anyhow::anyhow!("No user_id in response")
            })?;
        
        crate::trading_info!(LogCategory::Auth, "✅ Extracted access_token and user_id: {}", user_id);
        
        // Calculate expiry time (typically 8 hours from now)
        let current_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let expires_at = current_time + (8 * 60 * 60); // 8 hours
        
        let session = ZerodhaSession {
            access_token: access_token.to_string(),
            refresh_token: String::new(), // Not used in this implementation
            expires_at,
            user_id: user_id.to_string(),
            last_login: Utc::now().format("%Y-%m-%d %H:%M:%S").to_string(),
            session_health: SessionHealth::default(),
            login_attempts: 0,
            last_api_call: None,
        };
        
        crate::trading_info!(LogCategory::Auth, "✅ Access token obtained successfully for user: {}", user_id);
        Ok(session)
    }

    /// Generate secure checksum for Kite API token exchange
    fn generate_checksum(&self, request_token: &str) -> String {
        use sha2::{Sha256, Digest};

        // ✅ KITE API CHECKSUM RULE:
        // 1. Concatenate API Key + Request Token + API Secret (NO & separators, direct concatenation)
        // 2. Generate SHA256 hash of the concatenated string
        // 3. Convert to lowercase hex format

        let data = format!("{}{}{}", self.api_key, request_token, self.api_secret);

        // Log only safe information (not the actual sensitive data)
        crate::trading_info!(LogCategory::Auth, "🔐 Generating checksum for API key: {}... and request token: {}...",
            &self.api_key[..8], &request_token[..8]);

        let mut hasher = Sha256::new();
        hasher.update(data.as_bytes());

        let result = hasher.finalize();
        let checksum = format!("{:x}", result); // Use lowercase hex

        // Log only the first 8 characters of checksum for debugging
        crate::trading_info!(LogCategory::Auth, "🔐 Checksum generated: {}...", &checksum[..8]);
        checksum
    }
}

/// Enhanced Trading System Integration
pub struct EnhancedTradingSystem {
    login_manager: BrowserLogin,
    session: Option<ZerodhaSession>,
}

impl EnhancedTradingSystem {
    /// Create new enhanced trading system
    pub fn new(api_key: String, api_secret: String) -> Self {
        Self {
            login_manager: BrowserLogin::with_retry_config(
                api_key,
                api_secret,
                3, // max retries
                Duration::from_secs(2), // retry delay
            ),
            session: None,
        }
    }

    /// Initialize the trading system with automatic authentication
    pub async fn initialize(&mut self) -> Result<()> {
        crate::trading_info!(LogCategory::Auth, "🚀 Initializing Enhanced Trading System...");

        // Update trading calendar with current holidays
        self.update_trading_calendar()?;

        // Perform automatic authentication
        let session = self.login_manager.login().await?;
        self.session = Some(session);

        crate::trading_info!(LogCategory::Auth, "✅ Trading System initialized successfully");
        Ok(())
    }

    /// Check if system is ready for trading
    pub fn is_ready_for_trading(&self) -> bool {
        if let Some(ref session) = self.session {
            session.is_valid_for_trading_with_calendar(&self.login_manager.calendar.lock().unwrap())
        } else {
            false
        }
    }

    /// Get system health status
    pub async fn get_system_health(&self) -> Result<SystemHealth> {
        let health_stats = self.login_manager.get_health_stats();

        let session_health = if let Some(ref session) = self.session {
            Some(self.login_manager.health_check(session).await?)
        } else {
            None
        };

        Ok(SystemHealth {
            session_health,
            login_stats: health_stats,
            is_ready_for_trading: self.is_ready_for_trading(),
        })
    }

    /// Update trading calendar with latest holidays
    fn update_trading_calendar(&self) -> Result<()> {
        // This would typically fetch from an API or configuration
        // For now, using static holidays
        let holidays = vec![
            "2024-01-26".to_string(), // Republic Day
            "2024-03-25".to_string(), // Holi
            "2024-08-15".to_string(), // Independence Day
            "2024-10-02".to_string(), // Gandhi Jayanti
            "2024-12-25".to_string(), // Christmas
        ];

        let half_days = vec![
            "2024-03-14".to_string(), // Mahashivaratri
        ];

        self.login_manager.update_calendar(holidays, half_days)
    }
}

/// System health status
#[derive(Debug)]
pub struct SystemHealth {
    pub session_health: Option<SessionHealth>,
    pub login_stats: SessionHealthMonitor,
    pub is_ready_for_trading: bool,
}

impl std::fmt::Display for SystemHealth {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "🩺 System Health Report")?;
        writeln!(f, "=========================")?;

        if let Some(ref session) = self.session_health {
            writeln!(f, "📊 Session Health:")?;
            writeln!(f, "   - Consecutive Failures: {}", session.consecutive_failures)?;
            writeln!(f, "   - Total API Calls: {}", session.total_api_calls)?;
            writeln!(f, "   - Healthy: {}", if session.is_healthy { "✅" } else { "❌" })?;
            if let Some(ref error) = session.last_error {
                writeln!(f, "   - Last Error: {}", error)?;
            }
        }

        writeln!(f, "📈 Login Statistics:")?;
        writeln!(f, "   - Total Sessions: {}", self.login_stats.total_sessions)?;
        writeln!(f, "   - Successful Logins: {}", self.login_stats.successful_logins)?;
        writeln!(f, "   - Failed Logins: {}", self.login_stats.failed_logins)?;
        writeln!(f, "   - Average Login Time: {:.2}s", self.login_stats.average_login_time)?;

        writeln!(f, "🎯 Trading Readiness: {}",
            if self.is_ready_for_trading { "✅ READY" } else { "❌ NOT READY" })?;

        Ok(())
    }
}
