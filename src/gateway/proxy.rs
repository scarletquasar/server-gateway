use rocket::{get, State};
use rocket::http::Status;

use crate::gateway::types::GatewayConfig;
use crate::gateway::call_location::call_location;
use reqwest::Client as ReqwestClient;
use std::collections::HashMap;

#[get("/<extra..>")]
pub async fn proxy(
    extra: std::path::PathBuf,
    origin: &rocket::http::uri::Origin<'_>,
    cfg: &State<GatewayConfig>,
    client: &State<ReqwestClient>,
) -> (Status, String) {
    let full_path = origin.path().as_str();

    let matched = cfg.servers.iter().find(|loc| full_path.starts_with(&loc.route));
    let location = match matched {
        Some(l) => l,
        None => return (Status::NotFound, "No matching location".into()),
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

    let extra_str = if extra.as_os_str().is_empty() {
        None
    } else {
        extra.to_str()
    };

    match call_location(&*client, &url_template, &path_params, &headers, &query, None, extra_str).await {
        Ok((status, body)) => (Status::new(status), body),
        Err(e) => (Status::InternalServerError, format!("Upstream error: {}", e)),
    }
}