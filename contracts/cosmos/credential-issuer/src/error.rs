//! Contract errors for credential issuer

use cosmwasm_std::StdError;
use thiserror::Error;

#[derive(Error, Debug, PartialEq)]
pub enum ContractError {
    #[error("{0}")]
    Std(#[from] StdError),

    #[error("Unauthorized: {0}")]
    Unauthorized(String),

    #[error("Credential already issued: {0}")]
    CredentialAlreadyIssued(String),

    #[error("Identity not found: {0}")]
    IdentityNotFound(String),

    #[error("Credential not found: {0}")]
    CredentialNotFound(String),

    #[error("Credential already revoked: {0}")]
    CredentialAlreadyRevoked(String),

    #[error("Invalid credential ID format")]
    InvalidCredentialId,

    #[error("Contract is paused")]
    Paused,
}
