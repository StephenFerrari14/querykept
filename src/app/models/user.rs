use serde::Serialize;
use sqlx::{FromRow, SqlitePool};

#[derive(Debug, Serialize, FromRow)]
pub struct User {
    pub id: String,
    pub username: String,
    pub created_at: String,
}


#[derive(Clone)]
pub struct UserRepository {
    db: SqlitePool,
}


impl UserRepository {
    pub fn new(db: SqlitePool) -> Self {
        Self { db }
    }

    pub async fn find_by_id(&self, id: String) -> Result<User, sqlx::Error> {
        let user: User = sqlx::query_as("SELECT * FROM users WHERE id = ?")
        .bind(id)
        .fetch_one(&self.db)
        .await?;
        Ok(user)
    }
}
