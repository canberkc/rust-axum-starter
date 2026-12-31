mod dto;
mod handlers;
use crate::application::players::{PlayerRepository, PlayerService};
use axum::{
    Router,
    routing::{delete, get, post},
};
use std::sync::Arc;

pub(super) fn router<R: PlayerRepository + 'static>(service: PlayerService<R>) -> Router {
    Router::new()
        .route("/players", get(handlers::list::<R>))
        .route("/players/player", post(handlers::create::<R>))
        .route("/players/{id}", delete(handlers::delete::<R>))
        .with_state(Arc::new(service))
}
