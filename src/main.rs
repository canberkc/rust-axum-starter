use std::env;
use std::net::SocketAddr;

use anyhow::Context;
use axum::Router;
use axum::routing::{delete, get, post};
use sqlx::postgres::PgConnectOptions;
use sqlx::{ConnectOptions, PgPool};
use tracing::info;

use crate::domain::models::AppState;
use crate::handler::default::{add_player, del_player, healthcheck, players, root};

mod domain;
mod handler;
mod service;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();

    let database_url = match env::var("DATABASE_URL") {
        Ok(url) => url,
        Err(env::VarError::NotPresent) => "postgres://test:test@localhost:5432/test".into(),
        Err(error) => return Err(error).context("could not read DATABASE_URL"),
    };
    let options = database_url
        .parse::<PgConnectOptions>()
        .context("invalid DATABASE_URL")?
        .disable_statement_logging();
    let pool = PgPool::connect_with(options)
        .await
        .context("could not connect to PostgreSQL")?;
    let app = router(AppState { pool });

    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .with_context(|| format!("could not bind to {addr}"))?;
    info!("listening on {}", addr);
    axum::serve(listener, app)
        .await
        .context("HTTP server failed")
}

fn router(state: AppState) -> Router {
    Router::new()
        .route("/", get(root))
        .route("/healthcheck", get(healthcheck))
        .route("/players", get(players))
        .route("/players/player", post(add_player))
        .route("/players/{id}", delete(del_player))
        .with_state(state)
}

#[cfg(test)]
mod tests {
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use sqlx::PgPool;
    use tower::ServiceExt;

    use super::{AppState, router};

    #[tokio::test]
    async fn delete_route_rejects_an_invalid_player_id() {
        let pool = PgPool::connect_lazy("postgres://localhost/test").unwrap();
        let request = Request::delete("/players/invalid")
            .body(Body::empty())
            .unwrap();

        let response = router(AppState { pool }).oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }
}
