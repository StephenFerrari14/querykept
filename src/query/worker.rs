use std::sync::mpsc::{Receiver, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime};
use chrono::Local;
use sqlx::{Connection, Decode, Sqlite, SqliteConnection};
use tokio::runtime::Runtime;
use uuid::Uuid;
use sqlx::Row;
use sqlx::Column;

use crate::query::db::{DbConnectionSettings, QueryResults};

pub enum WorkerMessage {
    Log(String),
    Stop,
    Status,
}

#[derive(Debug, Clone)]
pub struct WorkerAck {
    pub worker_id: Uuid,
    pub message: Option<String>,
    pub timestamp: String,
}

#[derive(Debug, Clone)]
pub struct WorkerStatus {
    pub id: Uuid,
    pub alive: bool,
    pub idle: bool,
    pub last_activity: String,
    pub uptime: String,
}

pub struct WorkerHandle {
    pub handle: JoinHandle<()>,
    pub id: Uuid,
    pub settings: DbConnectionSettings,
    pub tx: Sender<WorkerMessage>,
    pub ack_rx: Receiver<WorkerAck>,
    pub status_rx: Receiver<WorkerStatus>,
    pub start_time: SystemTime,
}

impl WorkerHandle {
    pub fn spawn(id: Uuid, settings: DbConnectionSettings) -> Self {
        // Setup
        let (tx, rx) = std::sync::mpsc::channel::<WorkerMessage>();
        let (status_tx, status_rx) = std::sync::mpsc::channel::<WorkerStatus>();

        let start_time = SystemTime::now();
        let (ack_tx, ack_rx) = std::sync::mpsc::channel::<WorkerAck>();
        let settings_clone = settings.clone();
        
        // Run loop
        let handle = thread::spawn(move || {
            let start = Instant::now();
            
            // Open sqlx connectionto database based on settings
            let rt = Runtime::new().unwrap();
            let mut connection = rt.block_on(WorkerHandle::get_connection(settings_clone));
            loop {
                // Logging every 10 seconds
                match rx.recv_timeout(Duration::from_secs(10)) {
                    Ok(WorkerMessage::Log(msg)) => {
                        let now = Local::now();
                        println!(
                            "[Worker {id}] received message: {}",
                            msg
                        );
                        let res = rt.block_on(WorkerHandle::run_query(&msg, &mut connection));
                        match &res {
                            Ok(r) => {
                                let _ = ack_tx.send(WorkerAck {
                                    worker_id: id,
                                    timestamp: now.format("%Y-%m-%d %H:%M:%S").to_string(),
                                    message: Some(serde_json::to_string(r).unwrap()),
                                });
                            },
                            Err(e) => {
                                let _ = ack_tx.send(WorkerAck {
                                    worker_id: id,
                                    timestamp: now.format("%Y-%m-%d %H:%M:%S").to_string(),
                                    message: Some(format!("[Worker {id}] Query execution failed: {}", e)),
                                });
                            }
                        }
                    }
                    Ok(WorkerMessage::Stop) => {
                        let now = Local::now();
                        let _ = ack_tx.send(WorkerAck {
                            worker_id: id,
                            timestamp: now.format("%Y-%m-%d %H:%M:%S").to_string(),
                            message: Some("Stopped".into()),
                        });
                        break;
                    }
                    Ok(WorkerMessage::Status) => {
                        let now = Local::now();
                        let uptime = Instant::now().duration_since(start);
                        let uptime_str = format!(
                            "{}h {}m {}s",
                            uptime.as_secs() / 3600,
                            (uptime.as_secs() % 3600) / 60,
                            uptime.as_secs() % 60
                        );
                        let _ = status_tx.send(WorkerStatus {
                            id,
                            alive: true,
                            idle: true,
                            last_activity: now.format("%Y-%m-%d %H:%M:%S").to_string(),
                            uptime: uptime_str,
                        });
                    }
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                        let now = Local::now();
                        println!("[Worker {id}] Logging timestamp: {}", now);
                    }
                    Err(_) => break,
                }
            }
            rt.block_on(async {
                println!("[Worker {id}] Closing database connection.");
                connection.close().await.unwrap();
            });
        });

        Self {
            handle,
            id,
            settings,
            tx,
            ack_rx,
            status_rx,
            start_time,
        }
    }

    async fn get_connection(settings: DbConnectionSettings) -> SqliteConnection {
        match settings.conn_type {
            // crate::query::db::DbConnectionType::Postgres => {
            //     let conn_str = format!(
            //         "postgres://{}:{}@{}:{}/{}",
            //         settings.username,
            //         settings.password,
            //         settings.url,
            //         settings.port,
            //         settings.name
            //     );
            //     sqlx::PgConnection::connect(&conn_str).await.unwrap()
            // }
            crate::query::db::DbConnectionType::Sqlite => {
                let conn_str = format!("sqlite://{}", settings.url);
                SqliteConnection::connect(&conn_str).await.unwrap()
            }
            _ => panic!("Unsupported database type"),
        }
    }

    pub fn get_status(&self) -> Option<WorkerStatus> {
        let mut latest = None;
        while let Ok(status) = self.status_rx.try_recv() {
            latest = Some(status);
        }
        latest
    }

    async fn run_query(query: &str, connection: &mut SqliteConnection) -> Result<QueryResults, sqlx::Error> {
        let rows = sqlx::query(query)
        .fetch_all(connection).await?;

        let mut parsed_rows: Vec<Vec<String>> = vec![];
        let mut parsed_columns: Vec<String> = vec![];

        for row in rows {
            let mut i = 0;
            let mut parsed_row: Vec<String> = vec![];
            for col in row.columns() { // Better way?
                parsed_columns.push(col.name().to_string());
                let value = row.try_get_raw(i).unwrap();
                let value_as_str = <&str as Decode<Sqlite>>::decode(value).unwrap();
                println!("Query result: {}", value_as_str);
                parsed_row.push(value_as_str.to_string());
                i = i + 1;
            }
            parsed_rows.push(parsed_row);
        }
        Ok(QueryResults {
            columns: parsed_columns,
            rows: parsed_rows,
        })
    }
}