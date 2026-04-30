use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use chrono::Utc;

use crate::{
    application::{
        ports::{
            history_repository::HistoryRepository,
            machine_repository::MachineRepository,
            status_service::{StatusResult, StatusService},
            wol_service::WolService,
        },
        read_models::WakeHistoryView,
    },
    domain::{
        error::DomainError,
        machine::{CheckHost, MacAddress, Machine, MachineUpdate, NewMachine},
    },
    interface::http::state::AppState,
};

pub fn sample_machine(id: i32) -> Machine {
    Machine {
        id,
        name: format!("machine-{id}"),
        mac_address: MacAddress::new("AA:BB:CC:DD:EE:FF").unwrap(),
        broadcast_address: "255.255.255.255".to_string(),
        wol_port: 9,
        check_host: Some(CheckHost::new(&format!("host-{id}.local")).unwrap()),
        description: Some(format!("description-{id}")),
        created_at: Utc::now(),
        updated_at: Utc::now(),
    }
}

pub fn sample_machine_without_check_host(id: i32) -> Machine {
    let mut machine = sample_machine(id);
    machine.check_host = None;
    machine
}

pub fn sample_history_view(machine_id: i32) -> WakeHistoryView {
    WakeHistoryView {
        id: machine_id as i64,
        machine_id,
        machine_name: format!("machine-{machine_id}"),
        triggered_at: Utc::now(),
        success: true,
        note: Some("recorded".to_string()),
    }
}

pub struct MockMachineRepository {
    pub state: Mutex<MachineRepositoryState>,
}

impl Default for MockMachineRepository {
    fn default() -> Self {
        Self {
            state: Mutex::new(MachineRepositoryState::default()),
        }
    }
}

pub struct MachineRepositoryState {
    pub find_all_result: Result<Vec<Machine>, DomainError>,
    pub find_by_id_result: Result<Option<Machine>, DomainError>,
    pub create_result: Result<Machine, DomainError>,
    pub update_result: Result<Option<Machine>, DomainError>,
    pub delete_result: Result<bool, DomainError>,
    pub find_all_calls: usize,
    pub find_by_id_calls: Vec<i32>,
    pub create_calls: Vec<NewMachine>,
    pub update_calls: Vec<(i32, MachineUpdate)>,
    pub delete_calls: Vec<i32>,
}

impl Default for MachineRepositoryState {
    fn default() -> Self {
        Self {
            find_all_result: Ok(vec![]),
            find_by_id_result: Ok(None),
            create_result: Ok(sample_machine(1)),
            update_result: Ok(None),
            delete_result: Ok(false),
            find_all_calls: 0,
            find_by_id_calls: vec![],
            create_calls: vec![],
            update_calls: vec![],
            delete_calls: vec![],
        }
    }
}

#[async_trait]
impl MachineRepository for MockMachineRepository {
    async fn find_all(&self) -> Result<Vec<Machine>, DomainError> {
        let mut state = self.state.lock().unwrap();
        state.find_all_calls += 1;
        state.find_all_result.clone()
    }

    async fn find_by_id(&self, id: i32) -> Result<Option<Machine>, DomainError> {
        let mut state = self.state.lock().unwrap();
        state.find_by_id_calls.push(id);
        state.find_by_id_result.clone()
    }

    async fn create(&self, new_machine: NewMachine) -> Result<Machine, DomainError> {
        let mut state = self.state.lock().unwrap();
        state.create_calls.push(new_machine);
        state.create_result.clone()
    }

    async fn update(&self, id: i32, update: MachineUpdate) -> Result<Option<Machine>, DomainError> {
        let mut state = self.state.lock().unwrap();
        state.update_calls.push((id, update));
        state.update_result.clone()
    }

    async fn delete(&self, id: i32) -> Result<bool, DomainError> {
        let mut state = self.state.lock().unwrap();
        state.delete_calls.push(id);
        state.delete_result.clone()
    }
}

pub struct MockHistoryRepository {
    pub state: Mutex<HistoryRepositoryState>,
}

impl Default for MockHistoryRepository {
    fn default() -> Self {
        Self {
            state: Mutex::new(HistoryRepositoryState::default()),
        }
    }
}

