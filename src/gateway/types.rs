use serde::{Deserialize, Serialize};
use crate::shared::redis::RedisConfig;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Location {
    pub route: String,
    pub host: String,
    pub port: u16,
    pub use_tls: bool,
    pub copy_headers: bool,
    pub copy_body: bool,
    pub timeout_ms: Option<u64>,
    pub rate_limit_ms: Option<u64>,
    pub burst_limit_ms: Option<u64>,
    pub rate_limit_window_ms: Option<u64>,
    pub max_connections: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GatewayConfig {
    pub servers: Vec<Location>,
    pub max_connections: usize,
    pub global_timeout_ms: u64,
    pub global_rate_limit_ms: u64,
    pub global_burst_limit_ms: u64,
    pub global_rate_limit_window_ms: u64,
    pub redis: RedisConfig,
}