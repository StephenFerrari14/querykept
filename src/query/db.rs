use serde::{Deserialize, Serialize};

#[derive(Clone, Debug)]
pub struct DbConnectionSettings {
  pub url: String,
  pub port: u16,
  pub name: String,
  pub username: String,
  pub password: String,
  pub conn_type: DbConnectionType,
}

#[derive(Clone, Debug)]
pub enum DbConnectionType {
  Postgres,
  Sqlite,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct QueryResults {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
}