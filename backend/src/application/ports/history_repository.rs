use async_trait::async_trait;

use crate::{application::read_models::WakeHistoryView, domain::error::DomainError};

#[async_trait]
pub trait HistoryRepository: Send + Sync {
    async fn find_all(&self, limit: i64, offset: i64) -> Result<Vec<WakeHistoryView>, DomainError>;
    async fn find_by_machine(
        &self,
        machine_id: i32,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<WakeHistoryView>, DomainError>;
    async fn record(&self, machine_id: i32, success: bool) -> Result<(), DomainError>;
}
