use std::collections::HashMap;

use axum::response::Html;
use tera::Tera;

use crate::app::models::connection::Connection;

pub fn render_index(connections: &Vec<Connection>, tmpl: &Tera) -> Html<String> {
    let mut ctx = tera::Context::new();
    ctx.insert("connections", &connections);
    ctx.insert("selected_connection_id", "None");
    let rendered = tmpl.render("index.html", &ctx).unwrap();
    Html(rendered)
}

pub fn render_connection_list(connections: &Vec<Connection>, tmpl: &Tera, params: HashMap<String, String>) -> Html<String> {
    let mut ctx = tera::Context::new();
    ctx.insert("connections", &connections);

    if let Some(selected_id) = params.get("selected_connection_id") {
        ctx.insert("selected_connection_id", selected_id);
    }

    let rendered = tmpl.render("connections_list.html", &ctx).unwrap();
    Html(rendered)
}