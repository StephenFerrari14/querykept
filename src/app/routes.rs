use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::{
    extract::{Extension, Form, Path, Query, State},
    response::Html,
};
use sqlx::SqlitePool;
use std::collections::HashMap;
use std::str::FromStr;
use tera::Tera;
use uuid::Uuid;

use crate::app::models::connection::get_connections;
use crate::app::models::requests::{SaveNoteForm, ToggleForm};
use crate::query::db::QueryResults;
use crate::AppState;
use crate::{
    app::{
        models::{connection::Connection, requests::AddConnectionForm, user::UserRepository},
        views::{render_connection_list, render_index},
    },
    query::db::{DbConnectionSettings, DbConnectionType},
};

/// index page
pub async fn index(
    Extension(pool): Extension<SqlitePool>,
    Extension(tmpl): Extension<Tera>,
) -> Html<String> {
    let connections = get_connections(&pool).await;
    render_index(&connections, &tmpl)
}

/// list of connections (for polling/refresh)
pub async fn connection_list(
    Extension(pool): Extension<SqlitePool>,
    Extension(tmpl): Extension<Tera>,
    Query(params): Query<HashMap<String, String>>,
) -> Html<String> {
    let connections = get_connections(&pool).await;
    render_connection_list(&connections, &tmpl, params)
}

/// select a connection
pub async fn select_connection(
    Path(conn_id): Path<String>,
    Extension(pool): Extension<SqlitePool>,
    Extension(tmpl): Extension<Tera>,
) -> Html<String> {
    let connections = sqlx::query_as::<_, Connection>("SELECT * FROM connections")
        .fetch_all(&pool)
        .await
        .unwrap();

    let mut ctx = tera::Context::new();
    ctx.insert("connections", &connections);
    ctx.insert("selected_connection_id", &conn_id);

    let rendered = tmpl.render("service_page.html", &ctx).unwrap();
    Html(rendered)
}

/// form for adding connection
pub async fn add_connection_form(Extension(tmpl): Extension<Tera>) -> Html<String> {
    let ctx = tera::Context::new();
    let rendered = tmpl.render("add_connection.html", &ctx).unwrap();
    Html(rendered)
}

pub async fn create_connection(
    Extension(pool): Extension<SqlitePool>,
    Form(form): Form<AddConnectionForm>,
) -> Response {
    let conn_id = Uuid::new_v4().to_string();

    let res = sqlx::query(
        "INSERT INTO connections (id, name, type, url, port, username, password, connected) 
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 0)",
    )
    .bind(&conn_id)
    .bind(&form.name)
    .bind(&form.r#type)
    .bind(&form.url)
    .bind(form.port)
    .bind(&form.username)
    .bind(&form.password)
    .execute(&pool)
    .await;

    if let Err(e) = res {
        eprintln!("Error inserting connection: {}", e);
        let error_message = format!(
            "<div class=\"notification is-danger\">Failed to add connection: {}</div>",
            e
        );
        return (StatusCode::OK, Html(error_message)).into_response();
    }

    let mut headers = HeaderMap::new();
    headers.insert("HX-Redirect", HeaderValue::from_static("/"));

    (
        StatusCode::OK,
        headers,
        Html("<p>Connection added. <a href=\"/\">Go back</a></p>".to_string()),
    )
        .into_response()
}

