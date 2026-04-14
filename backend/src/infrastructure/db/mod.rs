pub mod entities;
pub mod pg_history_repository;
pub mod pg_machine_repository;

use anyhow::Result;
use sea_orm::DatabaseConnection;

pub async fn connect(database_url: &str) -> Result<DatabaseConnection> {
    let db = sea_orm::Database::connect(database_url).await?;
    Ok(db)
}

pub async fn run_migrations(db: &DatabaseConnection) -> Result<()> {
    // sea-orm は sqlx を内包しているため、内部プールを取り出してマイグレーションを実行する
    let pool = db.get_postgres_connection_pool();
    sqlx::migrate!("src/infrastructure/db/migrations")
        .run(pool)
        .await?;
    Ok(())
}
