use api::dto::RoomDto;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct RoomEntity {
    pub room_id: Uuid,
    pub room_data: sqlx::types::Json<RoomDto>,
}
