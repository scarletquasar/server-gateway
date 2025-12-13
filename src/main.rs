mod gateway {
    pub mod create_server;
    pub mod call_location;
    pub mod proxy;
    pub mod types;
}

mod shared {
    pub mod redis;
}

mod limits {
    pub mod get_current_burst_hits;
    pub mod get_current_connections;
    pub mod get_current_rate_hits;
    pub mod get_current_rate_window;
}

use gateway::create_server::create_server;
use gateway::types::GatewayConfig;
use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut config_path = String::from("./server.json");
    let mut i = 1;
    while i < args.len() {
        let arg = &args[i];
        if arg == "--config" {
            if i + 1 < args.len() {
                config_path = args[i + 1].clone();
                i += 1;
            }
        } else if arg.starts_with("--config=") {
            if let Some(val) = arg.splitn(2, '=').nth(1) {
                config_path = val.to_string();
            }
        }
        i += 1;
    }

    let contents = match fs::read_to_string(&config_path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Failed to read config file {}: {}", config_path, e);
            std::process::exit(1);
        }
    };

    let config: GatewayConfig = match serde_json::from_str(&contents) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Failed to parse config JSON: {}", e);
            std::process::exit(1);
        }
    };

    create_server(&config);
}
