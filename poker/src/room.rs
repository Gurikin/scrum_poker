use api::{consts::ROOM_FIELD_CONST, dto::RoomDto};
use axum_session_sqlx::SessionPgSession;

pub fn get_room_from_session(session: &SessionPgSession) -> Option<RoomDto> {
    session.get::<RoomDto>(ROOM_FIELD_CONST)
}
