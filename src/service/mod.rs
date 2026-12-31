use crate::domain::models::Player;
use sqlx::PgPool;
use uuid::Uuid;

pub async fn list_players(pool: &PgPool) -> Result<Vec<Player>, sqlx::Error> {
    sqlx::query_as("SELECT id, name, lastname, team, nationality FROM player")
        .fetch_all(pool)
        .await
}

pub async fn insert_player(pool: &PgPool, player: Player) -> Result<Uuid, sqlx::Error> {
    sqlx::query(
        "INSERT INTO player (id, name, lastname, team, nationality) VALUES ($1, $2, $3,$4, $5)",
    )
    .bind(player.id)
    .bind(player.name)
    .bind(player.lastname)
    .bind(player.team)
    .bind(player.nationality)
    .execute(pool)
    .await?;

    Ok(player.id)
}

pub async fn delete_player(pool: &PgPool, id: Uuid) -> Result<u64, sqlx::Error> {
    let affected_rows = sqlx::query("DELETE FROM player WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?
        .rows_affected();

    Ok(affected_rows)
}
