use std::sync::Arc;

use crate::{
    application::ports::history_repository::HistoryRepository,
    application::read_models::WakeHistoryView, domain::error::DomainError,
};

pub struct MachineHistoryQuery {
    pub machine_id: i32,
    pub limit: i64,
    pub offset: i64,
}

#[derive(Clone)]
pub struct MachineHistoryHandler {
    history_repo: Arc<dyn HistoryRepository>,
}

impl MachineHistoryHandler {
    pub fn new(history_repo: Arc<dyn HistoryRepository>) -> Self {
        Self { history_repo }
    }

    pub async fn execute(
        &self,
        q: MachineHistoryQuery,
    ) -> Result<Vec<WakeHistoryView>, DomainError> {
        self.history_repo
            .find_by_machine(q.machine_id, q.limit, q.offset)
            .await
    }
}
