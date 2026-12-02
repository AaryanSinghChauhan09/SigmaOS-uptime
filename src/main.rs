// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-uptime CLI

use sigmaos_uptime::UptimeInfo;
use std::env;
use std::process::exit;

fn usage() -> ! {
    eprintln!("sigmaos-uptime — SigmaOS system uptime monitoring tool");
    eprintln!();
    eprintln!("Usage:");
    eprintln!("  sigmaos-uptime          Show uptime in human-readable format");
    eprintln!("  sigmaos-uptime --json   Show uptime in JSON format");
    eprintln!("  sigmaos-uptime --seconds Show uptime in seconds");
    exit(2);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let info = UptimeInfo::from_proc();

    match args.first().map(|s| s.as_str()) {
        Some("--json") => {
            println!(
                "{}",
                serde_json::json!({
                    "seconds": info.seconds,
                    "boot_time": info.boot_time.to_rfc3339(),
                    "human_readable": info.human_readable()
                })
            );
        }
        Some("--seconds") => {
            println!("{}", info.seconds);
        }
        Some("-h") | Some("--help") | None => {
            println!("{}", info.human_readable());
        }
        _ => usage(),
    }
}