/// save note and show service result
pub async fn save_note(
    State(app_state): State<AppState>,
    Extension(pool): Extension<SqlitePool>,
    Extension(tmpl): Extension<Tera>,
    Form(form): Form<SaveNoteForm>,
) -> Html<String> {
    if form.connection_id == "None" {
        let mut ctx = tera::Context::new();
        let error_message = "No connection selected. Please select a connection first.";
        ctx.insert("error", &error_message);
        let rendered = tmpl.render("results_panel.html", &ctx).unwrap();
        return Html(rendered);
    }

    let conn: Connection =
        sqlx::query_as::<_, Connection>("SELECT * FROM connections WHERE id = ?")
            .bind(&form.connection_id)
            .fetch_one(&pool)
            .await
            .unwrap();

    if conn.connected == false {
        let mut ctx = tera::Context::new();
        let error_message = format!("{} is not connected. Please connect first.", conn.name);
        ctx.insert("error", &error_message);
        let rendered = tmpl.render("results_panel.html", &ctx).unwrap();
        return Html(rendered);
    }

    let mut ctx = tera::Context::new();

    let worker_id = uuid::Uuid::from_str(conn.worker_id.unwrap_or_default().as_str());
    let query_results = app_state.worker_manager.send_message(worker_id.unwrap(), form.query.clone());
    match query_results {
        Ok(wa) => {
            if let Some(res) = wa.message {
                // Convert res to QueryResults
                let external_result = serde_json::from_str::<QueryResults>(&res);
                match external_result {
                    Ok(results) => {
                        ctx.insert("headers", &results.columns);
                        ctx.insert("external_result", &results.rows);
                    }
                    Err(_) => {
                        ctx.insert("error", &"Failed to parse query results.");
                    },
                }
            }
        }
        Err(_) => todo!(),
    }

    let rendered = tmpl.render("results_panel.html", &ctx).unwrap();
    Html(rendered)
}

/// get user info
pub async fn get_user(
    Path(user_id): Path<String>,
    Extension(user_repo): Extension<UserRepository>,
) -> Html<String> {
    let user = user_repo.find_by_id(user_id).await.unwrap();

    Html(format!("<p>User: {} (id: {})</p>", user.username, user.id))
}

pub async fn connect_connection(
    Extension(pool): Extension<SqlitePool>,
    Extension(tmpl): Extension<Tera>,
    State(app_state): State<AppState>,
    Form(form): Form<ToggleForm>,
) -> Html<String> {
    let mut worker_manager = app_state.worker_manager;
    // Fetch the updated record
    let conn: Connection =
        sqlx::query_as::<_, Connection>("SELECT * FROM connections WHERE id = ?")
            .bind(&form.id)
            .fetch_one(&pool)
            .await
            .unwrap();

    let mut connected = conn.connected;
    connected = !connected; // Toggle the state

    let mut worker_id = None;

    if connected {
        // Here you would add logic to actually establish the connection
        println!("Connecting to {}", conn.name);
        worker_id = Some(worker_manager.spawn_worker(DbConnectionSettings {
            url: conn.url.clone().unwrap_or_default(),
            port: conn.port.unwrap_or(0) as u16,
            name: conn.name.clone(),
            username: conn.username.clone().unwrap_or_default(),
            password: conn.password.clone().unwrap_or_default(),
            conn_type: match conn.r#type.as_deref() {
                Some("Postgres") => DbConnectionType::Postgres,
                Some("Sqlite") => DbConnectionType::Sqlite,
                _ => DbConnectionType::Sqlite, // default/fallback
            },
        }));
        println!("Connected to {}", conn.name);
    } else {
        println!("Disconnecting from {}", conn.name);
        let worker_id = conn.worker_id.as_ref().unwrap();
        worker_manager.stop_worker(Uuid::from_str(worker_id.as_str()).unwrap());
        println!("Disconnected from {}", conn.name);
    }

    println!(
        "Updating connection {}: connected = {}, worker_id = {:?}",
        form.id, connected, worker_id
    );
    sqlx::query("UPDATE connections SET connected = ?, worker_id = ? WHERE id = ?")
        .bind(connected)
        .bind(worker_id.map(|u| u.to_string()))
        .bind(&form.id)
        .execute(&pool)
        .await
        .unwrap();

    let mut conn = conn.clone();
    conn.connected = connected;

    let mut ctx = tera::Context::new();

    ctx.insert("conn", &conn);
    ctx.insert(
        "selected_connection_id",
        &form.selected_connection_id.clone(),
    );

    Html(tmpl.render("connection_card.html", &ctx).unwrap())
}
