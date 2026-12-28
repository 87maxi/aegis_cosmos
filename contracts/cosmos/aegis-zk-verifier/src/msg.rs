//! # Messages para el contrato AEGIS ZK Verifier

use cosmwasm_schema::{cw_serde, QueryResponses};

/// Inicialización del contrato
#[cw_serde]
pub struct InstantiateMsg {
    /// Clave de verificación por defecto (base64)
    pub default_verification_key: Option<String>,
    /// Versión de algoritmo por defecto
    pub default_algorithm_version: String,
}

/// Tipos de circuitos ZK soportados
#[cw_serde]
pub enum ZKProofType {
    /// Prueba de inclusión en Merkle tree (KYC approved)
    KycInclusionProof,
    /// Prueba de edad (mayor de 18 sin revelar fecha nacimiento)
    AgeVerification,
    /// Prueba de jurisdicción permitida
    JurisdictionProof,
    /// Prueba de no sancionado (OFAC/AML check)
    SanctionsCheckProof,
    /// Prueba de credential válido
    CredentialValidityProof,
    /// Prueba de balance mínimo (para token RWA)
    BalanceThresholdProof,
}

/// Ejecución del contrato
#[cw_serde]
pub enum ExecuteMsg {
    /// Verificar prueba ZK
    VerifyProof {
        /// Proof base64
        proof: String,
        /// Inputs de la prueba (base64)
        inputs: Vec<String>,
        /// Version del algoritmo
        algorithm_version: String,
        /// Tipo de circuito ZK
        proof_type: ZKProofType,
    },
    /// Registrar nueva clave de verificación
    RegisterVerificationKey {
        /// Version del algoritmo
        algorithm_version: String,
        /// Clave de verificación (base64)
        verification_key: String,
        /// Algoritmo usado (ed25519, dilithium, etc.)
        algorithm_name: String,
        /// Tipo de circuito ZK soportado
        proof_type: ZKProofType,
    },
    /// Actualizar clave de verificación
    UpdateVerificationKey {
        /// Version del algoritmo
        algorithm_version: String,
        /// Nueva clave de verificación (base64)
        verification_key: String,
    },
    /// Actualizar key por defecto
    UpdateDefaultKey {
        /// Versión por defecto
        algorithm_version: String,
    },
}

/// Respuestas de ejecución
#[cw_serde]
pub enum ExecuteResponse {
    /// Prueba verificada exitosamente
    ProofVerified {
        /// Timestamp de verificación
        timestamp: u64,
        /// Version del algoritmo
        algorithm_version: String,
        /// Tipo de prueba
        proof_type: ZKProofType,
    },
    /// Clave registrada
    KeyRegistered {
        /// Version del algoritmo
        algorithm_version: String,
    },
}

/// Consultas al contrato
#[cw_serde]
#[derive(QueryResponses)]
pub enum QueryMsg {
    /// Clave de verificación para version
    #[returns(Option<String>)]
    VerificationKey { algorithm_version: String },
    /// Lista de claves registradas
    #[returns(Vec<String>)]
    RegisteredAlgorithms {},
    /// Info del contrato
    #[returns(InfoResponse)]
    Info {},
    /// Stats de verificaciones
    #[returns(VerificationStatsResponse)]
    Stats {},
    /// Historial de auditoría IBC
    #[returns(AuditLogsResponse)]
    AuditLogs {
        /// Paginación: inicio (opcional)
        start_after: Option<u64>,
        /// Paginación: límite
        limit: Option<u32>,
    },
    /// Info de packet IBC específico
    #[returns(Option<IbcAuditLog>)]
    AuditLog { id: u64 },
    /// Verificar pending verification para packet
    #[returns(PendingVerificationResponse)]
    PendingVerification {
        /// Canal de origen
        channel_id: String,
        /// Secuencia del packet
        sequence: u64,
    },
    /// Verificar verification result para packet
    #[returns(Option<VerificationResultResponse>)]
    VerificationResult {
        /// Canal de origen
        channel_id: String,
        /// Secuencia del packet
        sequence: u64,
    },
}

/// Info del contrato
#[cw_serde]
pub struct InfoResponse {
    /// Versión de algoritmo por defecto
    pub default_algorithm_version: String,
    /// Total de claves registradas
    pub total_registered: u64,
}

/// Stats de verificaciones
#[cw_serde]
pub struct VerificationStatsResponse {
    /// Total de verificaciones exitosas
    pub total_verified: u64,
    /// Total de verificaciones fallidas
    pub total_failed: u64,
    /// Verificaciones por tipo
    pub by_type: Vec<ProofTypeStats>,
}

/// Stats por tipo de prueba
#[cw_serde]
pub struct ProofTypeStats {
    /// Tipo de prueba
    pub proof_type: ZKProofType,
    /// Total de pruebas de este tipo
    pub total: u64,
    /// Exitosas
    pub verified: u64,
    /// Fallidas
    pub failed: u64,
}

/// Mensaje de migración para upgrades del contrato
#[cw_serde]
pub struct MigrateMsg {
    /// Nueva versión del contrato
    pub new_version: String,
}

/// Respuesta de historial de auditoría
#[cw_serde]
pub struct AuditLogsResponse {
    /// Lista de eventos de auditoría
    pub logs: Vec<IbcAuditLog>,
    /// Total de eventos (para paginación)
    pub total_count: u64,
}

/// Respuesta de pending verification
#[cw_serde]
pub struct PendingVerificationResponse {
    /// Secuencia del packet
    pub packet_sequence: u64,
    /// Canal de origen
    pub source_channel: String,
    /// Version del algoritmo
    pub algorithm_version: String,
    /// Timestamp de envío
    pub sent_at: u64,
    /// Timeout en segundos
    pub timeout_seconds: u64,
    /// Estado del pending
    pub is_pending: bool,
}

/// Respuesta de verification result
#[cw_serde]
pub struct VerificationResultResponse {
    /// Secuencia del packet
    pub packet_sequence: u64,
    /// Canal de origen
    pub source_channel: String,
    /// Status de verificación
    pub status: String,
    /// Timestamp de verificación
    pub verified_at: u64,
    /// Detalles
    pub details: Option<String>,
}

/// Log de auditoría IBC (versión pública)
#[cw_serde]
pub struct IbcAuditLog {
    /// ID del log
    pub id: u64,
    /// Secuencia del packet
    pub packet_sequence: u64,
    /// Canal de origen
    pub source_channel: String,
    /// Tipo de evento (send, receive, ack, timeout, channel_open, channel_connect, channel_close)
    pub event_type: String,
    /// Timestamp del evento
    pub timestamp: u64,
    /// Detalles del evento
    pub details: Option<String>,
}
