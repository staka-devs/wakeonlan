use axum::{
    body::{to_bytes, Body},
    extract::{Path, Query, State},
    http::{Request, StatusCode},
    response::IntoResponse,
    Json,
};
use tower::ServiceExt;

use crate::{
    application::ports::status_service::StatusResult,
    domain::error::DomainError,
    interface::http::{
        dto::machine::{CreateMachineRequest, UpdateMachineRequest},
        handlers::{history, machines},
        router::build_router,
    },
    test_support::{build_test_app_state, sample_history_view, sample_machine},
};

#[tokio::test]
async fn list_machines_maps_domain_machine_to_response() {
    let (state, machine_repo, ..) = build_test_app_state();
    machine_repo.state.lock().unwrap().find_all_result = Ok(vec![sample_machine(1)]);

    let Json(body) = machines::list_machines(State(state)).await.unwrap();

    assert_eq!(body.len(), 1);
    assert_eq!(body[0].id, 1);
    assert_eq!(body[0].check_host.as_deref(), Some("host-1.local"));
}

#[tokio::test]
async fn create_machine_returns_created_response() {
    let (state, machine_repo, ..) = build_test_app_state();
    machine_repo.state.lock().unwrap().create_result = Ok(sample_machine(2));

    let (status, Json(body)) = machines::create_machine(
        State(state),
        Json(CreateMachineRequest {
            name: "NAS".to_string(),
            mac_address: "AA:BB:CC:DD:EE:FF".to_string(),
            broadcast_address: "255.255.255.255".to_string(),
            wol_port: 9,
            check_host: Some("nas.local".to_string()),
            description: Some("storage".to_string()),
        }),
    )
    .await
    .unwrap();

    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(body.id, 2);
}

#[tokio::test]
async fn get_machine_maps_not_found_to_404() {
    let (state, machine_repo, ..) = build_test_app_state();
    machine_repo.state.lock().unwrap().find_by_id_result = Ok(None);

    let err = machines::get_machine(State(state), Path(99))
        .await
        .unwrap_err();

    assert_eq!(err.into_response().status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn delete_machine_returns_no_content() {
    let (state, machine_repo, ..) = build_test_app_state();
    machine_repo.state.lock().unwrap().delete_result = Ok(true);

    let status = machines::delete_machine(State(state), Path(8))
        .await
        .unwrap();

    assert_eq!(status, StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn machine_status_returns_service_payload() {
    let (state, machine_repo, _, _, status_svc) = build_test_app_state();
    machine_repo.state.lock().unwrap().find_by_id_result = Ok(Some(sample_machine(3)));
    status_svc.state.lock().unwrap().result = Ok(StatusResult {
        online: false,
        method: "icmp".to_string(),
    });

    let Json(body) = machines::machine_status(State(state), Path(3))
        .await
        .unwrap();

    assert!(!body.online);
    assert_eq!(body.method, "icmp");
}

#[tokio::test]
async fn wake_machine_returns_wake_result_payload() {
    let (state, machine_repo, history_repo, wol_svc, _) = build_test_app_state();
    machine_repo.state.lock().unwrap().find_by_id_result = Ok(Some(sample_machine(4)));
    history_repo.state.lock().unwrap().record_result = Ok(());
    wol_svc.state.lock().unwrap().result = Err(DomainError::Internal("network error".into()));

    let Json(body) = machines::wake_machine(State(state), Path(4)).await.unwrap();

    assert!(!body.success);
    assert!(body.message.contains("network error"));
}

#[tokio::test]
async fn update_machine_maps_not_found_to_404() {
    let (state, machine_repo, ..) = build_test_app_state();
    machine_repo.state.lock().unwrap().update_result = Ok(None);

    let err = machines::update_machine(
        State(state),
        Path(10),
        Json(UpdateMachineRequest {
            name: None,
            mac_address: None,
            broadcast_address: None,
            wol_port: None,
            check_host: None,
            description: None,
        }),
    )
    .await
    .unwrap_err();

    assert_eq!(err.into_response().status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn list_history_maps_history_rows() {
    let (state, _, history_repo, ..) = build_test_app_state();
    history_repo.state.lock().unwrap().find_all_result = Ok(vec![sample_history_view(7)]);

    let Json(body) = history::list_history(
        State(state),
        Query(history::PaginationQuery {
            limit: 5,
            offset: 1,
        }),
    )
    .await
    .unwrap();

    assert_eq!(body.len(), 1);
    assert_eq!(body[0].machine_id, 7);
    assert_eq!(body[0].machine_name, "machine-7");
}

#[tokio::test]
async fn machine_history_passes_machine_id_and_pagination() {
    let (state, _, history_repo, ..) = build_test_app_state();
    history_repo.state.lock().unwrap().find_by_machine_result = Ok(vec![sample_history_view(9)]);

    let Json(body) = history::machine_history(
        State(state),
        Path(9),
        Query(history::PaginationQuery {
            limit: 3,
            offset: 2,
        }),
    )
    .await
    .unwrap();

    assert_eq!(body.len(), 1);
    assert_eq!(
        history_repo.state.lock().unwrap().find_by_machine_calls,
        vec![(9, 3, 2)]
    );
}

#[tokio::test]
async fn router_get_machines_returns_json_body() {
    let (state, machine_repo, ..) = build_test_app_state();
    machine_repo.state.lock().unwrap().find_all_result = Ok(vec![sample_machine(11)]);
    let app = build_router(state);

    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/machines")
                .method("GET")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json[0]["id"], 11);
    assert_eq!(json[0]["check_host"], "host-11.local");
}

#[tokio::test]
async fn router_post_machines_returns_400_for_invalid_mac() {
    let (state, ..) = build_test_app_state();
    let app = build_router(state);

    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/machines")
                .method("POST")
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::json!({
                        "name": "NAS",
                        "mac_address": "invalid",
                        "broadcast_address": "255.255.255.255",
                        "wol_port": 9,
                        "check_host": "nas.local",
                        "description": "storage"
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["error"], "MAC address must have 6 octets: invalid");
}

#[tokio::test]
async fn router_get_history_honors_query_params() {
    let (state, _, history_repo, ..) = build_test_app_state();
    history_repo.state.lock().unwrap().find_all_result = Ok(vec![sample_history_view(12)]);
    let app = build_router(state);

    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/history?limit=10&offset=4")
                .method("GET")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        history_repo.state.lock().unwrap().find_all_calls,
        vec![(10, 4)]
    );

    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json[0]["machine_id"], 12);
}
