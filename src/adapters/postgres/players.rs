use crate::{
    application::players::{PlayerError, PlayerRepository},
    domain::player::Player,
};
use sqlx::PgPool;
use uuid::Uuid;

pub struct PostgresPlayerRepository {
    pool: PgPool,
}

impl PostgresPlayerRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[derive(sqlx::FromRow)]
struct PlayerRow {
    id: Uuid,
    name: String,
    lastname: String,
    team: String,
    nationality: String,
}

impl From<PlayerRow> for Player {
    fn from(row: PlayerRow) -> Self {
        Self {
            id: row.id,
            name: row.name,
            lastname: row.lastname,
            team: row.team,
            nationality: row.nationality,
        }
    }
}

fn storage_error(error: sqlx::Error) -> PlayerError {
    tracing::error!(%error, "player database operation failed");
    PlayerError::Storage
}

impl PlayerRepository for PostgresPlayerRepository {
    async fn list(&self) -> Result<Vec<Player>, PlayerError> {
        let rows = sqlx::query_as::<_, PlayerRow>(
            "SELECT id, name, lastname, team, nationality FROM player",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(storage_error)?;
        Ok(rows.into_iter().map(Player::from).collect())
    }

    async fn insert(&self, player: Player) -> Result<(), PlayerError> {
        sqlx::query(
            "INSERT INTO player (id, name, lastname, team, nationality) VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(player.id)
        .bind(player.name)
        .bind(player.lastname)
        .bind(player.team)
        .bind(player.nationality)
        .execute(&self.pool)
        .await
        .map_err(storage_error)?;
        Ok(())
    }

    async fn delete(&self, id: Uuid) -> Result<bool, PlayerError> {
        let result = sqlx::query("DELETE FROM player WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(storage_error)?;
        Ok(result.rows_affected() > 0)
    }
}
