//! # Error types para AEGIS RWA
//!
//! Definición de todos los errores posibles en el contrato RWA

use cosmwasm_std::StdError;
use thiserror::Error;

/// Error types para el contrato AEGIS RWA
#[derive(Error, Debug, PartialEq)]
pub enum ContractError {
    /// Error deCW20 estándar
    #[error("{0}")]
    CW20Error(String),

    /// Error de almacenamiento
    #[error("{0}")]
    StorageError(String),

    /// Dirección inválida
    #[error("Dirección inválida: {0}")]
    InvalidAddress(String),

    /// Estado pausado
    #[error("Contrato pausado - servicio temporalmente unavailable")]
    Paused,

    /// Compliance no verificado (KYC/AML)
    #[error("Usuario no verificado - KYC/AML required")]
    ComplianceNotVerified,

    /// Transferencia restringida
    #[error("Transferencia restringida: {0}")]
    RestrictedTransfer(String),

    /// Estado no encontrado
    #[error("Estado no encontrado: {0}")]
    StateNotFound(String),

    /// Amount inválido
    #[error("Amount inválido: {0}")]
    InvalidAmount(String),

    /// Error de ordenamiento
    #[error("Error de ordenamiento: {0}")]
    OrderError(String),

    /// Error estándar de CosmWasm
    #[error("{0}")]
    StdError(String),

    /// Error de serialización
    #[error("Error de serialización: {0}")]
    SerializationError(String),

    /// No autorizado
    #[error("No autorizado: {0}")]
    Unauthorized(String),

    /// Status invalido
    #[error("Status invalido: {0}")]
    InvalidStatus(String),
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
