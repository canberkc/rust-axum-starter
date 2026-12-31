use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::domain::models::{AppState, Player, PlayerDTO};
use crate::service::{delete_player, insert_player, list_players};

pub async fn root() -> &'static str {
    "Rust AXUM"
}

pub async fn healthcheck() -> &'static str {
    "Hi I am great, don't worry :)"
}

type DatabaseError = (StatusCode, Json<Value>);

pub async fn players(State(state): State<AppState>) -> Result<Json<Vec<Player>>, DatabaseError> {
    let players = list_players(&state.pool).await.map_err(database_error)?;
    Ok(Json(players))
}

pub async fn add_player(
    State(state): State<AppState>,
    Json(player_dto): Json<PlayerDTO>,
) -> Result<Json<Uuid>, DatabaseError> {
    let player = Player {
        id: Uuid::new_v4(),
        name: player_dto.name,
        lastname: player_dto.lastname,
        team: player_dto.team,
        nationality: player_dto.nationality,
    };

    let player_id = insert_player(&state.pool, player)
        .await
        .map_err(database_error)?;

    Ok(Json(player_id))
}

pub async fn del_player(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, DatabaseError> {
    let affected_rows = delete_player(&state.pool, id)
        .await
        .map_err(database_error)?;

    let response = if affected_rows == 0 {
        json!({
            "status": "fail",
            "message": format!("Note with ID: {} not found", id)
        })
    } else {
        json!({"message": format!("Player with id: {id} has been deleted.")})
    };
    Ok(Json(response))
}

fn database_error(error: sqlx::Error) -> DatabaseError {
    tracing::error!(%error, "player database operation failed");
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(json!({"message": "Database operation failed"})),
    )
}
