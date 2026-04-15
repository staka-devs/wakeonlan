use serde::Serialize;

use crate::application::read_models::WakeHistoryView;

#[derive(Serialize)]
pub struct WakeHistoryResponse {
    pub id: i64,
    pub machine_id: i32,
    pub machine_name: String,
    pub triggered_at: chrono::DateTime<chrono::Utc>,
    pub success: bool,
    pub note: Option<String>,
}

impl From<WakeHistoryView> for WakeHistoryResponse {
    fn from(h: WakeHistoryView) -> Self {
        Self {
            id: h.id,
            machine_id: h.machine_id,
            machine_name: h.machine_name,
            triggered_at: h.triggered_at,
            success: h.success,
            note: h.note,
        }
    }
}
