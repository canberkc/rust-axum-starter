use super::{CreatePlayer, PlayerError, PlayerRepository};
use crate::domain::player::Player;
use uuid::Uuid;

pub struct PlayerService<R> {
    repository: R,
}

impl<R: PlayerRepository> PlayerService<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn list(&self) -> Result<Vec<Player>, PlayerError> {
        self.repository.list().await
    }

    pub async fn create(&self, command: CreatePlayer) -> Result<Uuid, PlayerError> {
        let id = Uuid::new_v4();
        self.repository
            .insert(Player {
                id,
                name: command.name,
                lastname: command.lastname,
                team: command.team,
                nationality: command.nationality,
            })
            .await?;
        Ok(id)
    }

    pub async fn delete(&self, id: Uuid) -> Result<bool, PlayerError> {
        self.repository.delete(id).await
    }
}
