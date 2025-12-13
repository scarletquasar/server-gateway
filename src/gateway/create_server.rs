use rocket::{routes, Build, Rocket};

use crate::gateway::types::GatewayConfig;
use crate::gateway::proxy::proxy as proxy_handler;
use crate::shared::redis::RedisStore;
use reqwest::Client as ReqwestClient;
use std::sync::Arc;
use redis::Client as RedisClient;

pub fn create_server(config: &GatewayConfig) -> Rocket<Build> {
    let client = ReqwestClient::new();

    let redis_store = RedisStore::from_config(&config.redis).expect("Failed to create redis store");
    let redis_client: RedisClient = redis_store.client();

    let mut rocket = rocket::build()
        .manage(config.clone())
        .manage(client)
        .manage(Arc::new(redis_client));

    for location in &config.servers {
        println!(
            "Setting up route: {} -> {}:{}",
            location.route, location.host, location.port
        );

        rocket = rocket.mount(&location.route, routes![proxy_handler]);
    }

    rocket
}