pub struct HistoryRepositoryState {
    pub find_all_result: Result<Vec<WakeHistoryView>, DomainError>,
    pub find_by_machine_result: Result<Vec<WakeHistoryView>, DomainError>,
    pub record_result: Result<(), DomainError>,
    pub find_all_calls: Vec<(i64, i64)>,
    pub find_by_machine_calls: Vec<(i32, i64, i64)>,
    pub record_calls: Vec<(i32, bool)>,
}

impl Default for HistoryRepositoryState {
    fn default() -> Self {
        Self {
            find_all_result: Ok(vec![]),
            find_by_machine_result: Ok(vec![]),
            record_result: Ok(()),
            find_all_calls: vec![],
            find_by_machine_calls: vec![],
            record_calls: vec![],
        }
    }
}

#[async_trait]
impl HistoryRepository for MockHistoryRepository {
    async fn find_all(&self, limit: i64, offset: i64) -> Result<Vec<WakeHistoryView>, DomainError> {
        let mut state = self.state.lock().unwrap();
        state.find_all_calls.push((limit, offset));
        state.find_all_result.clone()
    }

    async fn find_by_machine(
        &self,
        machine_id: i32,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<WakeHistoryView>, DomainError> {
        let mut state = self.state.lock().unwrap();
        state
            .find_by_machine_calls
            .push((machine_id, limit, offset));
        state.find_by_machine_result.clone()
    }

    async fn record(&self, machine_id: i32, success: bool) -> Result<(), DomainError> {
        let mut state = self.state.lock().unwrap();
        state.record_calls.push((machine_id, success));
        state.record_result.clone()
    }
}

pub struct MockWolService {
    pub state: Mutex<WolServiceState>,
}

impl Default for MockWolService {
    fn default() -> Self {
        Self {
            state: Mutex::new(WolServiceState::default()),
        }
    }
}

pub struct WolServiceState {
    pub result: Result<(), DomainError>,
    pub calls: Vec<(String, String, u16)>,
}

impl Default for WolServiceState {
    fn default() -> Self {
        Self {
            result: Ok(()),
            calls: vec![],
        }
    }
}

#[async_trait]
impl WolService for MockWolService {
    async fn send(&self, mac: &str, broadcast_addr: &str, port: u16) -> Result<(), DomainError> {
        let mut state = self.state.lock().unwrap();
        state
            .calls
            .push((mac.to_string(), broadcast_addr.to_string(), port));
        state.result.clone()
    }
}

pub struct MockStatusService {
    pub state: Mutex<StatusServiceState>,
}

impl Default for MockStatusService {
    fn default() -> Self {
        Self {
            state: Mutex::new(StatusServiceState::default()),
        }
    }
}

pub struct StatusServiceState {
    pub result: Result<StatusResult, DomainError>,
    pub calls: Vec<String>,
}

impl Default for StatusServiceState {
    fn default() -> Self {
        Self {
            result: Ok(StatusResult {
                online: true,
                method: "icmp".to_string(),
            }),
            calls: vec![],
        }
    }
}

#[async_trait]
impl StatusService for MockStatusService {
    async fn check(&self, host: &str) -> Result<StatusResult, DomainError> {
        let mut state = self.state.lock().unwrap();
        state.calls.push(host.to_string());
        state.result.clone()
    }
}

pub fn build_test_app_state() -> (
    AppState,
    Arc<MockMachineRepository>,
    Arc<MockHistoryRepository>,
    Arc<MockWolService>,
    Arc<MockStatusService>,
) {
    let machine_repo = Arc::new(MockMachineRepository::default());
    let history_repo = Arc::new(MockHistoryRepository::default());
    let wol_svc = Arc::new(MockWolService::default());
    let status_svc = Arc::new(MockStatusService::default());

    let state = AppState {
        machine_repo: machine_repo.clone(),
        history_repo: history_repo.clone(),
        wol_svc: wol_svc.clone(),
        status_svc: status_svc.clone(),
    };

    (state, machine_repo, history_repo, wol_svc, status_svc)
}
