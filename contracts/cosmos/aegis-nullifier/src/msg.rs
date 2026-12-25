//! # Messages para el contrato AEGIS Nullifier Registry

use cosmwasm_schema::{cw_serde, QueryResponses};

/// Inicialización del contrato
#[cw_serde]
pub struct InstantiateMsg {
    /// Admin del contrato
    pub admin: String,
    /// Maximum nullifiers to store (soft limit)
    pub max_nullifiers: Option<u64>,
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
    },
}

/// Consultas al contrato
#[cw_serde]
#[derive(QueryResponses)]
pub enum QueryMsg {
    /// Verificar si nullifier existe
    #[returns(Option<NullifierExistsResponse>)]
    NullifierExists { nullifier: String },
    /// Count de nullifiers
    #[returns(CountResponse)]
    Count {},
    /// Info del contrato
    #[returns(InfoResponse)]
    Info {},
}

/// Respuesta de existencia de nullifier
#[cw_serde]
pub struct NullifierExistsResponse {
    /// Nullifier existe
    pub exists: bool,
    /// Timestamp de registro
    pub registered_at: Option<u64>,
    /// Version del algoritmo
    pub algorithm_version: Option<String>,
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
    /// Total de nullifiers
    pub total_nullifiers: u64,
    /// Max nullifiers limit
    pub max_nullifiers: Option<u64>,
}
