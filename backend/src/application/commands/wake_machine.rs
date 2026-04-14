use std::sync::Arc;

use crate::{
    application::ports::{
        history_repository::HistoryRepository,
        machine_repository::MachineRepository,
        wol_service::WolService,
    },
    domain::error::DomainError,
};

// ─── Command ─────────────────────────────────────────────────────────────────

pub struct WakeMachineCommand {
    pub machine_id: i32,
}

// ─── Result ──────────────────────────────────────────────────────────────────

pub struct WakeMachineResult {
    pub success: bool,
    pub message: String,
}

// ─── Handler ─────────────────────────────────────────────────────────────────

#[derive(Clone)]
pub struct WakeMachineHandler {
    machine_repo: Arc<dyn MachineRepository>,
    history_repo: Arc<dyn HistoryRepository>,
    wol_svc: Arc<dyn WolService>,
}

impl WakeMachineHandler {
    pub fn new(
        machine_repo: Arc<dyn MachineRepository>,
        history_repo: Arc<dyn HistoryRepository>,
        wol_svc: Arc<dyn WolService>,
    ) -> Self {
        Self {
            machine_repo,
            history_repo,
            wol_svc,
        }
    }

    pub async fn execute(
        &self,
        cmd: WakeMachineCommand,
    ) -> Result<WakeMachineResult, DomainError> {
        let machine = self
            .machine_repo
            .find_by_id(cmd.machine_id)
            .await?
            .ok_or(DomainError::NotFound)?;

        let (success, message) = match self
            .wol_svc
            .send(machine.mac_address.value(), &machine.broadcast_address, machine.wol_port)
            .await
        {
            Ok(_) => (true, "Magic Packet sent".to_string()),
            Err(e) => {
                tracing::warn!("WoL failed for machine {}: {}", cmd.machine_id, e);
                (false, e.to_string())
            }
        };

        // WoL 実行結果を履歴に記録（WoL 失敗でも記録する）
        self.history_repo
            .record(cmd.machine_id, success)
            .await?;

        Ok(WakeMachineResult { success, message })
    }
}
