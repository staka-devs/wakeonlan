mod application;
mod config;
mod domain;
mod error;
mod infrastructure;
mod interface;

use std::sync::Arc;

use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

use crate::{
    config::Config,
    infrastructure::{
        db::{
            connect, run_migrations,
            pg_history_repository::PgHistoryRepository,
            pg_machine_repository::PgMachineRepository,
        },
        status::StatusServiceImpl,
        wol::WolServiceImpl,
    },
    interface::http::{router::build_router, state::AppState},
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // ── ロギング初期化 ────────────────────────────────────────────────────────
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .with(tracing_subscriber::fmt::layer())
        .init();

    // ── 設定読み込み ──────────────────────────────────────────────────────────
    let config = Config::from_env()?;

    // ── DB 接続 & マイグレーション ────────────────────────────────────────────
    let db = connect(&config.database_url).await?;
    run_migrations(&db).await?;
    tracing::info!("Database migrations applied");

    // ── AppState 組み立て（依存注入） ─────────────────────────────────────────
    let state = AppState {
        machine_repo: Arc::new(PgMachineRepository::new(db.clone())),
        history_repo: Arc::new(PgHistoryRepository::new(db)),
        wol_svc: Arc::new(WolServiceImpl),
        status_svc: Arc::new(StatusServiceImpl),
    };

    // ── HTTP サーバー起動 ─────────────────────────────────────────────────────
    let app = build_router(state);
    let listener = tokio::net::TcpListener::bind(&config.bind_addr).await?;
    tracing::info!("Listening on {}", config.bind_addr);
    axum::serve(listener, app).await?;

    Ok(())
}
