use std::collections::HashMap;

use hyper::{Body, Request, Response, Server};
use hyper::service::{make_service_fn, service_fn};

#[tokio::test]
async fn call_location_forwards_request() {
    use server_gateway::gateway::call_location::call_location;
    use reqwest::Client;
    use serde_json::json;

    let make_svc = make_service_fn(|_| async {
        Ok::<_, hyper::Error>(service_fn(|req: Request<Body>| async move {
            let path = req.uri().path().to_string();
            let body_bytes = hyper::body::to_bytes(req.into_body()).await.unwrap_or_default();
            let body_str = String::from_utf8_lossy(&body_bytes).to_string();
            let resp_body = format!("path:{} body:{}", path, body_str);
            Ok::<_, hyper::Error>(Response::new(Body::from(resp_body)))
        }))
    });

    let std_listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    std_listener.set_nonblocking(true).unwrap();
    let addr = std_listener.local_addr().unwrap();

    let server = Server::from_tcp(std_listener).unwrap().serve(make_svc);
    let _handle = tokio::spawn(async move {
        if let Err(e) = server.await {
            eprintln!("server error: {}", e);
        }
    });

    let client = Client::new();
    let url_template = format!("http://127.0.0.1:{}", addr.port());
    let path_params: HashMap<String, String> = HashMap::new();
    let headers: HashMap<String, String> = HashMap::new();
    let mut query: HashMap<String, String> = HashMap::new();
    query.insert("q".to_string(), "1".to_string());

    let body = Some(json!({"msg": "hello"}));
    let extra_path = Some("/foo/bar");

    let res = call_location(&client, &url_template, &path_params, &headers, &query, body, extra_path).await;
    assert!(res.is_ok(), "call_location failed: {:?}", res);
    let (status, body_text) = res.unwrap();
    assert_eq!(status, 200);
    assert!(body_text.contains("path:/foo/bar"));
    assert!(body_text.contains("hello"));
}
