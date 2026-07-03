use serde::{Deserialize, Serialize};

#[derive(serde::Deserialize)]
pub struct OrderInput {
    pub table_number: u8,
    pub items: Vec<String>,
}

#[derive(Debug, sqlx::FromRow)]
pub struct DbOrder {
    pub id: i64,
    pub table_number: i32,
    #[sqlx(json)]
    pub items: String,
    pub status: String,
}