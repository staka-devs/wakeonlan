use std::sync::Arc;

use crate::{
    application::ports::history_repository::HistoryRepository,
    application::read_models::WakeHistoryView,
    domain::error::DomainError,
};

pub struct ListHistoryQuery {
    pub limit: i64,
    pub offset: i64,
}

#[derive(Clone)]
pub struct ListHistoryHandler {
    history_repo: Arc<dyn HistoryRepository>,
}

impl ListHistoryHandler {
    pub fn new(history_repo: Arc<dyn HistoryRepository>) -> Self {
        Self { history_repo }
    }

    pub async fn execute(&self, q: ListHistoryQuery) -> Result<Vec<WakeHistoryView>, DomainError> {
        self.history_repo.find_all(q.limit, q.offset).await
    }
}
