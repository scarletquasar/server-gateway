use std::collections::HashMap;
use reqwest::{Client, Method};
use reqwest::header::HeaderName;
use serde_json::Value;
use url::form_urlencoded;

pub async fn call_location(
    client: &Client,
    url_template: &str,
    path_params: &HashMap<String, String>,
    headers: &HashMap<String, String>,
    query: &HashMap<String, String>,
    body: Option<Value>,
    extra_path: Option<&str>,
) -> Result<(u16, String), reqwest::Error> {
    let mut url = url_template.to_string();
    for (k, v) in path_params {
        let placeholder = format!("{{{}}}", k);
        url = url.replace(&placeholder, v);
    }

    if let Some(p) = extra_path {
        if !p.is_empty() {
            if url.ends_with('/') {
                url.push_str(p.trim_start_matches('/'));
            } else {
                url.push('/');
                url.push_str(p.trim_start_matches('/'));
            }
        }
    }

    if !query.is_empty() {
        let qs = form_urlencoded::Serializer::new(String::new())
            .extend_pairs(query.iter())
            .finish();
        if url.contains('?') {
            url.push('&');
            url.push_str(&qs);
        } else {
            url.push('?');
            url.push_str(&qs);
        }
    }

    let method = if body.is_some() { Method::POST } else { Method::GET };
    let mut req = client.request(method, &url);

    for (k, v) in headers {
        if let Ok(name) = HeaderName::from_bytes(k.as_bytes()) {
            req = req.header(name, v.as_str());
        }
    }

    if let Some(json) = body {
        req = req.json(&json);
    }

    let resp = req.send().await?;
    let status = resp.status().as_u16();
    let text = resp.text().await?;
    Ok((status, text))
}