use async_trait::async_trait;

use crate::domain::error::DomainError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusResult {
    pub online: bool,
    pub method: String,
}

#[async_trait]
pub trait StatusService: Send + Sync {
    async fn check(&self, host: &str) -> Result<StatusResult, DomainError>;
}
