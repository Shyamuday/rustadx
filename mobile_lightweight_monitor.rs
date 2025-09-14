// Lightweight mobile monitor that just checks status and provides basic UI
// Heavy trading logic runs on cloud server

use std::time::Duration;
use tokio::time::interval;
use serde_json::json;

pub struct MobileMonitor {
    cloud_server_url: String,
    local_port: u16,
}

impl MobileMonitor {
    pub fn new(cloud_server_url: String, local_port: u16) -> Self {
        Self {
            cloud_server_url,
            local_port,
        }
    }

    /// Start lightweight mobile monitor
    pub async fn start(&self) -> Result<(), Box<dyn std::error::Error>> {
        crate::trading_info!(crate::logger::LogCategory::System, 
            "📱 Starting Mobile Monitor (Lightweight)");
        
        // Start local web server for basic UI
        self.start_local_ui().await?;
        
        // Start cloud server health monitor
        self.start_cloud_monitor().await?;
        
        Ok(())
    }

    async fn start_local_ui(&self) -> Result<(), Box<dyn std::error::Error>> {
        // Simple HTTP server for mobile UI
        let routes = warp::path::end()
            .and(warp::get())
            .map(|| {
                warp::reply::html(self.get_mobile_ui_html())
            });
        
        crate::trading_info!(crate::logger::LogCategory::System, 
            "🌐 Mobile UI available at http://localhost:{}", self.local_port);
        
        warp::serve(routes)
            .run(([0, 0, 0, 0], self.local_port))
            .await;
        
        Ok(())
    }

    async fn start_cloud_monitor(&self) -> Result<(), Box<dyn std::error::Error>> {
        let mut monitor_interval = interval(Duration::from_secs(60)); // Check every minute
        
        loop {
            monitor_interval.tick().await;
            
            // Check cloud server health
            match self.check_cloud_health().await {
                Ok(status) => {
                    crate::trading_info!(crate::logger::LogCategory::System, 
                        "☁️ Cloud server status: {}", status);
                }
                Err(e) => {
                    crate::trading_warn!(crate::logger::LogCategory::System, 
                        "⚠️ Cloud server unreachable: {}", e);
                    
                    // Could implement auto-restart of cloud server here
                }
            }
        }
    }

    async fn check_cloud_health(&self) -> Result<String, reqwest::Error> {
        let client = reqwest::Client::new();
        let response = client
            .get(&format!("{}/api/status", self.cloud_server_url))
            .timeout(Duration::from_secs(10))
            .send()
            .await?;
        
        let status: serde_json::Value = response.json().await?;
        Ok(status["status"].as_str().unwrap_or("unknown").to_string())
    }

    fn get_mobile_ui_html(&self) -> String {
        format!(r#"
<!DOCTYPE html>
<html>
<head>
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Mobile Trading Monitor</title>
    <style>
        body {{ font-family: Arial; padding: 20px; background: #f0f0f0; }}
        .card {{ background: white; padding: 20px; border-radius: 10px; margin: 10px 0; }}
        .status {{ font-size: 18px; font-weight: bold; }}
        .online {{ color: green; }}
        .offline {{ color: red; }}
    </style>
</head>
<body>
    <h1>📱 Mobile Trading Monitor</h1>
    
    <div class="card">
        <div class="status" id="cloudStatus">Checking...</div>
        <p>Cloud Server: {}</p>
        <p>Local UI: http://localhost:{}</p>
    </div>
    
    <div class="card">
        <h3>Quick Actions</h3>
        <button onclick="checkStatus()">Check Status</button>
        <button onclick="openCloudUI()">Open Cloud UI</button>
    </div>
    
    <script>
        function checkStatus() {{
            fetch('{}/api/status')
                .then(response => response.json())
                .then(data => {{
                    document.getElementById('cloudStatus').textContent = data.status;
                    document.getElementById('cloudStatus').className = 
                        data.status === 'running' ? 'status online' : 'status offline';
                }})
                .catch(error => {{
                    document.getElementById('cloudStatus').textContent = 'Offline';
                    document.getElementById('cloudStatus').className = 'status offline';
                }});
        }}
        
        function openCloudUI() {{
            window.open('{}', '_blank');
        }}
        
        // Check status every 30 seconds
        setInterval(checkStatus, 30000);
        checkStatus();
    </script>
</body>
</html>
        "#, self.cloud_server_url, self.local_port, self.cloud_server_url, self.cloud_server_url)
    }
}
