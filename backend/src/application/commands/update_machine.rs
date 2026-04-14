use std::sync::Arc;

use crate::{
    application::ports::machine_repository::MachineRepository,
    domain::{
        error::DomainError,
        machine::{MacAddress, Machine, MachineUpdate},
    },
};

// ─── Command ─────────────────────────────────────────────────────────────────

pub struct UpdateMachineCommand {
    pub id: i32,
    pub name: Option<String>,
    pub mac_address: Option<String>,
    pub broadcast_address: Option<String>,
    pub wol_port: Option<u16>,
    /// `Some(None)` = フィールドを削除する / `None` = 変更しない
    pub check_host: Option<Option<String>>,
    pub description: Option<Option<String>>,
}

// ─── Handler ─────────────────────────────────────────────────────────────────

#[derive(Clone)]
pub struct UpdateMachineHandler {
    machine_repo: Arc<dyn MachineRepository>,
}

impl UpdateMachineHandler {
    pub fn new(machine_repo: Arc<dyn MachineRepository>) -> Self {
        Self { machine_repo }
    }

    pub async fn execute(
        &self,
        cmd: UpdateMachineCommand,
    ) -> Result<Option<Machine>, DomainError> {
        let mac = cmd
            .mac_address
            .as_deref()
            .map(MacAddress::new)
            .transpose()?;

        let update = MachineUpdate {
            name: cmd.name,
            mac_address: mac,
            broadcast_address: cmd.broadcast_address,
            wol_port: cmd.wol_port,
            check_host: cmd.check_host,
            description: cmd.description,
        };
        self.machine_repo.update(cmd.id, update).await
    }
}
