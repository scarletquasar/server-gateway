use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Location {
    pub route: String,
    pub host: String,
    pub port: u16,
    pub use_tls: bool,
    pub copy_headers: bool,
    pub copy_body: bool
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GatewayConfig {
    pub servers: Vec<Location>,
    pub max_connections: usize,
    pub global_timeout_ms: u64,
    pub global_rate_limit_ms: u64,
    pub global_burst_limit_ms: u64,
    pub global_rate_limit_window_ms: u64
}