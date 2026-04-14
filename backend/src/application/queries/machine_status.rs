use std::sync::Arc;

use crate::{
    application::ports::{
        machine_repository::MachineRepository,
        status_service::{StatusResult, StatusService},
    },
    domain::error::DomainError,
};

pub struct GetMachineStatusQuery {
    pub machine_id: i32,
}

#[derive(Clone)]
pub struct GetMachineStatusHandler {
    machine_repo: Arc<dyn MachineRepository>,
    status_svc: Arc<dyn StatusService>,
}

impl GetMachineStatusHandler {
    pub fn new(
        machine_repo: Arc<dyn MachineRepository>,
        status_svc: Arc<dyn StatusService>,
    ) -> Self {
        Self {
            machine_repo,
            status_svc,
        }
    }

    pub async fn execute(&self, q: GetMachineStatusQuery) -> Result<StatusResult, DomainError> {
        let machine = self
            .machine_repo
            .find_by_id(q.machine_id)
            .await?
            .ok_or(DomainError::NotFound)?;

        let host = machine.check_host.ok_or_else(|| {
            DomainError::InvalidInput(
                "check_host is not configured for this machine".to_string(),
            )
        })?;
        // check_hosts テーブルが存在する場合は常に ICMP ping
        self.status_svc.check(&host, None).await
    }
}
