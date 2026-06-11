pub mod models;
pub mod client;
pub mod routes;
pub mod handlers;
pub mod domain;
pub mod http;
pub mod infrastructure;

use std::sync::Arc;
use tokio::net::TcpListener;
use crate::client::ChronosClient;

#[tokio::main]
async fn main() {
    let client = ChronosClient::new("http://localhost:8080".to_string());

    let app = routes::create_router(Arc::new(client));

    let listener = TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Listening on http://0.0.0.0:3000");
    axum::serve(listener, app).await.unwrap();
}
