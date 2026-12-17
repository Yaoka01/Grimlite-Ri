//! Parses `.gbot` files and reports command counts / unsupported types.
//!
//! Usage: `cargo run -p grimlite_bot --example parse_gbot -- <file.gbot>...`
//! Exit code is non-zero if any file fails to parse or contains `Unknown` commands.

use grimlite_bot::gbot::{BotCommand, BotConfig};
use std::collections::BTreeMap;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut failed = false;
    for path in std::env::args().skip(1) {
        let raw = match std::fs::read_to_string(&path) {
            Ok(raw) => raw,
            Err(e) => {
                eprintln!("{path}: read error: {e}");
                failed = true;
                continue;
            }
        };
        match BotConfig::from_gbot_json(&raw) {
            Ok(cfg) => {
                let mut unknown: BTreeMap<String, usize> = BTreeMap::new();
                for cmd in &cfg.commands {
                    if let BotCommand::Unknown { type_name, .. } = cmd {
                        *unknown.entry(type_name.clone()).or_default() += 1;
                    }
                }
                let unknown_total: usize = unknown.values().sum();
                println!(
                    "{path}: {} commands, {} unknown",
                    cfg.commands.len(),
                    unknown_total
                );
                for (name, count) in &unknown {
                    println!("  unknown {name} x{count}");
                }
                if unknown_total > 0 {
                    failed = true;
                }
            }
            Err(e) => {
                eprintln!("{path}: parse error: {e}");
                failed = true;
            }
        }
    }
    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
