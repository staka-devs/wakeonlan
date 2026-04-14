use async_trait::async_trait;
use socket2::{Domain, Socket, Type};
use std::net::{SocketAddr, UdpSocket};

use crate::{
    application::ports::wol_service::WolService,
    domain::error::DomainError,
};

// ─── Magic Packet 生成 ────────────────────────────────────────────────────────

fn parse_mac(mac: &str) -> Result<[u8; 6], DomainError> {
    let parts: Vec<&str> = mac.split(':').collect();
    if parts.len() != 6 {
        return Err(DomainError::InvalidInput(format!(
            "Invalid MAC address: {mac}"
        )));
    }
    let mut bytes = [0u8; 6];
    for (i, part) in parts.iter().enumerate() {
        bytes[i] = u8::from_str_radix(part, 16).map_err(|_| {
            DomainError::InvalidInput(format!("Invalid MAC octet: {part}"))
        })?;
    }
    Ok(bytes)
}

fn build_magic_packet(mac: &[u8; 6]) -> [u8; 102] {
    let mut pkt = [0u8; 102];
    pkt[..6].fill(0xFF);
    for i in 0..16 {
        let off = 6 + i * 6;
        pkt[off..off + 6].copy_from_slice(mac);
    }
    pkt
}

// ─── Service Implementation ──────────────────────────────────────────────────

pub struct WolServiceImpl;

#[async_trait]
impl WolService for WolServiceImpl {
    async fn send(&self, mac: &str, broadcast_addr: &str, port: u16) -> Result<(), DomainError> {
        let mac = mac.to_string();
        let broadcast_addr = broadcast_addr.to_string();

        // ソケット IO はブロッキングなのでスレッドプールで実行する
        tokio::task::spawn_blocking(move || {
            let mac_bytes = parse_mac(&mac)?;
            let pkt = build_magic_packet(&mac_bytes);

            let socket = Socket::new(Domain::IPV4, Type::DGRAM, None)
                .map_err(|e| DomainError::Internal(e.to_string()))?;
            socket
                .set_broadcast(true)
                .map_err(|e| DomainError::Internal(e.to_string()))?;

            let bind: SocketAddr = "0.0.0.0:0".parse().unwrap();
            socket
                .bind(&bind.into())
                .map_err(|e| DomainError::Internal(e.to_string()))?;

            let target: SocketAddr = format!("{broadcast_addr}:{port}")
                .parse()
                .map_err(|_| {
                    DomainError::InvalidInput(format!(
                        "Invalid broadcast target: {broadcast_addr}:{port}"
                    ))
                })?;

            let udp: UdpSocket = socket.into();
            udp.send_to(&pkt, target)
                .map_err(|e| DomainError::Internal(e.to_string()))?;

            tracing::info!("Magic Packet sent → {mac} via {broadcast_addr}:{port}");
            Ok(())
        })
        .await
        .map_err(|e| DomainError::Internal(e.to_string()))?
    }
}

// ─── Tests ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_mac_valid() {
        let b = parse_mac("AA:BB:CC:DD:EE:FF").unwrap();
        assert_eq!(b, [0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF]);
    }

    #[test]
    fn test_parse_mac_invalid_octets() {
        assert!(parse_mac("AA:BB:CC:DD:EE").is_err());
        assert!(parse_mac("ZZ:BB:CC:DD:EE:FF").is_err());
    }

    #[test]
    fn test_build_packet_structure() {
        let mac = [0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF];
        let pkt = build_magic_packet(&mac);
        assert!(pkt[..6].iter().all(|&b| b == 0xFF));
        assert_eq!(&pkt[6..12], &mac);
        assert_eq!(&pkt[96..102], &mac);
    }
}
