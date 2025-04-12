use axum_session_sqlx::SessionPgSession;

pub const ROOM_ID_CONST: &str = "room_id";
pub const USER_NAME_CONST: &str = "user_name";

pub fn is_room_exists(session: &SessionPgSession) -> bool {
    session.get::<String>(ROOM_ID_CONST).is_some()
}