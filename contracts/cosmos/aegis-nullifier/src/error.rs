//! # Error types para AEGIS Nullifier Registry

use cosmwasm_std::StdError;
use thiserror::Error;

/// Error types para el contrato Nullifier Registry
#[derive(Error, Debug, PartialEq)]
pub enum ContractError {
    /// Error de serialización
    #[error("{0}")]
    StdError(String),

    /// Nullifier ya usado
    #[error("Nullifier ya registrado: {0}")]
    NullifierAlreadyRegistered(String),

    /// Nullifier no encontrado
    #[error("Nullifier no registrado: {0}")]
    NullifierNotFound(String),

    /// Nullifier invalida
    #[error("Nullifier invalida: {0}")]
    InvalidNullifier(String),

    /// Version no soportada
    #[error("Version no soportada: {0}")]
    UnsupportedVersion(String),

    /// Storage full
    #[error("Storage full")]
    StorageFull,

    /// State not found
    #[error("State not found: {0}")]
    StateNotFound(String),

    /// Unauthorized
    #[error("{0}")]
    Unauthorized(String),

    /// Rate limit exceeded
    #[error("Rate limit exceeded: {0}")]
    RateLimitExceeded(String),
}

/// Result type alias
pub type Result<T> = std::result::Result<T, ContractError>;

pub fn from_std_error<E: Into<StdError>>(err: E) -> ContractError {
    ContractError::StdError(err.into().to_string())
}

impl From<StdError> for ContractError {
    fn from(err: StdError) -> Self {
        ContractError::StdError(err.to_string())
    }
}
