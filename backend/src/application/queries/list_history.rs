use std::sync::Arc;

use crate::{
    application::ports::history_repository::HistoryRepository,
    domain::{error::DomainError, wake_history::WakeHistory},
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

    pub async fn execute(&self, q: ListHistoryQuery) -> Result<Vec<WakeHistory>, DomainError> {
        self.history_repo.find_all(q.limit, q.offset).await
    }
}
