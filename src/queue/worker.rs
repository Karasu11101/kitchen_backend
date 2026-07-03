use sqlx::SqlitePool;
use std::sync::Arc;
use tokio::sync::Notify;
use crate::models::DbOrder;

pub async fn run_printer_worker(db: SqlitePool, notifier: Arc<Notify>) {
    notifier.notify_one();

    loop {
        let row = sqlx::query_as::<_, DbOrder>(
            "SELECT id, table_number, items, status FROM kitchen_queue WHERE status = 'PENDING' ORDER BY id ASC LIMIT 1"
        ).fetch_optional(&db).await;

        if let Ok(Some(order)) = row {
            let _ = sqlx::query("UPDATE kitchen_queue SET status = 'PROCESSING' WHERE id = ?")
                .bind(order.id).execute(&db).await;

            // this will be converted in a log
            println!("Printing Order {} for Table {}", order.id, order.table_number);

            tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;

            let _ = sqlx::query("UPDATE kitchen_queue SET status = 'COMPLETED' WHERE id = ?")
                .bind(order.id).execute(&db).await;

            continue;
        }

        notifier.notified().await;
    }
}