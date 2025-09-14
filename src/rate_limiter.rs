use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use chrono::{Local, Datelike, Duration as ChronoDuration};
use serde::{Serialize, Deserialize};
use log::{info, warn};
use tokio::time::{sleep, Duration, Instant};

#[derive(Serialize, Deserialize, Debug)]
struct UsageState {
    day: u32,
    count: usize,
}

pub struct UsageTracker {
    count: AtomicUsize,
    last_day: AtomicUsize,
    file_path: String,
}

impl UsageTracker {
    pub fn new(file_path: &str) -> Self {
        // Try to load previous state
        let today = Local::now().day();
        let state = if Path::new(file_path).exists() {
            fs::read_to_string(file_path)
                .ok()
                .and_then(|s| serde_json::from_str::<UsageState>(&s).ok())
                .unwrap_or(UsageState { day: today, count: 0 })
        } else {
            UsageState { day: today, count: 0 }
        };

        info!("📊 Usage tracker initialized: {} calls used today", state.count);

        Self {
            count: AtomicUsize::new(state.count),
            last_day: AtomicUsize::new(state.day as usize),
            file_path: file_path.to_string(),
        }
    }

    pub fn increment(&self) -> bool {
        let today = Local::now().day() as usize;
        let last_day = self.last_day.load(Ordering::Relaxed);

        // Reset if new day
        if today != last_day {
            info!("🌅 New day detected, resetting usage counter");
            self.count.store(0, Ordering::Relaxed);
            self.last_day.store(today, Ordering::Relaxed);
        }

        let current = self.count.fetch_add(1, Ordering::SeqCst) + 1;

        // Save state
        let state = UsageState {
            day: today as u32,
            count: current,
        };
        if let Ok(json) = serde_json::to_string(&state) {
            let _ = fs::write(&self.file_path, json);
        }

        let remaining = 5000 - current;
        if remaining <= 100 {
            warn!("⚠️ Only {} API calls remaining today", remaining);
        }

        current <= 5000
    }

    pub fn get_remaining_calls(&self) -> usize {
        let current = self.count.load(Ordering::SeqCst);
        5000_usize.saturating_sub(current)
    }

    /// If limit reached, sleep until next midnight (local time)
    pub async fn wait_until_next_day(&self) {
        let now = Local::now();
        let tomorrow = (now + ChronoDuration::days(1))
            .date_naive()
            .and_hms_opt(0, 0, 5) // 5 sec after midnight buffer
            .unwrap();

        let wait_secs = (tomorrow - now.naive_local())
            .num_seconds()
            .max(0);

        info!("🌙 Daily limit reached. Waiting {} seconds until next day...", wait_secs);

        sleep(Duration::from_secs(wait_secs as u64)).await;

        // Reset counters at start of new day
        self.count.store(0, Ordering::Relaxed);
        self.last_day.store(Local::now().day() as usize, Ordering::Relaxed);
        
        info!("✅ New day started, usage counter reset");
    }
}

#[derive(Clone)]
pub struct ApiRateLimiter {
    usage_tracker: Arc<UsageTracker>,
    request_times: Arc<std::sync::Mutex<Vec<Instant>>>,
}

impl ApiRateLimiter {
    pub fn new(usage_file: &str) -> Self {
        Self {
            usage_tracker: Arc::new(UsageTracker::new(usage_file)),
            request_times: Arc::new(std::sync::Mutex::new(Vec::new())),
        }
    }

    pub async fn wait_for_permission(&self) -> bool {
        // Check daily limit first
        let can_proceed = self.usage_tracker.increment();
        info!("🔢 Rate limiter: can_proceed={}, remaining={}", can_proceed, self.usage_tracker.get_remaining_calls());
        
        if !can_proceed {
            warn!("⚠️ Daily API limit reached, stopping download");
            return false;
        }

        // Rate limiting: allow 3 requests per second
        let now = Instant::now();
        let one_second_ago = now - Duration::from_secs(1);
        
        let mut request_times = self.request_times.lock().unwrap();
        
        // Remove requests older than 1 second
        request_times.retain(|&time| time > one_second_ago);
        
        // If we have 3 or more requests in the last second, wait
        if request_times.len() >= 3 {
            let oldest_request = request_times[0];
            let wait_time = Duration::from_secs(1) - now.duration_since(oldest_request);
            if wait_time > Duration::from_millis(0) {
                info!("⏳ Rate limiting: waiting {}ms (3 req/sec limit)", wait_time.as_millis());
                drop(request_times); // Release the lock before sleeping
                sleep(wait_time).await;
                // Re-acquire the lock after sleeping
                let mut request_times = self.request_times.lock().unwrap();
                request_times.push(now);
            } else {
                // Add current request time
                request_times.push(now);
            }
        } else {
            // Add current request time
            request_times.push(now);
        }
        true
    }

    pub fn get_remaining_calls(&self) -> usize {
        self.usage_tracker.get_remaining_calls()
    }
}
