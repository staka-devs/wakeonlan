use async_trait::async_trait;

use crate::domain::{
    error::DomainError,
    machine::{Machine, MachineUpdate, NewMachine},
};

#[async_trait]
pub trait MachineRepository: Send + Sync {
    async fn find_all(&self) -> Result<Vec<Machine>, DomainError>;
    async fn find_by_id(&self, id: i32) -> Result<Option<Machine>, DomainError>;
    async fn create(&self, new_machine: NewMachine) -> Result<Machine, DomainError>;
    async fn update(&self, id: i32, update: MachineUpdate) -> Result<Option<Machine>, DomainError>;
    async fn delete(&self, id: i32) -> Result<bool, DomainError>;
}
