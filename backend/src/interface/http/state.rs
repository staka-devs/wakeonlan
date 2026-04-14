use std::sync::Arc;

use crate::application::ports::{
    history_repository::HistoryRepository,
    machine_repository::MachineRepository,
    status_service::StatusService,
    wol_service::WolService,
};

/// Axum の State として共有される依存オブジェクト群。
/// 全フィールドが `Arc<dyn Trait>` で Clone 可能。
#[derive(Clone)]
pub struct AppState {
    pub machine_repo: Arc<dyn MachineRepository>,
    pub history_repo: Arc<dyn HistoryRepository>,
    pub wol_svc: Arc<dyn WolService>,
    pub status_svc: Arc<dyn StatusService>,
}
