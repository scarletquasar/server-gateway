use server_gateway::{create_server, GatewayConfig, Location};

#[test]
fn create_server_smoke_test_registers_routes() {
    let location = Location {
        route: "/test".to_string(),
        host: "127.0.0.1".to_string(),
        port: 8080,
        use_tls: false,
        copy_headers: false,
        copy_body: false,
        timeout_ms: None,
        rate_limit_ms: None,
        burst_limit_ms: None,
        rate_limit_window_ms: None,
        max_connections: None,
    };

    let cfg = GatewayConfig {
        servers: vec![location],
        max_connections: 100,
        global_timeout_ms: 0,
        global_rate_limit_ms: 0,
        global_burst_limit_ms: 0,
        global_rate_limit_window_ms: 0,
        redis: server_gateway::shared::redis::RedisConfig {
            url: None,
            host: Some("127.0.0.1".into()),
            port: Some(6379),
            username: None,
            password: None,
            use_tls: Some(false),
        },
    };

    create_server(&cfg);
}