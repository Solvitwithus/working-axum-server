use axum::{
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use chrono::Utc;
use sea_orm::{ActiveModelTrait, Set};
use serde::Deserialize;
use serde_json::json;

use crate::notes::entity::ActiveModel;

#[derive(Deserialize)]
pub struct NotePayload {
    title: String,
    content: Option<String>,
}

pub async fn handle_notes_posting(
    State(db): State<sea_orm::DatabaseConnection>,
    Json(payload): Json<NotePayload>,
) -> impl IntoResponse {
    let new_note = ActiveModel {
        title: Set(payload.title),
        content: Set(payload.content),
        created_at: Set(Utc::now()),
        ..Default::default()
    };

    match new_note.insert(&db).await {
        Ok(inserted) => {
            // Convert the inserted ActiveModel into JSON
            (StatusCode::CREATED, Json(json!(inserted)))
        }
        Err(e) => {
            eprintln!("DB Error: {e:?}");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({
                    "error": "Failed to create note",
                    "details": e.to_string()
                }))
            )
        }
    }
}
