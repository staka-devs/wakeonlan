use std::sync::Arc;

use crate::{
    application::ports::machine_repository::MachineRepository,
    domain::error::DomainError,
};

// ─── Command ─────────────────────────────────────────────────────────────────

pub struct DeleteMachineCommand {
    pub id: i32,
}

// ─── Handler ─────────────────────────────────────────────────────────────────

#[derive(Clone)]
pub struct DeleteMachineHandler {
    machine_repo: Arc<dyn MachineRepository>,
}

impl DeleteMachineHandler {
    pub fn new(machine_repo: Arc<dyn MachineRepository>) -> Self {
        Self { machine_repo }
    }

    /// `Ok(true)` = 削除成功 / `Ok(false)` = 対象が存在しなかった
    pub async fn execute(&self, cmd: DeleteMachineCommand) -> Result<bool, DomainError> {
        self.machine_repo.delete(cmd.id).await
    }
}
