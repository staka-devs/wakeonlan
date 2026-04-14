use chrono::{DateTime, Utc};

use super::error::DomainError;

// ─── Value Object ────────────────────────────────────────────────────────────

/// 検証済み MAC アドレス (AA:BB:CC:DD:EE:FF 形式・大文字正規化済み)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MacAddress(String);

impl MacAddress {
    pub fn new(mac: &str) -> Result<Self, DomainError> {
        let upper = mac.to_uppercase();
        let parts: Vec<&str> = upper.split(':').collect();
        if parts.len() != 6 {
            return Err(DomainError::InvalidInput(format!(
                "MAC address must have 6 octets: {mac}"
            )));
        }
        for part in &parts {
            u8::from_str_radix(part, 16).map_err(|_| {
                DomainError::InvalidInput(format!("Invalid MAC octet: {part}"))
            })?;
        }
        Ok(Self(upper))
    }

    pub fn value(&self) -> &str {
        &self.0
    }
}

// ─── Entity ──────────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct Machine {
    pub id: i32,
    pub name: String,
    pub mac_address: MacAddress,
    /// WoL ブロードキャスト先 (例: "255.255.255.255")
    pub broadcast_address: String,
    /// WoL の Magic Packet 送信ポート (通常 9)
    pub wol_port: u16,
    /// ICMP で死活確認するホスト (None = 確認なし)。check_hosts テーブルから JOIN。
    pub check_host: Option<String>,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

// ─── Write Models ────────────────────────────────────────────────────────────

pub struct NewMachine {
    pub name: String,
    pub mac_address: MacAddress,
    pub broadcast_address: String,
    pub wol_port: u16,
    pub check_host: Option<String>,
    pub description: Option<String>,
}

/// `None` = 変更不要 / `Some(None)` = フィールドを削除する
pub struct MachineUpdate {
    pub name: Option<String>,
    pub mac_address: Option<MacAddress>,
    pub broadcast_address: Option<String>,
    pub wol_port: Option<u16>,
    /// Some(Some(host)) = 設定・更新 / Some(None) = 削除 / None = 変更なし
    pub check_host: Option<Option<String>>,
    pub description: Option<Option<String>>,
}
