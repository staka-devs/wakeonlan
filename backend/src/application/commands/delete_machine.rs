use std::sync::Arc;

use crate::{
    application::ports::machine_repository::MachineRepository,
    domain::error::DomainError,
};

pub struct DeleteMachineCommand {
    pub id: i32,
}

#[derive(Clone)]
pub struct DeleteMachineHandler {
    machine_repo: Arc<dyn MachineRepository>,
}

impl DeleteMachineHandler {
    pub fn new(machine_repo: Arc<dyn MachineRepository>) -> Self {
        Self { machine_repo }
    }

    pub async fn execute(&self, cmd: DeleteMachineCommand) -> Result<bool, DomainError> {
        self.machine_repo.delete(cmd.id).await
    }
}
