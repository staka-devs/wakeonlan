use std::time::Duration;

use async_trait::async_trait;
use tokio::{net::TcpStream, process::Command, time::timeout};

use crate::{
    application::ports::status_service::{StatusResult, StatusService},
    domain::error::DomainError,
};

const CHECK_TIMEOUT: Duration = Duration::from_secs(2);

pub struct StatusServiceImpl;

#[async_trait]
impl StatusService for StatusServiceImpl {
    async fn check(&self, host: &str, port: Option<u16>) -> Result<StatusResult, DomainError> {
        match port {
            Some(p) => {
                // TCP 接続確認
                let addr = format!("{host}:{p}");
                let online = matches!(
                    timeout(CHECK_TIMEOUT, TcpStream::connect(&addr)).await,
                    Ok(Ok(_))
                );
                Ok(StatusResult {
                    online,
                    method: format!("tcp:{p}"),
                })
            }
            None => {
                // ICMP ping 確認 (check_port 未設定時)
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
    }
}
