// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-uptime CLI

use sigmaos_uptime::UptimeInfo;
use std::env;
use std::process::ExitCode;

const USAGE: &str = "sigmaos-uptime — SigmaOS system uptime monitoring tool\n\n\
     Usage:\n  \
       sigmaos-uptime [--seconds|--json]\n  \
       sigmaos-uptime --help";

fn usage() -> ! {
    eprintln!("{USAGE}");
    std::process::exit(2);
}

fn help() -> ! {
    println!("{USAGE}");
    std::process::exit(0);
}

fn main() -> ExitCode {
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
        Some("-h") | Some("--help") => help(),
        None => println!("{}", info.human_readable()),
        _ => usage(),
    }
    ExitCode::SUCCESS
}
