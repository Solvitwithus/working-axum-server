use axum::{
    routing::post,
    Router,
    Json,
    extract::State,
    response::IntoResponse,
    http::StatusCode,
    serve,
};
use sea_orm::EntityTrait;
use dotenvy::dotenv;
use sea_orm::{Database, DatabaseConnection};
use std::env;
use std::net::SocketAddr;
use tokio::net::TcpListener;
use tower_http::cors::{CorsLayer, Any};
use serde_json::Value;
mod notes;
use notes::post_handler::handle_notes_posting;
use notes::entity::Entity as NotesEntity;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenv().ok();

    let database_url = env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set in .env");

    let db: DatabaseConnection = Database::connect(&database_url)
        .await
        .expect("Failed to connect to database");

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app = Router::new()
        .route("/notes", post(handle_notes_posting).get(get_notes))
        .with_state(db)
        .layer(cors);

    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    println!("Server running at http://{}", addr);

    let listener = TcpListener::bind(&addr).await?;
    serve(listener, app.into_make_service()).await?;

    Ok(())
}

async fn get_notes(
    State(db): State<DatabaseConnection>,
) -> impl IntoResponse {
    match NotesEntity::find().all(&db).await {
        Ok(notes) => (StatusCode::OK, Json(serde_json::json!(notes))),
        Err(err) => {
            eprintln!("DB Error: {:?}", err);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({
                "error": "Failed to fetch notes",
                "details": err.to_string()
            })))
        }
    }
}
