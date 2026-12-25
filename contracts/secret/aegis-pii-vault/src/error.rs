//! # Error types para AEGIS PII Vault

use cosmwasm_std::{StdError, StdResult};
use thiserror::Error;

/// Error types para el contrato PII Vault
#[derive(Error, Debug, PartialEq, Clone)]
pub enum ContractError {
    /// Error de almacenamiento
    #[error("{0}")]
    StorageError(String),

    /// PII no encontrada
    #[error("PII no encontrada: {0}")]
    PIINotFound(String),

    /// PII ya existe
    #[error("PII ya existe: {0}")]
    PIIAlreadyExists(String),

    /// PII revocada
    #[error("PII está revocada")]
    PIIRevoked,

    /// Almacenamiento full
    #[error("Almacenamiento full")]
    StorageFull,

    /// Unauthorized
    #[error("Unauthorized")]
    Unauthorized,

    /// Error de serialización
    #[error("Error de serialización: {0}")]
    SerializationError(String),

    /// Error estándar de CosmWasm
    #[error("{0}")]
    StdError(#[from] StdError),

    /// Invalid TEE response
    #[error("Invalid TEE response: {0}")]
    InvalidTEEResponse(String),

    /// Encryption error
    #[error("Encryption error: {0}")]
    EncryptionError(String),

    /// Missing required field
    #[error("Missing required field: {0}")]
    MissingField(String),
}

/// Result type alias
pub type Result<T> = std::result::Result<T, ContractError>;

pub fn from_std_error<E: Into<StdError>>(err: E) -> ContractError {
    ContractError::StdError(err.into())
}
