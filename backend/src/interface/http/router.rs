use axum::{
    routing::{get, post},
    Router,
};
use tower_http::{
    cors::{Any, CorsLayer},
    trace::TraceLayer,
};

use crate::interface::http::{
    handlers::{history, machines},
    state::AppState,
};

pub fn build_router(state: AppState) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    Router::new()
        // ── Machines ──────────────────────────────────────────────────────
        .route(
            "/api/machines",
            get(machines::list_machines).post(machines::create_machine),
        )
        .route(
            "/api/machines/:id",
            get(machines::get_machine)
                .put(machines::update_machine)
                .delete(machines::delete_machine),
        )
        .route("/api/machines/:id/wake",   post(machines::wake_machine))
        .route("/api/machines/:id/status", get(machines::machine_status))
        .route("/api/machines/:id/history", get(history::machine_history))
        // ── History ───────────────────────────────────────────────────────
        .route("/api/history", get(history::list_history))
        .layer(TraceLayer::new_for_http())
        .layer(cors)
        .with_state(state)
}
