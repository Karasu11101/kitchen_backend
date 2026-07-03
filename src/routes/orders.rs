use axum::{extract::State, http::StatusCode, Json};
use std::sync::Arc;
use crate::AppState;
use crate::models::OrderInput;

pub async fn create_order(
    State(state): State<AppState>,
    Json(payload): Json<OrderInput>,
) -> Result<&'static str, (StatusCode, String)> {
    let items_json = serde_json::to_string(&payload.items)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

        sqlx::query("INSERT INTO kitchen_queue (table_number, items) VALUES (?,?)")
            .bind(payload.table_number as i32)
            .bind(items_json)
            .execute(&state.db)
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

        state.notifier.notify_one();

        Ok("Order placed successfully")
}