use async_trait::async_trait;

use crate::domain::error::DomainError;

#[async_trait]
pub trait WolService: Send + Sync {
    async fn send(&self, mac: &str, broadcast_addr: &str, port: u16) -> Result<(), DomainError>;
}
