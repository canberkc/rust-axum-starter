use super::PlayerError;
use crate::domain::player::Player;
use uuid::Uuid;

pub trait PlayerRepository: Send + Sync {
    fn list(&self) -> impl Future<Output = Result<Vec<Player>, PlayerError>> + Send;
    fn insert(&self, player: Player) -> impl Future<Output = Result<(), PlayerError>> + Send;
    fn delete(&self, id: Uuid) -> impl Future<Output = Result<bool, PlayerError>> + Send;
}
