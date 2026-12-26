//! # Messages para el contrato AEGIS Nullifier Registry

use cosmwasm_schema::{cw_serde, QueryResponses};

/// Inicialización del contrato
#[cw_serde]
pub struct InstantiateMsg {
    /// Admin del contrato
    pub admin: String,
    /// Maximum nullifiers to store (soft limit)
    pub max_nullifiers: Option<u64>,
    /// Default expiry for nullifiers in seconds (None = never expires)
    pub default_expiry_seconds: Option<u64>,
    /// Rate limit: max registrations per window
    pub rate_limit_max: Option<u64>,
    /// Rate limit: window size in seconds
    pub rate_limit_window_seconds: u64,
}

/// Ejecución del contrato
#[cw_serde]
pub enum ExecuteMsg {
    /// Registrar nullifier
    RegisterNullifier {
        /// Nullifier hash
        nullifier: String,
        /// Version del algoritmo
        algorithm_version: String,
        /// Expiry override (None = use default)
        override_expiry: Option<u64>,
        /// Metadata opcional
        metadata: Option<String>,
    },
    /// Verificar si nullifier existe
    VerifyNullifier {
        /// Nullifier hash
        nullifier: String,
    },
    /// Eliminar nullifier (solo admin)
    RemoveNullifier {
        /// Nullifier hash
        nullifier: String,
    },
    /// Actualizar configuración (solo admin)
    UpdateConfig {
        /// Nuevo max nullifiers (None = no cambiar)
        max_nullifiers: Option<Option<u64>>,
        /// Nuevo default expiry (None = no cambiar)
        default_expiry_seconds: Option<Option<u64>>,
        /// Nuevo rate limit max (None = no cambiar)
        rate_limit_max: Option<Option<u64>>,
    },
}

/// Respuestas de ejecución
#[cw_serde]
pub enum ExecuteResponse {
    /// Nullifier registrado
    NullifierRegistered {
        /// Timestamp
        timestamp: u64,
        /// Nullifier
        nullifier: String,
        /// Expiry timestamp (None = never)
        expires_at: Option<u64>,
    },
}

/// Consultas al contrato
#[cw_serde]
#[derive(QueryResponses)]
pub enum QueryMsg {
    /// Verificar si nullifier existe
    #[returns(Option<NullifierExistsResponse>)]
    NullifierExists { nullifier: String },
    /// Count de nullifiers (incluyendo expirados)
    #[returns(CountResponse)]
    Count {},
    /// Count de nullifiers activos (excluyendo expirados)
    #[returns(CountResponse)]
    ActiveCount {},
    /// Info del contrato
    #[returns(InfoResponse)]
    Info {},
    /// Verificar rate limit para una address
    #[returns(RateLimitCheckResponse)]
    CheckRateLimit { address: String },
}

/// Respuesta de existencia de nullifier
#[cw_serde]
pub struct NullifierExistsResponse {
    /// Nullifier existe
    pub exists: bool,
    /// Timestamp de registro
    pub registered_at: Option<u64>,
    /// Timestamp de expiry (None = never expires)
    pub expires_at: Option<u64>,
    /// Version del algoritmo
    pub algorithm_version: Option<String>,
    /// Si ha expirado
    pub expired: bool,
}

/// Count de nullifiers
#[cw_serde]
pub struct CountResponse {
    /// Total de nullifiers
    pub count: u64,
    /// Limit máximo
    pub max_nullifiers: Option<u64>,
}

/// Info del contrato
#[cw_serde]
pub struct InfoResponse {
    /// Admin del contrato
    pub admin: String,
    /// Total de nullifiers (incluyendo expirados)
    pub total_nullifiers: u64,
    /// Nullifiers activos
    pub active_nullifiers: u64,
    /// Max nullifiers limit
    pub max_nullifiers: Option<u64>,
    /// Default expiry in seconds (None = never)
    pub default_expiry_seconds: Option<u64>,
}

/// Respuesta de check de rate limit
#[cw_serde]
pub struct RateLimitCheckResponse {
    /// Address consultada
    pub address: String,
    /// Si está rate limited
    pub rate_limited: bool,
    /// Count en ventana actual
    pub count_in_window: u64,
    /// Max permitido
    pub max_allowed: u64,
    /// Reset time (when window expires)
    pub reset_at: Option<u64>,
}

/// Mensaje de migración para upgrades del contrato
#[cw_serde]
pub struct MigrateMsg {
    /// Nueva versión del contrato
    pub new_version: String,
}
