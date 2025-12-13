use rocket::{get, State};
use rocket::http::Status;

use crate::gateway::types::GatewayConfig;
use crate::gateway::call_location::call_location;
use crate::limits;
use reqwest::Client as ReqwestClient;
use std::collections::HashMap;
use std::sync::Arc;
use redis::Client as RedisClient;

#[get("/<extra..>")]
pub async fn proxy(
    extra: std::path::PathBuf,
    origin: &rocket::http::uri::Origin<'_>,
    cfg: &State<GatewayConfig>,
    client: &State<ReqwestClient>,
    redis: &State<Arc<RedisClient>>,
)-> (Status, String) {
    let full_path = origin.path().as_str();

    let matched = cfg.servers.iter().find(|loc| full_path.starts_with(&loc.route));
    let location = match matched {
        Some(l) => l,
        None => return (Status::NotFound, "No matching location".to_string()),
    };

    let url_template = format!("http://{}:{}", location.host, location.port);

    let path_params: HashMap<String, String> = HashMap::new();
    let mut query: HashMap<String, String> = HashMap::new();
    if let Some(qs) = origin.query() {
        for (k, v) in url::form_urlencoded::parse(qs.as_bytes()) {
            query.insert(k.into_owned(), v.into_owned());
        }
    }

    let headers: HashMap<String, String> = HashMap::new();

    let redis_client = redis.inner().clone();

    // Connections
    let conn_key = format!("conn:{}", location.route);
    match limits::get_current_connections::incr_connections(&redis_client, &conn_key) {
        Ok(curr) => {
            let max_conn = location.max_connections.unwrap_or(cfg.max_connections);
            if curr > max_conn {
                let _ = limits::get_current_connections::decr_connections(&redis_client, &conn_key);
                let body = format!("Too many connections ({} > {})", curr, max_conn);
                return (Status::ServiceUnavailable, body);
            }
        }
        Err(_) => {
            return (Status::InternalServerError, "Redis error checking connections".to_string());
        }
    }

    let extra_str = if extra.as_os_str().is_empty() {
        None
    } else {
        extra.to_str()
    };

    // Rate limit and burst checks
    let rate_limit = location.rate_limit_ms.unwrap_or(cfg.global_rate_limit_ms);
    let burst_limit = location.burst_limit_ms.unwrap_or(cfg.global_burst_limit_ms);
    let window_ms = location.rate_limit_window_ms.unwrap_or(cfg.global_rate_limit_window_ms);

    let rate_key = format!("rate:{}", location.route);
    match limits::get_current_rate_hits::incr_rate_hit(&redis_client, &rate_key, window_ms) {
        Ok((count, ttl)) => {
            if count as u64 > rate_limit {
                let body = format!("Rate limit exceeded; limit={} reset_ms={}", rate_limit, ttl);
                return (Status::TooManyRequests, body);
            }
        }
        Err(_) => {
            return (Status::InternalServerError, "Redis error checking rate".to_string());
        }
    }

    let burst_key = format!("burst:{}", location.route);
    match limits::get_current_burst_hits::incr_burst_hit(&redis_client, &burst_key, window_ms) {
        Ok((count, ttl)) => {
            if count as u64 > burst_limit {
                let body = format!("Burst limit exceeded; limit={} reset_ms={}", burst_limit, ttl);
                return (Status::TooManyRequests, body);
            }
        }
        Err(_) => {
            return (Status::InternalServerError, "Redis error checking burst".to_string());
        }
    }

    // Timeout retrieval (check redis key override)
    let timeout_key = format!("timeout:{}", location.route);
    let timeout_ms = match redis::cmd("GET").arg(&timeout_key).query::<Option<String>>(&mut redis_client.get_connection().unwrap()) {
        Ok(Some(s)) => s.parse::<u64>().unwrap_or(cfg.global_timeout_ms),
        _ => location.timeout_ms.unwrap_or(cfg.global_timeout_ms),
    };

    match call_location(&*client, &url_template, &path_params, &headers, &query, None, extra_str).await {
        Ok((status, body)) => {
            let mut info = format!("Upstream status={}; timeout_ms={}", status, timeout_ms);
            if let Ok(curr) = limits::get_current_rate_hits::get_rate_count(&redis_client, &rate_key) {
                let rem = if curr as u64 > rate_limit { 0 } else { rate_limit - curr as u64 };
                info.push_str(&format!("; rate_limit_remaining={}", rem));
            }
            (Status::new(status), format!("{}\n{}", info, body))
        }
        Err(e) => (Status::InternalServerError, format!("Upstream error: {}", e)),
    }
}