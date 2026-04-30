use chrono::{DateTime, Utc};

#[derive(Debug, Clone)]
pub struct WakeHistoryView {
    pub id: i64,
    pub machine_id: i32,
    pub machine_name: String,
    pub triggered_at: DateTime<Utc>,
    pub success: bool,
    pub note: Option<String>,
}
