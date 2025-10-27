use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::{FromRow, SqlitePool};

#[derive(Debug, Serialize, FromRow, Clone)]
pub struct Connection {
    pub id: String,
    pub name: String,
    pub connected: bool,
    pub url: Option<String>,
    pub port: Option<i64>,
    pub username: Option<String>, // hidden in frontend
    pub password: Option<String>, // hidden in frontend
    pub r#type: Option<String>,
    pub worker_id: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ConnectionInstance {
    pub id: String,
    pub connection_id: String,
    pub user_id: String,
    pub created_at: DateTime<Utc>,
    pub active: bool,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ConnectionNote {
    pub id: String,
    pub connection_instance_id: String,
    pub content: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Clone)]
pub struct ConnectionRepository {
    db: SqlitePool,
}

impl ConnectionRepository {
    pub fn new(db: SqlitePool) -> Self {
        ConnectionRepository { db }
    }

    pub async fn get_all(&self) -> Result<Vec<Connection>, sqlx::Error> {
       sqlx::query_as::<_, Connection>("SELECT * FROM connections")
        .fetch_all(&self.db)
        .await
    }
}

pub async fn get_connections(pool: &SqlitePool) -> Vec<Connection> {
    sqlx::query_as::<_, Connection>("SELECT * FROM connections")
        .fetch_all(pool)
        .await
        .unwrap_or_else(|_| vec![])
}