use chrono::{DateTime, Utc};

use super::error::DomainError;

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckHost(String);

impl CheckHost {
    pub fn new(host: &str) -> Result<Self, DomainError> {
        let trimmed = host.trim();
        if trimmed.is_empty() {
            return Err(DomainError::InvalidInput(
                "check_host must not be empty".to_string(),
            ));
        }
        Ok(Self(trimmed.to_string()))
    }

    pub fn value(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone)]
pub struct Machine {
    pub id: i32,
    pub name: String,
    pub mac_address: MacAddress,
    pub broadcast_address: String,
    pub wol_port: u16,
    pub check_host: Option<CheckHost>,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NullableUpdate<T> {
    Unchanged,
    Set(T),
    Clear,
}

pub struct NewMachine {
    pub name: String,
    pub mac_address: MacAddress,
    pub broadcast_address: String,
    pub wol_port: u16,
    pub check_host: Option<CheckHost>,
    pub description: Option<String>,
}

pub struct MachineUpdate {
    pub name: Option<String>,
    pub mac_address: Option<MacAddress>,
    pub broadcast_address: Option<String>,
    pub wol_port: Option<u16>,
    pub check_host: NullableUpdate<CheckHost>,
    pub description: NullableUpdate<String>,
}

#[cfg(test)]
mod tests {
    use super::CheckHost;

    #[test]
    fn check_host_rejects_blank_input() {
        assert!(CheckHost::new("").is_err());
        assert!(CheckHost::new("   ").is_err());
    }

    #[test]
    fn check_host_trims_input() {
        let host = CheckHost::new("  example.local  ").unwrap();
        assert_eq!(host.value(), "example.local");
    }
}
