use async_trait::async_trait;

use crate::domain::error::DomainError;

pub struct StatusResult {
    pub online: bool,
    pub method: String,
}

#[async_trait]
pub trait StatusService: Send + Sync {
    /// port が Some(p) なら TCP:p で接続確認。
    /// None なら ICMP ping で確認。
    async fn check(&self, host: &str, port: Option<u16>) -> Result<StatusResult, DomainError>;
}
