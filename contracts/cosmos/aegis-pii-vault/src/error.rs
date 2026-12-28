//! # Error types para el PII Vault Contract

use cosmwasm_std::StdError;
use thiserror::Error;

/// Error types para el contrato
#[derive(Error, Debug, PartialEq)]
pub enum ContractError {
    /// Standard error
    #[error("{0}")]
    StdError(String),

    /// No autorizado
    #[error("No autorizado: {0}")]
    Unauthorized(String),

    /// Input inválido
    #[error("Input inválido: {0}")]
    InvalidInput(String),

    /// PII no encontrada
    #[error("PII no encontrada: {0}")]
    PiiNotFound(String),

    /// Encryption error
    #[error("Error de encriptación: {0}")]
    EncryptionError(String),

    /// Storage error
    #[error("Error de almacenamiento: {0}")]
    StorageError(String),

    /// TEE error
    #[error("Error TEE: {0}")]
    TeeError(String),

    /// Policy inválido
    #[error("Policy inválido: {0}")]
    InvalidPolicy(String),

    /// Enclave no verificado
    #[error("Enclave no verificado: {0}")]
    EnclaveNotVerified(String),

    /// Attestation inválida
    #[error("Attestación inválida: {0}")]
    InvalidAttestation(String),
}

/// Result type alias
pub type Result<T> = std::result::Result<T, ContractError>;

/// Convertir StdError en ContractError
pub fn from_std_error(err: StdError) -> ContractError {
    ContractError::StdError(err.to_string())
}

impl From<StdError> for ContractError {
    fn from(err: StdError) -> Self {
        ContractError::StdError(err.to_string())
    }
}
