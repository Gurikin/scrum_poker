use api::consts::ROOM_ID_CONST;
use axum_session_sqlx::SessionPgSession;

pub fn is_room_exists(session: &SessionPgSession) -> bool {
    session.get::<String>(ROOM_ID_CONST).is_some()
}
