use super::dto::{CreatePlayerRequest, PlayerResponse};
use crate::application::players::{PlayerError, PlayerRepository, PlayerService};
use axum::{
    Json,
    extract::{Path, State},
};
use serde_json::{Value, json};
use std::sync::Arc;
use uuid::Uuid;

type Service<R> = Arc<PlayerService<R>>;

pub(super) async fn list<R: PlayerRepository>(
    State(service): State<Service<R>>,
) -> Result<Json<Vec<PlayerResponse>>, PlayerError> {
    Ok(Json(
        service
            .list()
            .await?
            .into_iter()
            .map(PlayerResponse::from)
            .collect(),
    ))
}

pub(super) async fn create<R: PlayerRepository>(
    State(service): State<Service<R>>,
    Json(request): Json<CreatePlayerRequest>,
) -> Result<Json<Uuid>, PlayerError> {
    Ok(Json(service.create(request.into()).await?))
}

pub(super) async fn delete<R: PlayerRepository>(
    State(service): State<Service<R>>,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, PlayerError> {
    let response = if !service.delete(id).await? {
        json!({
            "status": "fail",
            "message": format!("Note with ID: {id} not found")
        })
    } else {
        json!({"message": format!("Player with id: {id} has been deleted.")})
    };
    Ok(Json(response))
}
