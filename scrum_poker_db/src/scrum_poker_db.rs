// use sqlx::{postgres::PgPoolOptions, Pool, Postgres, Transaction};

// use crate::error::DbResult;

// pub struct ScrumPokerDb {
//     pool: Pool<Postgres>
// }

// extern crate dotenv;

// impl ScrumPokerDb {
//     pub async fn new() -> Self {
//         dotenv::from_filename("./db/.env").unwrap();
//         let conn_str = std::env::var("DATABASE_URL").unwrap_or("postgresql://localhost?port=54322&dbname=gogame_test_db&user=testUser&password=testPass".to_string());
//         let max_conn = std::env::var("MAX_DB_CONNECTIONS").unwrap_or("10".to_string());
//         let pool = PgPoolOptions::new()
//             .max_connections(max_conn.parse::<u32>().unwrap())
//             .connect(&conn_str)
//             .await
//             .unwrap();
//         Self { pool }
//     }

//     async fn close_transaction<T>(
//         &self,
//         result: DbResult<T>,
//         tx: Transaction<'_, Postgres>,
//     ) -> DbResult<T> {
//         if result.is_ok() {
//             let _ = tx.commit().await;
//         } else {
//             let _ = tx.rollback().await;
//         }
//         result
//     }
// }
