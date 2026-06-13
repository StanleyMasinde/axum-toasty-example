use std::env;

use axum::{Router, routing::get};
use twitter::{tweets::routes::routes as tweet_routes, types::AppState};

#[tokio::main]
async fn main() {
    server().await
}

async fn server() {
    let connection_string = env::var("CONNECTION_STRING").unwrap_or_default();
    let db_connection = toasty::Db::builder()
        .models(toasty::models!(crate::*))
        .connect(&connection_string)
        .await
        .expect("Failed to connect to the database.");

    let app_state = AppState { db_connection };
    let app = Router::new()
        .route("/", get(|| async { "Hello, World" }))
        .nest("/api", tweet_routes())
        .with_state(app_state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .expect("Failed to start tokio TCP listerner");
    axum::serve(listener, app)
        .await
        .expect("Failed to start Axum server.");

    println!("Server running on http://localhost:3000")
}
