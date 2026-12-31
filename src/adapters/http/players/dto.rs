use crate::{application::players::CreatePlayer, domain::player::Player};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Deserialize)]
pub(super) struct CreatePlayerRequest {
    name: String,
    lastname: String,
    team: String,
    nationality: String,
}

impl From<CreatePlayerRequest> for CreatePlayer {
    fn from(input: CreatePlayerRequest) -> Self {
        Self {
            name: input.name,
            lastname: input.lastname,
            team: input.team,
            nationality: input.nationality,
        }
    }
}

#[derive(Serialize)]
pub(super) struct PlayerResponse {
    id: Uuid,
    name: String,
    lastname: String,
    team: String,
    nationality: String,
}

impl From<Player> for PlayerResponse {
    fn from(player: Player) -> Self {
        Self {
            id: player.id,
            name: player.name,
            lastname: player.lastname,
            team: player.team,
            nationality: player.nationality,
        }
    }
}
