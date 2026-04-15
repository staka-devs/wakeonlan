use std::time::Duration;

use async_trait::async_trait;
use tokio::{process::Command, time::timeout};

use crate::{
    application::ports::status_service::{StatusResult, StatusService},
    domain::error::DomainError,
};

const CHECK_TIMEOUT: Duration = Duration::from_secs(2);

pub struct StatusServiceImpl;

#[async_trait]
impl StatusService for StatusServiceImpl {
    async fn check(&self, host: &str) -> Result<StatusResult, DomainError> {
        let result = timeout(
            CHECK_TIMEOUT,
            Command::new("ping")
                .args(["-c", "1", "-W", "2", host])
                .output(),
        )
        .await;
        let online = matches!(result, Ok(Ok(ref o)) if o.status.success());

        Ok(StatusResult {
            online,
            method: "icmp".to_string(),
        })
    }
}
