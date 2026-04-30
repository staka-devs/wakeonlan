use std::sync::Arc;

use crate::{
    application::{
        commands::{
            create_machine::{CreateMachineCommand, CreateMachineHandler},
            delete_machine::{DeleteMachineCommand, DeleteMachineHandler},
            update_machine::{UpdateMachineCommand, UpdateMachineHandler},
            wake_machine::{WakeMachineCommand, WakeMachineHandler},
        },
        ports::status_service::StatusResult,
        queries::{
            get_machine::{GetMachineHandler, GetMachineQuery},
            list_history::{ListHistoryHandler, ListHistoryQuery},
            list_machines::{ListMachinesHandler, ListMachinesQuery},
            machine_history::{MachineHistoryHandler, MachineHistoryQuery},
            machine_status::{GetMachineStatusHandler, GetMachineStatusQuery},
        },
    },
    domain::{error::DomainError, machine::NullableUpdate},
    test_support::{
        sample_history_view, sample_machine, sample_machine_without_check_host,
        MockHistoryRepository, MockMachineRepository, MockStatusService, MockWolService,
    },
};

#[tokio::test]
async fn create_machine_validates_and_persists() {
    let repo = Arc::new(MockMachineRepository::default());
    repo.state.lock().unwrap().create_result = Ok(sample_machine(10));
    let handler = CreateMachineHandler::new(repo.clone());

    let machine = handler
        .execute(CreateMachineCommand {
            name: "NAS".to_string(),
            mac_address: "aa:bb:cc:dd:ee:ff".to_string(),
            broadcast_address: "255.255.255.255".to_string(),
            wol_port: 9,
            check_host: Some("  nas.local  ".to_string()),
            description: Some("storage".to_string()),
        })
        .await
        .unwrap();

    assert_eq!(machine.id, 10);

    let state = repo.state.lock().unwrap();
    let created = state.create_calls.first().unwrap();
    assert_eq!(created.name, "NAS");
    assert_eq!(created.mac_address.value(), "AA:BB:CC:DD:EE:FF");
    assert_eq!(created.check_host.as_ref().unwrap().value(), "nas.local");
}

#[tokio::test]
async fn create_machine_rejects_invalid_mac() {
    let repo = Arc::new(MockMachineRepository::default());
    let handler = CreateMachineHandler::new(repo.clone());

    let result = handler
        .execute(CreateMachineCommand {
            name: "NAS".to_string(),
            mac_address: "invalid".to_string(),
            broadcast_address: "255.255.255.255".to_string(),
            wol_port: 9,
            check_host: None,
            description: None,
        })
        .await;

    assert!(matches!(result, Err(DomainError::InvalidInput(_))));
    assert!(repo.state.lock().unwrap().create_calls.is_empty());
}

#[tokio::test]
async fn update_machine_converts_values_before_persisting() {
    let repo = Arc::new(MockMachineRepository::default());
    repo.state.lock().unwrap().update_result = Ok(Some(sample_machine(7)));
    let handler = UpdateMachineHandler::new(repo.clone());

    let updated = handler
        .execute(UpdateMachineCommand {
            id: 7,
            name: Some("Updated".to_string()),
            mac_address: Some("aa:bb:cc:dd:ee:ff".to_string()),
            broadcast_address: Some("192.168.0.255".to_string()),
            wol_port: Some(7),
            check_host: NullableUpdate::Set("  updated.local  ".to_string()),
            description: NullableUpdate::Clear,
        })
        .await
        .unwrap();

    assert_eq!(updated.unwrap().id, 7);

    let state = repo.state.lock().unwrap();
    let (id, update) = state.update_calls.first().unwrap();
    assert_eq!(*id, 7);
    assert_eq!(
        update.mac_address.as_ref().unwrap().value(),
        "AA:BB:CC:DD:EE:FF"
    );
    match &update.check_host {
        NullableUpdate::Set(host) => assert_eq!(host.value(), "updated.local"),
        _ => panic!("expected check_host to be set"),
    }
    assert!(matches!(&update.description, NullableUpdate::Clear));
}

#[tokio::test]
async fn update_machine_rejects_blank_check_host() {
    let repo = Arc::new(MockMachineRepository::default());
    let handler = UpdateMachineHandler::new(repo.clone());

    let result = handler
        .execute(UpdateMachineCommand {
            id: 7,
            name: None,
            mac_address: None,
            broadcast_address: None,
            wol_port: None,
            check_host: NullableUpdate::Set("   ".to_string()),
            description: NullableUpdate::Unchanged,
        })
        .await;

    assert!(matches!(result, Err(DomainError::InvalidInput(_))));
    assert!(repo.state.lock().unwrap().update_calls.is_empty());
}

#[tokio::test]
async fn delete_machine_delegates_to_repository() {
    let repo = Arc::new(MockMachineRepository::default());
    repo.state.lock().unwrap().delete_result = Ok(true);
    let handler = DeleteMachineHandler::new(repo.clone());

    let deleted = handler
        .execute(DeleteMachineCommand { id: 3 })
        .await
        .unwrap();

    assert!(deleted);
    assert_eq!(repo.state.lock().unwrap().delete_calls, vec![3]);
}

#[tokio::test]
async fn get_machine_returns_repository_result() {
    let repo = Arc::new(MockMachineRepository::default());
    repo.state.lock().unwrap().find_by_id_result = Ok(Some(sample_machine(4)));
    let handler = GetMachineHandler::new(repo.clone());

    let machine = handler
        .execute(GetMachineQuery { id: 4 })
        .await
        .unwrap()
        .unwrap();

    assert_eq!(machine.id, 4);
    assert_eq!(repo.state.lock().unwrap().find_by_id_calls, vec![4]);
}

