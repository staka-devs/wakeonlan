use chrono::{DateTime, Utc};

/// wake_history + JOIN した読み取り用ドメインモデル
#[derive(Debug, Clone)]
pub struct WakeHistory {
    pub id: i64,
    pub machine_id: i32,
    pub machine_name: String,
    pub triggered_at: DateTime<Utc>,
    pub success: bool,
    pub note: Option<String>,
}
