use super::*;
use crate::domain::player::Player;
use std::sync::Mutex;
use uuid::Uuid;

#[derive(Default)]
pub(crate) struct MemoryRepository {
    pub(crate) players: Mutex<Vec<Player>>,
    pub(crate) fail: bool,
}

impl MemoryRepository {
    fn players(&self) -> Result<std::sync::MutexGuard<'_, Vec<Player>>, PlayerError> {
        if self.fail {
            return Err(PlayerError::Storage);
        }
        Ok(self.players.lock().unwrap())
    }
}

impl PlayerRepository for MemoryRepository {
    async fn list(&self) -> Result<Vec<Player>, PlayerError> {
        Ok(self.players()?.clone())
    }

    async fn insert(&self, player: Player) -> Result<(), PlayerError> {
        self.players()?.push(player);
        Ok(())
    }

    async fn delete(&self, id: Uuid) -> Result<bool, PlayerError> {
        let mut players = self.players()?;
        let count = players.len();
        players.retain(|p| p.id != id);
        Ok(players.len() != count)
    }
}

fn command() -> CreatePlayer {
    CreatePlayer {
        name: "Marcin".into(),
        lastname: "Gortat".into(),
        team: "Magic".into(),
        nationality: "Poland".into(),
    }
}

#[tokio::test]
async fn creates_lists_and_deletes_players() {
    let service = PlayerService::new(MemoryRepository::default());
    let id = service.create(command()).await.unwrap();
    assert_eq!(id.get_version_num(), 4);
    let player = Player {
        id,
        name: "Marcin".into(),
        lastname: "Gortat".into(),
        team: "Magic".into(),
        nationality: "Poland".into(),
    };
    assert_eq!(service.list().await.unwrap(), vec![player]);
    assert!(service.delete(id).await.unwrap());
    assert!(!service.delete(id).await.unwrap());
    assert!(service.list().await.unwrap().is_empty());
}

#[tokio::test]
async fn propagates_storage_errors() {
    let service = PlayerService::new(MemoryRepository {
        fail: true,
        ..Default::default()
    });
    assert_eq!(service.create(command()).await, Err(PlayerError::Storage));
    assert_eq!(service.list().await, Err(PlayerError::Storage));
    assert_eq!(service.delete(Uuid::nil()).await, Err(PlayerError::Storage));
}
