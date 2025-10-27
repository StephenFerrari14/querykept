use axum::{
    routing::{get, post},
    Router,
};
use sqlx::SqlitePool;
use uuid::Uuid;
use std::{io::{self, Write as _}, net::SocketAddr};

use crate::query::{db::{DbConnectionSettings, DbConnectionType}, manager::Manager};

use tower_http::services::ServeDir;


pub mod app;
pub mod query;

use crate::app::models::user::UserRepository;

#[derive(Clone)]
struct AppState {
    db_pool: SqlitePool,
    worker_manager: Manager
}

async fn app_run() {
    let pool: SqlitePool = app::db::init_db().await;
    let tmpl = app::templates::init_templates();

    let user_repo = UserRepository::new(pool.clone());
    let connection_repo = app::models::connection::ConnectionRepository::new(pool.clone());

    let worker_manager = Manager::new();

    let app_state = AppState {
        db_pool: pool.clone(),
        worker_manager: worker_manager.clone(),
    };

    let app = Router::new()
        .route("/", get(app::routes::index))
        .route("/select/:id", get(app::routes::select_connection))
        .route("/add-connection", get(app::routes::add_connection_form))
        .route("/add-connection", post(app::routes::create_connection))
        .route("/toggle", post(app::routes::connect_connection))
        .route("/save-note", post(app::routes::save_note))
        .route("/user/:id", get(app::routes::get_user))
        .nest_service("/static", ServeDir::new("static"))
        .with_state(app_state)
        .layer(axum::Extension(pool))
        .layer(axum::Extension(tmpl))
        .layer(axum::Extension(user_repo))
        .layer(axum::Extension(connection_repo));

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Listening on {}", addr);
    axum::serve(listener, app.into_make_service()).await.unwrap();
}

fn query_run() {
    let mut manager = Manager::new();

    println!("Thread Manager Interactive Mode");
    println!("Commands:");
    println!("  spawn                      -> create a new worker");
    println!("  send <id> <message>        -> send message to worker");
    println!("  stop <id>                  -> stop a worker");
    println!("  stop_all                   -> stop all workers");
    println!("  list                       -> list all active workers");
    println!("  set_limit <seconds|off>    -> set or disable time limit");
    println!("  exit                       -> stop all workers and quit");

    loop {
        print!("> ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        if io::stdin().read_line(&mut input).is_err() {
            println!("Error reading input, try again.");
            continue;
        }

        let settings = DbConnectionSettings {
            port: 5432,
            url: "connections.db".to_string(),
            name: "sqlite".to_string(),
            username: "n/a".to_string(),
            password: "n/a".to_string(),
            conn_type: DbConnectionType::Sqlite,
        };

        let input = input.trim();
        let mut parts = input.split_whitespace();

        match parts.next() {
            Some("spawn") => {
                let id = manager.spawn_worker(settings);
                println!("Spawned worker with ID: {}", id);
            }
            Some("send") => {
                // Next part is the worker id then the rest of the parts are the message
                if let Some(id_str) = parts.next() {
                    if let Ok(id) = Uuid::parse_str(id_str) {
                        let msg: String = parts.collect::<Vec<&str>>().join(" ");
                        println!("Sending to worker {}: {}", id, msg);
                        let res = manager.send_message(id, msg.to_string());
                        println!("Result: {:?}", res);
                    } else {
                        println!("Invalid worker id");
                    }
                } else {
                    println!("Usage: send <id> <message>");
                }
            }
            Some("stop") => {
                if let Some(id_str) = parts.next() {
                    if let Ok(id) = Uuid::parse_str(id_str) {
                        manager.stop_worker(id);
                    } else {
                        println!("Invalid worker id");
                    }
                } else {
                    println!("Usage: stop <id>");
                }
            }
            Some("stop_all") => manager.stop_all(),
            Some("list") => manager.list_workers(),
            Some("set_limit") => {
                if let Some(arg) = parts.next() {
                    if arg.eq_ignore_ascii_case("off") {
                        manager.set_time_limit(None);
                    } else if let Ok(secs) = arg.parse::<u64>() {
                        manager.set_time_limit(Some(secs));
                    } else {
                        println!("Usage: set_limit <seconds|off>");
                    }
                } else {
                    println!("Usage: set_limit <seconds|off>");
                }
            }
            Some("exit") => {
                manager.stop_all();
                println!("[Manager] Exiting.");
                break;
            }
            Some(cmd) => println!("Unknown command: {}", cmd),
            None => {}
        }
    }
}


#[tokio::main]
async fn main() {
    app_run().await;
}
