use serde::{Deserialize, Serialize};

use crate::{
    application::commands::{
        create_machine::CreateMachineCommand,
        update_machine::UpdateMachineCommand,
    },
    domain::machine::{Machine, NullableUpdate},
};

// ─── Request DTOs ─────────────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct CreateMachineRequest {
    pub name: String,
    pub mac_address: String,
    #[serde(default = "default_broadcast")]
    pub broadcast_address: String,
    #[serde(default = "default_wol_port")]
    pub wol_port: u16,
    pub check_host: Option<String>,
    pub description: Option<String>,
}

impl From<CreateMachineRequest> for CreateMachineCommand {
    fn from(r: CreateMachineRequest) -> Self {
        CreateMachineCommand {
            name: r.name,
            mac_address: r.mac_address,
            broadcast_address: r.broadcast_address,
            wol_port: r.wol_port,
            check_host: r.check_host,
            description: r.description,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct UpdateMachineRequest {
    pub name: Option<String>,
    pub mac_address: Option<String>,
    pub broadcast_address: Option<String>,
    pub wol_port: Option<u16>,
    pub check_host: Option<Option<String>>,
    pub description: Option<Option<String>>,
}

impl UpdateMachineRequest {
    pub fn into_command(self, id: i32) -> UpdateMachineCommand {
        UpdateMachineCommand {
            id,
            name: self.name,
            mac_address: self.mac_address,
            broadcast_address: self.broadcast_address,
            wol_port: self.wol_port,
            check_host: map_nullable_update(self.check_host),
            description: map_nullable_update(self.description),
        }
    }
}

// ─── Response DTOs ────────────────────────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct MachineResponse {
    pub id: i32,
    pub name: String,
    pub mac_address: String,
    pub broadcast_address: String,
    pub wol_port: u16,
    pub check_host: Option<String>,
    pub description: Option<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

impl From<Machine> for MachineResponse {
    fn from(m: Machine) -> Self {
        Self {
            id: m.id,
            name: m.name,
            mac_address: m.mac_address.value().to_string(),
            broadcast_address: m.broadcast_address,
            wol_port: m.wol_port,
            check_host: m.check_host.map(|host| host.value().to_string()),
            description: m.description,
            created_at: m.created_at,
            updated_at: m.updated_at,
        }
    }
}

#[derive(Serialize)]
pub struct WakeResponse {
    pub success: bool,
    pub message: String,
}

#[derive(Serialize)]
pub struct StatusResponse {
    pub online: bool,
    pub method: String,
}

fn default_broadcast() -> String {
    "255.255.255.255".to_string()
}

fn default_wol_port() -> u16 {
    9
}

fn map_nullable_update<T>(value: Option<Option<T>>) -> NullableUpdate<T> {
    match value {
        Some(Some(inner)) => NullableUpdate::Set(inner),
        Some(None) => NullableUpdate::Clear,
        None => NullableUpdate::Unchanged,
    }
}
