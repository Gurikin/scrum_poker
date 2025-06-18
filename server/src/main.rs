use api::dto::{EstimatesDto, RoomDto, UserDto, UserEstimateDto};
use axum::{
    Json, Router,
    extract::{Path, State},
    http::{
        HeaderMap, HeaderValue, Method, StatusCode,
        header::{self, AUTHORIZATION, CONTENT_TYPE},
        request::Parts as RequestParts,
    },
    response::IntoResponse,
    routing::{get, patch, post, put},
};
use axum_session::{SessionConfig, SessionLayer};
use axum_session_sqlx::{SessionPgSession, SessionPgSessionStore};
use error::HttpServerError;
use poker::room::get_room_from_session;
use scrum_poker_db::scrum_poker_db::ScrumPokerDb;
use serde::Serialize;
use sqlx::{
    Error,
    postgres::{PgConnectOptions, PgPoolOptions},
};
use tokio::net::TcpListener;
use tower_http::cors::{AllowMethods, AllowOrigin};
use tracing::{debug, info};
use uuid::Uuid;

mod error;

#[tokio::main]
async fn main() {
    // initialize tracing
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::DEBUG)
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

    dotenv::from_filename("./scrum_poker_db/.env").unwrap();
    // build DB state
    let scrum_poker_db = ScrumPokerDb::new().await;
    let cors_layer = tower_http::cors::CorsLayer::new()
        .allow_credentials::<bool>("true".parse().unwrap())
        .allow_origin(AllowOrigin::predicate(
            |origin: &HeaderValue, parts: &RequestParts| {
                parts.headers.contains_key("Origin")
                    && origin.eq(&HeaderValue::from_static("http://localhost:3000"))
            },
        ))
        .allow_methods(AllowMethods::list([
            Method::GET,
            Method::POST,
            Method::OPTIONS,
            Method::PUT,
            Method::PATCH,
        ]))
        .allow_headers([CONTENT_TYPE, AUTHORIZATION]);

    // build our application with some routes
    let app = Router::new()
        .route("/greet", get(greet))
        .route("/room", post(create_room))
        .route("/room/{room_id}", get(get_room))
        .route("/room/{room_id}", put(user_estimate))
        .route("/room/{room_id}", patch(add_participant))
        .route("/room/{room_id}/estimates/show", patch(toggle_is_shown))
        .layer(SessionLayer::new(session_store))
        .layer(tower_http::trace::TraceLayer::new_for_http())
        .layer(cors_layer)
        .with_state(scrum_poker_db);

    let listener = TcpListener::bind("0.0.0.0:8080").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn greet(session: SessionPgSession) -> String {
    let mut count: usize = session.get("count").unwrap_or(0);

    count += 1;
    session.set("count", count);

    count.to_string()
}

async fn create_room(
    State(db): State<ScrumPokerDb>,
    session: SessionPgSession,
    Json(user): Json<UserDto>,
) -> impl IntoResponse {
    if let Some(room) = get_room_from_session(&session) {
        debug!("room already exists");
        return create_response(StatusCode::ACCEPTED, room);
    }

    let room_id = Uuid::new_v4();
    let room = RoomDto::new(room_id, vec![user]);
    debug!("Room was not exists, so create it: {:?}", room);
    match db.create_room(&room).await {
        Ok(_) => {
            session.set("room", room.clone());
            create_response(StatusCode::CREATED, room)
        }
        Err(_) => todo!(),
    }
}

async fn get_room(
    State(db): State<ScrumPokerDb>,
    session: SessionPgSession,
    Path(room_id): Path<Uuid>,
) -> impl IntoResponse {
    info!("Session: {:?}", session);
    match db.get_room_by_id(room_id).await {
        Ok(room) => create_response(StatusCode::OK, Ok(room.room_data.0)),
        Err(err) => create_response(StatusCode::NOT_FOUND, Err(HttpServerError::from(err))),
    }
}

async fn user_estimate(
    State(db): State<ScrumPokerDb>,
    Path(room_id): Path<Uuid>,
    Json(user_estimate): Json<UserEstimateDto>,
) -> impl IntoResponse {
    match db.get_room_by_id(room_id).await {
        Ok(mut room) => {
            let room_dto = &mut room.room_data.0;
            room_dto.set_estimate(&user_estimate);
            info!("RoomDto with estimate: {:?}", room_dto);
            match db.update_room_by_id(room_id, &room.room_data.0).await {
                Ok(_) => create_response(StatusCode::ACCEPTED, Ok(room.room_data.0)),
                Err(err) => create_response(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Err(HttpServerError::from(err)),
                ),
            }
        }
        Err(err) => create_response(StatusCode::NOT_FOUND, Err(HttpServerError::from(err))),
    }
}

async fn add_participant(
    State(db): State<ScrumPokerDb>,
    Path(room_id): Path<Uuid>,
    Json(user): Json<UserDto>,
) -> impl IntoResponse {
    match db.get_room_by_id(room_id).await {
        Ok(mut room) => {
            let room_dto = &mut room.room_data.0;
            room_dto.add_participant(&user);
            info!("RoomDto: add participant {}", user.get_name());
            match db.update_room_by_id(room_id, &room.room_data.0).await {
                Ok(_) => create_response(StatusCode::ACCEPTED, Ok(room.room_data.0)),
                Err(err) => create_response(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Err(HttpServerError::from(err)),
                ),
            }
        }
        Err(err) => create_response(StatusCode::NOT_FOUND, Err(HttpServerError::from(err))),
    }
}

async fn toggle_is_shown(
    State(db): State<ScrumPokerDb>,
    Path(room_id): Path<Uuid>,
    Json(estimates): Json<EstimatesDto>,
) -> impl IntoResponse {
    match db.get_room_by_id(room_id).await {
        Ok(mut room) => {
            let room_dto = &mut room.room_data.0;
            room_dto.toggle_is_shown(estimates.is_shown);
            info!("RoomDto: change is_shown to {}", estimates.is_shown);
            match db.update_room_by_id(room_id, &room.room_data.0).await {
                Ok(_) => create_response(StatusCode::ACCEPTED, Ok(room.room_data.0)),
                Err(err) => create_response(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Err(HttpServerError::from(err)),
                ),
            }
        }
        Err(err) => create_response(StatusCode::NOT_FOUND, Err(HttpServerError::from(err))),
    }
}

fn create_response<T>(status: StatusCode, body: T) -> impl IntoResponse
where
    T: Serialize,
{
    let mut headers = HeaderMap::new();
    headers.insert(header::CONTENT_TYPE, "application/json".parse().unwrap());
    (status, headers, Json(body))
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
