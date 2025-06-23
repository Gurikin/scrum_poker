use api::dto::RoomDto;
use sqlx::{Pool, Postgres, Transaction, postgres::PgPoolOptions, types::Json};
use tracing::warn;
use uuid::Uuid;

use crate::{
    error::{DbError, DbResult},
    model::RoomEntity,
};

#[derive(Clone)]
pub struct ScrumPokerDb {
    pool: Pool<Postgres>,
}

extern crate dotenv;

impl ScrumPokerDb {
    pub async fn update_room_by_id(&self, room_id: Uuid, room_data: &RoomDto) -> DbResult<()> {
        let mut tx = self.pool.begin().await?;
        let result = self.update_room_by_id_tx(room_id, room_data, &mut tx).await;

        match self.close_transaction(result, tx).await {
            Ok(room) => DbResult::Ok(room),
            Err(e) => {
                warn!("{}", e);
                DbResult::Err(e)
            }
        }
    }

    async fn update_room_by_id_tx(
        &self,
        room_id: Uuid,
        room_data: &RoomDto,
        tx: &mut Transaction<'_, Postgres>,
    ) -> DbResult<()> {
        match sqlx::query!(
            "update room set room_data=$1::jsonb where room_id = $2",
            Json(room_data) as _,
            room_id
        )
        .execute(&mut **tx)
        .await
        {
            Ok(_) => DbResult::Ok(()),
            Err(e) => {
                warn!("{}", e);
                DbResult::Err(DbError::from(e))
            }
        }
    }

    pub async fn get_room_by_id(&self, room_id: Uuid) -> DbResult<RoomEntity> {
        let mut tx = self.pool.begin().await?;
        let result = self.get_room_by_id_tx(room_id, &mut tx).await;

        match self.close_transaction(result, tx).await {
            Ok(room) => DbResult::Ok(room),
            Err(e) => {
                warn!("{}", e);
                DbResult::Err(e)
            }
        }
    }

    async fn get_room_by_id_tx(
        &self,
        room_id: Uuid,
        tx: &mut Transaction<'_, Postgres>,
    ) -> DbResult<RoomEntity> {
        match sqlx::query_as::<_, RoomEntity>("select * from room where room_id = $1")
            .bind(room_id)
            .fetch_one(&mut **tx)
            .await
        {
            Ok(room) => DbResult::Ok(room),
            Err(e) => {
                warn!("{}", e);
                DbResult::Err(DbError::from(e))
            }
        }
    }

    pub async fn create_room(&self, room: &RoomDto) -> DbResult<()> {
        let mut tx = self.pool.begin().await?;
        let result = self.create_room_tx(room, &mut tx).await;

        match self.close_transaction(result, tx).await {
            Ok(_) => DbResult::Ok(()),
            Err(e) => {
                warn!("{}", e);
                DbResult::Err(e)
            }
        }
    }

    async fn create_room_tx(
        &self,
        room: &RoomDto,
        tx: &mut Transaction<'_, Postgres>,
    ) -> DbResult<()> {
        match sqlx::query!(
            "insert into room (room_id, room_data) values ($1, $2)",
            room.room_id,
            Json(room) as _,
        )
        .execute(&mut **tx)
        .await
        {
            Ok(_) => DbResult::Ok(()),
            Err(e) => {
                warn!("{}", e);
                DbResult::Err(DbError::from(e))
            }
        }
    }

    pub async fn new() -> Self {
        dotenv::from_filename("./scrum_poker_db/.env").unwrap();
        let conn_str = std::env::var("DATABASE_URL").unwrap_or("postgresql://localhost?port=54322&dbname=gogame_test_db&user=testUser&password=testPass".to_string());
        let max_conn = std::env::var("MAX_DB_CONNECTIONS").unwrap_or("10".to_string());
        let pool = PgPoolOptions::new()
            .max_connections(max_conn.parse::<u32>().unwrap())
            .connect(&conn_str)
            .await
            .unwrap();
        sqlx::migrate!("./migrations")
            .run(&pool)
            .await
            .expect("Error running DB migrations");
        Self { pool }
    }

    async fn close_transaction<T>(
        &self,
        result: DbResult<T>,
        tx: Transaction<'_, Postgres>,
    ) -> DbResult<T> {
        if result.is_ok() {
            let _ = tx.commit().await;
        } else {
            let _ = tx.rollback().await;
        }
        result
    }
}
