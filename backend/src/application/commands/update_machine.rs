use std::sync::Arc;

use crate::{
    application::ports::machine_repository::MachineRepository,
    domain::{
        error::DomainError,
        machine::{CheckHost, MacAddress, Machine, MachineUpdate, NullableUpdate},
    },
};

// ─── Command ─────────────────────────────────────────────────────────────────

pub struct UpdateMachineCommand {
    pub id: i32,
    pub name: Option<String>,
    pub mac_address: Option<String>,
    pub broadcast_address: Option<String>,
    pub wol_port: Option<u16>,
    pub check_host: NullableUpdate<String>,
    pub description: NullableUpdate<String>,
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
        let UpdateMachineCommand {
            id,
            name,
            mac_address,
            broadcast_address,
            wol_port,
            check_host,
            description,
        } = cmd;

        let mac = mac_address
            .as_deref()
            .map(MacAddress::new)
            .transpose()?;

        let check_host = match check_host {
            NullableUpdate::Set(host) => NullableUpdate::Set(CheckHost::new(&host)?),
            NullableUpdate::Clear => NullableUpdate::Clear,
            NullableUpdate::Unchanged => NullableUpdate::Unchanged,
        };

        let update = MachineUpdate {
            name,
            mac_address: mac,
            broadcast_address,
            wol_port,
            check_host,
            description,
        };
        self.machine_repo.update(id, update).await
    }
}
