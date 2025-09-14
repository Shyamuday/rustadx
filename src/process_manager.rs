use anyhow::Result;
use std::process::Command;
use crate::logger::LogCategory;

/// Process management utilities for the trading system
pub struct ProcessManager;

impl ProcessManager {
    /// Check if there are any running trading processes and prevent duplicate instances
    pub fn check_running_processes() -> Result<()> {
        crate::trading_info!(LogCategory::System, "🔍 Checking for running trading processes");
        
        // Get current process PID to exclude self
        let current_pid = std::process::id();
        
        // Check for running zerodha-kite-rust processes
        let output = Command::new("ps")
            .args(&["aux"])
            .output()?;
        
        let stdout = String::from_utf8_lossy(&output.stdout);
        let lines: Vec<&str> = stdout.lines().collect();
        
        let mut running_processes = Vec::new();
        for line in lines {
            if line.contains("zerodha-kite-rust") && !line.contains("grep") {
                // Extract PID from the line and exclude current process
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() > 1 {
                    if let Ok(pid) = parts[1].parse::<u32>() {
                        if pid != current_pid {
                            // Only consider actual binary processes, not shell commands running cargo
                            if !line.contains("cargo run") && !line.contains("zsh -c") && !line.contains("snap=") {
                                running_processes.push(line);
                            }
                        }
                    }
                }
            }
        }
        
        if !running_processes.is_empty() {
            crate::trading_warn!(LogCategory::System, "⚠️ Found {} running trading processes", running_processes.len());
            
            for process in &running_processes {
                crate::trading_warn!(LogCategory::System, "Running process detected: {}", process);
            }
            
            // Extract PID and show live logs
            for process in &running_processes {
                let parts: Vec<&str> = process.split_whitespace().collect();
                if parts.len() > 1 {
                    if let Ok(pid) = parts[1].parse::<u32>() {
                        crate::trading_info!(LogCategory::System, "📋 Process PID {} is running, checking activity", pid);
                        
                        // Check if process is actively using CPU
                        if let Ok(ps_output) = Command::new("ps")
                            .args(&["-p", &pid.to_string(), "-o", "pid,pcpu,pmem,time,command"])
                            .output() {
                            let ps_content = String::from_utf8_lossy(&ps_output.stdout);
                            crate::trading_info!(LogCategory::System, "📊 Process statistics for PID {}: {}", pid, ps_content.lines().skip(1).collect::<Vec<_>>().join("\n"));
                        }
                        
                        // Show recent logs from the most recent log file
                        let log_files = [
                            "logs/trading.log",
                            "logs/errors.log", 
                            "logs/system.log",
                            "test_execution.log"
                        ];
                        
                        for log_file in &log_files {
                            if std::path::Path::new(log_file).exists() {
                                if let Ok(log_output) = Command::new("tail")
                                    .args(&["-10", log_file])
                                    .output() {
                                    let log_content = String::from_utf8_lossy(&log_output.stdout);
                                    crate::trading_info!(LogCategory::System, "📄 Recent activity from {}: {}", log_file, log_content);
                                }
                                break;
                            }
                        }
                        
                        // Show what the process is currently doing
                        crate::trading_info!(LogCategory::System, "💡 To see live logs, run: cargo run logs or tail -f logs/trading.log");
                    }
                }
            }
            
            crate::trading_error!(LogCategory::System, "❌ Cannot start new process while others are running! Please kill existing processes first.");
            
            return Err(anyhow::anyhow!("Process already running"));
        }
        
        crate::trading_info!(LogCategory::System, "✅ No running processes found, safe to start");
        Ok(())
    }

    /// Show live logs for a specific process
    pub fn show_live_logs(pid: u32) -> Result<()> {
        crate::trading_info!(LogCategory::System, "🔴 Starting live log monitoring for process PID {}", pid);
        
        // Find the most recent log file
        let log_files = [
            "logs/trading.log",
            "logs/errors.log", 
            "logs/system.log",
            "test_execution.log"
        ];
        
        let mut log_file = None;
        for file in &log_files {
            if std::path::Path::new(file).exists() {
                log_file = Some(file);
                break;
            }
        }
        
        if let Some(file) = log_file {
            crate::trading_info!(LogCategory::System, "📄 Monitoring log file: {}", file);
            
            // Use tail -f to show live logs
            let mut child = Command::new("tail")
                .args(&["-f", file])
                .spawn()?;
            
            // Wait for the process to finish or be interrupted
            let _ = child.wait();
        } else {
            crate::trading_warn!(LogCategory::System, "⚠️ No log files found to monitor");
        }
        
        Ok(())
    }

    /// Find running trading processes for log monitoring
    pub fn find_running_processes_for_logs() -> Result<Vec<String>> {
        let output = Command::new("ps")
            .args(&["aux"])
            .output()?;
        
        let stdout = String::from_utf8_lossy(&output.stdout);
        let lines: Vec<&str> = stdout.lines().collect();
        
        let mut running_processes = Vec::new();
        for line in lines {
            if line.contains("zerodha-kite-rust") && !line.contains("grep") && !line.contains("logs") {
                running_processes.push(line.to_string());
            }
        }
        
        Ok(running_processes)
    }
}
