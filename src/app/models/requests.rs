use serde::Deserialize;

#[derive(Deserialize)]
pub struct SaveNoteForm {
    pub connection_id: String,
    pub query: String,
    pub selected_connection_id: Option<String>,
}

#[derive(Deserialize)]
pub struct ToggleForm {
    pub id: String,
    pub selected_connection_id: Option<String>,
}

#[derive(Deserialize)]
pub struct AddConnectionForm {
    pub name: String,
    pub r#type: String,
    pub url: String,
    pub port: i32,
    pub username: String,
    pub password: String,
}