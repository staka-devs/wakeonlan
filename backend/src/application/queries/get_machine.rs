use std::sync::Arc;

use crate::{
    application::ports::machine_repository::MachineRepository,
    domain::{error::DomainError, machine::Machine},
};

pub struct GetMachineQuery {
    pub id: i32,
}

#[derive(Clone)]
pub struct GetMachineHandler {
    machine_repo: Arc<dyn MachineRepository>,
}

impl GetMachineHandler {
    pub fn new(machine_repo: Arc<dyn MachineRepository>) -> Self {
        Self { machine_repo }
    }

    pub async fn execute(&self, q: GetMachineQuery) -> Result<Option<Machine>, DomainError> {
        self.machine_repo.find_by_id(q.id).await
    }
}
