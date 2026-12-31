use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Player {
    pub id: Uuid,
    pub name: String,
    pub lastname: String,
    pub team: String,
    pub nationality: String,
}
