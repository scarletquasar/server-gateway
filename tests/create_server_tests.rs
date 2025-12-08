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
    };

    let cfg = GatewayConfig {
        servers: vec![location],
        max_connections: 100,
        global_timeout_ms: 0,
        global_rate_limit_ms: 0,
        global_burst_limit_ms: 0,
        global_rate_limit_window_ms: 0,
    };

    create_server(&cfg);
}