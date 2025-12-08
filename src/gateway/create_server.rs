use rocket::{routes, Build, Rocket};

use crate::gateway::types::GatewayConfig;
use crate::gateway::proxy::proxy as proxy_handler;
use reqwest::Client as ReqwestClient;

pub fn create_server(config: &GatewayConfig) -> Rocket<Build> {
    let client = ReqwestClient::new();

    let mut rocket = rocket::build().manage(config.clone()).manage(client);

    for location in &config.servers {
        println!(
            "Setting up route: {} -> {}:{}",
            location.route, location.host, location.port
        );

        rocket = rocket.mount(&location.route, routes![proxy_handler]);
    }

    rocket
}