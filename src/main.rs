use adapters::{http, postgres};
use anyhow::Context;
use application::players::PlayerService;
use std::net::SocketAddr;
use tracing::info;
mod adapters;
mod application;
mod config;
mod domain;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();
    let config = config::Config::from_env()?;
    let pool = postgres::connect(&config.database_url).await?;
    let repository = postgres::PostgresPlayerRepository::new(pool);
    let app = http::router(PlayerService::new(repository));
    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .with_context(|| format!("could not bind to {addr}"))?;
    info!("listening on {}", addr);
    axum::serve(listener, app)
        .await
        .context("HTTP server failed")
}
