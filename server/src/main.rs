use api::dto::UserDto;
use axum::{
    Json, Router,
    http::{HeaderMap, StatusCode, header},
    response::IntoResponse,
    routing::{get, post},
};
use axum_session::{SessionConfig, SessionLayer};
use axum_session_sqlx::{SessionPgSession, SessionPgSessionStore};
use poker::room::{is_room_exists, ROOM_ID_CONST, USER_NAME_CONST};
use sqlx::{
    Error,
    postgres::{PgConnectOptions, PgPoolOptions},
};
use tokio::net::TcpListener;
use uuid::Uuid;

#[tokio::main]
async fn main() {
    // initialize tracing
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();

    let poll = connect_to_database()
        .await
        .expect("Couldn't connect to database");

    //This Defaults as normal Cookies.
    //To enable Private cookies for integrity, and authenticity please check the next Example.
    let session_config = SessionConfig::default().with_table_name("sessions_table");

    // create SessionStore and initiate the database tables
    let session_store = SessionPgSessionStore::new(Some(poll.clone().into()), session_config)
        .await
        .unwrap();

    // build our application with some routes
    let app = Router::new()
        .route("/greet", get(greet))
        .route("/room", post(create_room))
        .layer(SessionLayer::new(session_store));

    let listener = TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn greet(session: SessionPgSession) -> String {
    let mut count: usize = session.get("count").unwrap_or(0);

    count += 1;
    session.set("count", count);

    count.to_string()
}

async fn create_room(session: SessionPgSession, Json(user): Json<UserDto>) -> impl IntoResponse {
    let mut headers = HeaderMap::new();
    headers.insert(header::CONTENT_TYPE, "application/json".parse().unwrap());

    if is_room_exists(&session) {
        return (
            StatusCode::ACCEPTED,
            headers,
            Json(UserDto::from_option(
                session.get(ROOM_ID_CONST),
                session.get(USER_NAME_CONST),
            )),
        );
    }

    let room_id = Uuid::new_v4();
    session.set("user_name", user.get_name());
    session.set("room_id", room_id);
    (
        StatusCode::CREATED,
        headers,
        Json(UserDto::from_option(
            session.get("user_name"),
            session.get("room_id"),
        )),
    )
}

async fn connect_to_database() -> Result<sqlx::Pool<sqlx::Postgres>, Error> {
    //dotenv::from_filename("./db/.env").unwrap();
    // let db = PockerDB::new().await;
    let mut connect_opts = PgConnectOptions::new();
    connect_opts = connect_opts
        .database("scrum_poker_db")
        .username("testUser")
        .password("testPass")
        .host("127.0.0.1")
        .port(54322);

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect_with(connect_opts)
        .await
        .unwrap();
    Ok(pool)
}
