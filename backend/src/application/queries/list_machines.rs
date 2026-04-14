use std::sync::Arc;

use crate::{
    application::ports::machine_repository::MachineRepository,
    domain::{error::DomainError, machine::Machine},
};

pub struct ListMachinesQuery;

#[derive(Clone)]
pub struct ListMachinesHandler {
    machine_repo: Arc<dyn MachineRepository>,
}

impl ListMachinesHandler {
    pub fn new(machine_repo: Arc<dyn MachineRepository>) -> Self {
        Self { machine_repo }
    }

    pub async fn execute(&self, _: ListMachinesQuery) -> Result<Vec<Machine>, DomainError> {
        self.machine_repo.find_all().await
    }
}
