//! # State management para AEGIS ZK Verifier

use cosmwasm_schema::cw_serde;
use cosmwasm_std::{Addr, Binary};
use cw_storage_plus::{Item, Map};

/// Clave de verificación registrada
#[cw_serde]
pub struct VerificationKeyEntry {
    /// Version del algoritmo
    pub algorithm_version: String,
    /// Clave de verificación (base64)
    pub verification_key: String,
    /// Nombre del algoritmo
    pub algorithm_name: String,
    /// Activated timestamp
    pub activated_at: u64,
    /// Status (active, deprecated)
    pub status: VerificationKeyStatus,
}

/// Status de clave de verificación
#[cw_serde]
pub enum VerificationKeyStatus {
    /// Clave activa
    Active,
    /// Clave deprecada
    Deprecated,
}

/// Configuración del contrato
#[cw_serde]
pub struct Config {
    /// Clave de verificación por defecto
    pub default_verification_key: Option<String>,
    /// Versión de algoritmo por defecto
    pub default_algorithm_version: String,
    /// Admin del contrato
    pub admin: Addr,
}

/// Estado pending para verificaciones IBC (para rollback en timeout)
#[cw_serde]
pub struct PendingVerification {
    /// ID del paquete IBC
    pub packet_sequence: u64,
    /// Canal de origen
    pub source_channel: String,
    /// Proof a verificar
    pub proof: Binary,
    /// Inputs públicos
    pub public_inputs: Vec<String>,
    /// Version del algoritmo
    pub algorithm_version: String,
    /// Timestamp de envío
    pub sent_at: u64,
    /// Timeout en segundos desde sent_at
    pub timeout_seconds: u64,
}

/// Resultado de verificación almacenado
#[cw_serde]
pub struct VerificationResult {
    /// Status de la verificación
    pub status: VerificationStatus,
    /// Timestamp de verificación
    pub verified_at: u64,
    /// Detalles adicionales (opcional)
    pub details: Option<String>,
}

/// Status de verificación
#[cw_serde]
pub enum VerificationStatus {
    /// Verificación exitosa
    Valid,
    /// Verificación fallida
    Invalid,
}

/// Claves de almacenamiento
pub const CONFIG: Item<Config> = Item::new("config");
pub const VERIFICATION_KEYS: Map<String, VerificationKeyEntry> = Map::new("verification_keys");
pub const VERIFIED_NULLIFIERS: Map<String, ()> = Map::new("verified_nullifiers");

/// Map de verificaciones pendientes para IBC rollback
pub const PENDING_VERIFICATIONS: Map<(String, u64), PendingVerification> =
    Map::new("pending_verifications");

/// Map de resultados de verificación
pub const VERIFICATION_RESULTS: Map<(String, u64), VerificationResult> =
    Map::new("verification_results");

/// Log de auditoría para IBC events
#[cw_serde]
pub struct IbcAuditLog {
    /// Secuencia del packet
    pub packet_sequence: u64,
    /// Canal de origen
    pub source_channel: String,
    /// Tipo de evento (send, receive, ack, timeout)
    pub event_type: String,
    /// Timestamp del evento
    pub timestamp: u64,
    /// Detalles del evento
    pub details: Option<String>,
}

/// Next audit log ID counter
pub const NEXT_AUDIT_LOG_ID: Item<u64> = Item::new("next_audit_log_id");

/// Audit logs map
pub const AUDIT_LOGS: Map<u64, IbcAuditLog> = Map::new("audit_logs");
