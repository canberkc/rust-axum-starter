use super::{health, players};
use crate::application::players::{PlayerRepository, PlayerService};
use axum::{Router, routing::get};

pub fn router<R: PlayerRepository + 'static>(service: PlayerService<R>) -> Router {
    Router::new()
        .route("/", get(health::root))
        .route("/healthcheck", get(health::healthcheck))
        .merge(players::router(service))
}
