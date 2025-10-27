use sqlx::SqlitePool;

pub async fn init_db() -> SqlitePool {
    let pool = SqlitePool::connect("sqlite://connections.db")
        .await
        .expect("Failed to connect to SQLite");

    pool
}
