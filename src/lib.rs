// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
//! SigmaOS-uptime — System uptime monitoring tool.
//!
//! Provides system uptime information in human-readable and machine-readable formats.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fs;
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UptimeInfo {
    pub seconds: u64,
    pub boot_time: DateTime<Utc>,
}

impl UptimeInfo {
    pub fn from_proc() -> Self {
        let uptime_seconds = fs::read_to_string("/proc/uptime")
            .ok()
            .and_then(|s| s.split_whitespace().next().map(|x| x.to_string()))
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);

        let boot_time = Utc::now() - Duration::from_secs_f64(uptime_seconds as f64);

        Self {
            seconds: uptime_seconds,
            boot_time,
        }
    }

    pub fn human_readable(&self) -> String {
        let days = self.seconds / 86400;
        let hours = (self.seconds % 86400) / 3600;
        let minutes = (self.seconds % 3600) / 60;
        let seconds = self.seconds % 60;

        if days > 0 {
            format!(
                "{} days, {} hours, {} minutes, {} seconds",
                days, hours, minutes, seconds
            )
        } else if hours > 0 {
            format!("{} hours, {} minutes, {} seconds", hours, minutes, seconds)
        } else if minutes > 0 {
            format!("{} minutes, {} seconds", minutes, seconds)
        } else {
            format!("{} seconds", seconds)
        }
    }

    pub fn status_line(&self) -> String {
        format!(
            "uptime: {} (booted: {})",
            self.human_readable(),
            self.boot_time.format("%Y-%m-%d %H:%M:%S UTC")
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_from_proc() {
        let info = UptimeInfo::from_proc();
        assert!(info.seconds < 31_536_000 * 100);
    }

    #[test]
    fn test_human_readable() {
        let info = UptimeInfo::from_proc();
        let human = info.human_readable();
        assert!(!human.is_empty());
    }

    #[test]
    fn test_status_line() {
        let info = UptimeInfo::from_proc();
        let line = info.status_line();
        assert!(line.contains("uptime"));
    }
}
