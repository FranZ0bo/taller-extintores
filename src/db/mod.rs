pub mod flujo_repo;
pub mod tanda_repo;

use std::str::FromStr;
use std::time::Duration;

use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};
use sqlx::SqlitePool;

/// Alias centralizado para facilitar la futura migración a PostgreSQL (PgPool).
pub type DbPool = SqlitePool;

pub async fn conectar_y_migrar(database_url: &str) -> Result<DbPool, sqlx::Error> {
    let es_memoria = database_url.contains(":memory:");

    let mut options = SqliteConnectOptions::from_str(database_url)?
        .create_if_missing(true)
        .foreign_keys(true)
        .busy_timeout(Duration::from_secs(5));

    if !es_memoria {
        options = options.journal_mode(SqliteJournalMode::Wal);
    }

    let max_conns = if es_memoria { 1 } else { 8 };

    let pool = SqlitePoolOptions::new()
        .max_connections(max_conns)
        .connect_with(options)
        .await?;

    sqlx::migrate!("./migrations").run(&pool).await?;

    Ok(pool)
}
