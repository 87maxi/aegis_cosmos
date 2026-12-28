//! # Error types para AEGIS Governance

use cosmwasm_std::StdError;
use thiserror::Error;

/// Error types para el contrato de gobernanza
#[derive(Error, Debug, PartialEq)]
pub enum ContractError {
    /// Error de CW3 Multisig
    #[error("{0}")]
    CW3Error(String),

    /// Error de CW20
    #[error("{0}")]
    CW20Error(String),

    /// Error de serialización
    #[error("{0}")]
    StdError(String),

    /// Propuesta no encontrada
    #[error("Propuesta no encontrada: {0}")]
    ProposalNotFound(u64),

    /// Ya votado
    #[error("Ya has votado en esta propuesta: {0}")]
    AlreadyVoted(u64),

    /// Propuesta no es pasible de votar
    #[error("Propuesta no esta votable: {0}")]
    NotVotable(String),

    /// Quorum no alcanzado
    #[error("Quorum no alcanzado: {0}")]
    QuorumNotReached(String),

    /// Votos insuficientes
    #[error("Votos insuficientes: {0}")]
    InsufficientVotes(String),

    /// Proposal ya cerrada
    #[error("Proposal ya cerrada: {0}")]
    ProposalClosed(u64),

    /// Error personalizado para proposal cerrada con mensaje
    #[error("{0}")]
    ProposalClosedMessage(String),

    /// Unauthorized
    #[error("{0}")]
    Unauthorized(String),

    /// Status invalido
    #[error("Status invalido: {0}")]
    InvalidStatus(String),

    /// Deadline ya pasado
    #[error("Deadline ya pasado")]
    DeadlineExceeded,

    /// Snapshot no encontrado
    #[error("Snapshot no encontrado para propuesta: {0}")]
    SnapshotNotFound(u64),

    /// Error al guardar snapshot
    #[error("Error al guardar snapshot: {0}")]
    SnapshotError(String),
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
