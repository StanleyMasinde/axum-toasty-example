use std::env;

use axum::http::Result;
use toasty_cli::{Config, ToastyCli};

#[tokio::main]
async fn main() -> Result<()> {
    let config = Config::load().expect("Failed to load toasty config.");
    let connection_string = env::var("CONNECTION_STRING").unwrap_or_default();
    let db = toasty::Db::builder()
        .models(toasty::models!(twitter::*))
        .connect(&connection_string)
        .await
        .expect("Failed to connect to the database;");

    let cli = ToastyCli::with_config(db, config);
    cli.parse_and_run().await.expect("Failed to run the CLI.");

    Ok(())
}
