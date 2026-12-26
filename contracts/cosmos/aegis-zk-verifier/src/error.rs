//! # Error types para AEGIS ZK Verifier

use cosmwasm_std::StdError;
use thiserror::Error;

/// Error types para el contrato ZK Verifier
#[derive(Error, Debug, PartialEq)]
pub enum ContractError {
    /// Error de serialización
    #[error("{0}")]
    StdError(String),

    /// No autorizado
    #[error("No autorizado")]
    Unauthorized,

    /// Verificación ZK fallida
    #[error("Proof de verificación fallida: {0}")]
    ZKVerificationFailed(String),

    /// Key de verificación no encontrada
    #[error("Verification key no encontrada para versión: {0}")]
    VerificationKeyNotFound(String),

    /// Proof invalida
    #[error("Proof invalida: {0}")]
    InvalidProof(String),

    /// Context invalida
    #[error("Context invalida: {0}")]
    InvalidContext(String),

    /// Algoritmo no soportado
    #[error("Algoritmo no soportado: {0}")]
    UnsupportedAlgorithm(String),

    /// Nullifier ya usado
    #[error("Nullifier ya usado: {0}")]
    NullifierAlreadyUsed(String),

    /// Error de arkworks
    #[error("Error arkworks: {0}")]
    ArkworksError(String),

    /// Estado no encontrado
    #[error("Estado no encontrado: {0}")]
    StateNotFound(String),

    /// Error IBC
    #[error("Error IBC: {0}")]
    IbcError(String),

    /// Error de packet IBC
    #[error("Invalido packet IBC: {0}")]
    InvalidIbcPacket(String),

    /// Order de canal invalido (debe ser ordenado)
    #[error("Orden de canal invalido: {0}")]
    InvalidChannelOrder(String),

    /// Error de serialización (alias para StdError)
    #[error("Error de serialización: {0}")]
    SerializationError(String),
}

/// Result type alias
pub type Result<T> = std::result::Result<T, ContractError>;

/// Convertir StdError en ContractError
pub fn from_std_error<E: Into<StdError>>(err: E) -> ContractError {
    ContractError::StdError(err.into().to_string())
}

impl From<StdError> for ContractError {
    fn from(err: StdError) -> Self {
        ContractError::StdError(err.to_string())
    }
}