#[tokio::test]
async fn list_machines_returns_repository_items() {
    let repo = Arc::new(MockMachineRepository::default());
    repo.state.lock().unwrap().find_all_result = Ok(vec![sample_machine(1), sample_machine(2)]);
    let handler = ListMachinesHandler::new(repo.clone());

    let machines = handler.execute(ListMachinesQuery).await.unwrap();

    assert_eq!(machines.len(), 2);
    assert_eq!(repo.state.lock().unwrap().find_all_calls, 1);
}

#[tokio::test]
async fn machine_status_checks_target_host() {
    let repo = Arc::new(MockMachineRepository::default());
    let status = Arc::new(MockStatusService::default());
    repo.state.lock().unwrap().find_by_id_result = Ok(Some(sample_machine(2)));
    status.state.lock().unwrap().result = Ok(StatusResult {
        online: true,
        method: "icmp".to_string(),
    });
    let handler = GetMachineStatusHandler::new(repo.clone(), status.clone());

    let result = handler
        .execute(GetMachineStatusQuery { machine_id: 2 })
        .await
        .unwrap();

    assert!(result.online);
    assert_eq!(
        status.state.lock().unwrap().calls,
        vec!["host-2.local".to_string()]
    );
}

#[tokio::test]
async fn machine_status_rejects_missing_check_host() {
    let repo = Arc::new(MockMachineRepository::default());
    let status = Arc::new(MockStatusService::default());
    repo.state.lock().unwrap().find_by_id_result = Ok(Some(sample_machine_without_check_host(2)));
    let handler = GetMachineStatusHandler::new(repo.clone(), status.clone());

    let result = handler
        .execute(GetMachineStatusQuery { machine_id: 2 })
        .await;

    assert!(matches!(result, Err(DomainError::InvalidInput(_))));
    assert!(status.state.lock().unwrap().calls.is_empty());
}

#[tokio::test]
async fn list_history_passes_pagination_to_repository() {
    let repo = Arc::new(MockHistoryRepository::default());
    repo.state.lock().unwrap().find_all_result = Ok(vec![sample_history_view(1)]);
    let handler = ListHistoryHandler::new(repo.clone());

    let rows = handler
        .execute(ListHistoryQuery {
            limit: 25,
            offset: 5,
        })
        .await
        .unwrap();

    assert_eq!(rows.len(), 1);
    assert_eq!(repo.state.lock().unwrap().find_all_calls, vec![(25, 5)]);
}

#[tokio::test]
async fn machine_history_passes_machine_and_pagination_to_repository() {
    let repo = Arc::new(MockHistoryRepository::default());
    repo.state.lock().unwrap().find_by_machine_result = Ok(vec![sample_history_view(3)]);
    let handler = MachineHistoryHandler::new(repo.clone());

    let rows = handler
        .execute(MachineHistoryQuery {
            machine_id: 3,
            limit: 10,
            offset: 2,
        })
        .await
        .unwrap();

    assert_eq!(rows.len(), 1);
    assert_eq!(
        repo.state.lock().unwrap().find_by_machine_calls,
        vec![(3, 10, 2)]
    );
}

#[tokio::test]
async fn wake_machine_records_successful_send() {
    let machine_repo = Arc::new(MockMachineRepository::default());
    let history_repo = Arc::new(MockHistoryRepository::default());
    let wol_svc = Arc::new(MockWolService::default());
    machine_repo.state.lock().unwrap().find_by_id_result = Ok(Some(sample_machine(5)));
    let handler =
        WakeMachineHandler::new(machine_repo.clone(), history_repo.clone(), wol_svc.clone());

    let result = handler
        .execute(WakeMachineCommand { machine_id: 5 })
        .await
        .unwrap();

    assert!(result.success);
    assert_eq!(result.message, "Magic Packet sent");
    assert_eq!(
        wol_svc.state.lock().unwrap().calls,
        vec![(
            "AA:BB:CC:DD:EE:FF".to_string(),
            "255.255.255.255".to_string(),
            9,
        )]
    );
    assert_eq!(
        history_repo.state.lock().unwrap().record_calls,
        vec![(5, true)]
    );
}

#[tokio::test]
async fn wake_machine_records_failed_send() {
    let machine_repo = Arc::new(MockMachineRepository::default());
    let history_repo = Arc::new(MockHistoryRepository::default());
    let wol_svc = Arc::new(MockWolService::default());
    machine_repo.state.lock().unwrap().find_by_id_result = Ok(Some(sample_machine(6)));
    wol_svc.state.lock().unwrap().result = Err(DomainError::Internal("socket failed".into()));
    let handler =
        WakeMachineHandler::new(machine_repo.clone(), history_repo.clone(), wol_svc.clone());

    let result = handler
        .execute(WakeMachineCommand { machine_id: 6 })
        .await
        .unwrap();

    assert!(!result.success);
    assert!(result.message.contains("socket failed"));
    assert_eq!(
        history_repo.state.lock().unwrap().record_calls,
        vec![(6, false)]
    );
}

#[tokio::test]
async fn wake_machine_returns_not_found_when_machine_is_missing() {
    let machine_repo = Arc::new(MockMachineRepository::default());
    let history_repo = Arc::new(MockHistoryRepository::default());
    let wol_svc = Arc::new(MockWolService::default());
    machine_repo.state.lock().unwrap().find_by_id_result = Ok(None);
    let handler =
        WakeMachineHandler::new(machine_repo.clone(), history_repo.clone(), wol_svc.clone());

    let result = handler.execute(WakeMachineCommand { machine_id: 99 }).await;

    assert!(matches!(result, Err(DomainError::NotFound)));
    assert!(wol_svc.state.lock().unwrap().calls.is_empty());
    assert!(history_repo.state.lock().unwrap().record_calls.is_empty());
}
