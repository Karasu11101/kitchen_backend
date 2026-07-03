use axum::{routing::post, Router};
use sqlx::{Sqlite, sqlite::SqlitePool};
use std::sync::Arc;
use tokio::sync::Notify;
use tower_http::cors::CorsLayer;

pub mod models;
pub mod routes;
pub mod queue;

#[derive(Clone)]
pub struct AppState {
    pub db: SqlitePool,
    pub notifier: Arc<Notify>,
}

#[tokio::main]
async fn main() {
    let db_pool = SqlitePool::connect("sqlite:restaurant_queue.db?mode=rwc")
        .await
        .expect("Failed to connect to SQLite");

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS kitchen_queue (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            table_number INTEGER NOT NULL,
            items TEXT NOT NULL,
            status TEXT DEFAULT 'PENDING'
        );"
    ).execute(&db_pool).await.expect("Failed to boostrap database layout");

    let notifier = Arc::new(Notify::new());
    let shared_state = AppState {
        db: db_pool.clone(),
        notifier: notifier.clone()
    };

    let worker_db = db_pool.clone();
    let worker_notifier = notifier.clone();
    tokio::spawn(async move {
        queue::worker::run_printer_worker(worker_db, worker_notifier).await;
    });

    let app = Router::new()
        .route("/api/orders", post(routes::orders::create_order))
        .with_state(shared_state)
        .layer(CorsLayer::permissive());

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("Kitchen Backend running on http://127.0.0.1:3000");
    axum::serve(listener, app).await.unwrap();
}


