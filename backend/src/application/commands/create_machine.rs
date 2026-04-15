use std::sync::Arc;

use crate::{
    application::ports::machine_repository::MachineRepository,
    domain::{
        error::DomainError,
        machine::{CheckHost, MacAddress, Machine, NewMachine},
    },
};

// ─── Command ─────────────────────────────────────────────────────────────────

pub struct CreateMachineCommand {
    pub name: String,
    pub mac_address: String,
    pub broadcast_address: String,
    pub wol_port: u16,
    pub check_host: Option<String>,
    pub description: Option<String>,
}

// ─── Handler ─────────────────────────────────────────────────────────────────

#[derive(Clone)]
pub struct CreateMachineHandler {
    machine_repo: Arc<dyn MachineRepository>,
}

impl CreateMachineHandler {
    pub fn new(machine_repo: Arc<dyn MachineRepository>) -> Self {
        Self { machine_repo }
    }

    pub async fn execute(&self, cmd: CreateMachineCommand) -> Result<Machine, DomainError> {
        let mac = MacAddress::new(&cmd.mac_address)?;
        let check_host = cmd.check_host.as_deref().map(CheckHost::new).transpose()?;
        let new_machine = NewMachine {
            name: cmd.name,
            mac_address: mac,
            broadcast_address: cmd.broadcast_address,
            wol_port: cmd.wol_port,
            check_host,
            description: cmd.description,
        };
        self.machine_repo.create(new_machine).await
    }
}
