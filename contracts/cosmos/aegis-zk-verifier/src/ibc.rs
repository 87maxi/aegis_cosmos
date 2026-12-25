//! # IBC Module para AEGIS ZK Verifier
//!
//! Manejo de mensajería cross-chain a través del protocolo IBC (Inter-Blockchain Communication)

use cosmwasm_std::Binary;
use serde::{Deserialize, Serialize};

/// Mensajes IBC
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct IbcMsg {
    /// Enviar mensaje a otra cadena
    pub channel_id: String,
    /// Datos del mensaje
    pub data: Binary,
    /// Timeout en nanosegundos
    pub timeout: u64,
}

/// Datos para el packet IBC
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct IbcPacketData {
    /// Tipo de operación
    pub operation: String,
    /// Version del algoritmo
    pub algorithm_version: String,
    /// Proof (base64)
    pub proof: Option<String>,
    /// Inputs públicos
    pub inputs: Vec<String>,
    /// Remitentente (sender address)
    pub sender: String,
    /// Timestamp
    pub timestamp: u64,
    /// Chain ID destino
    pub destination_chain: String,
}

/// Ack IBC
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct IbcAcknowledgement {
    /// Resultado de la operación
    pub success: bool,
    /// Mensaje de error si failed
    pub error: Option<String>,
    /// Datos adicionales
    pub data: Option<Binary>,
}
