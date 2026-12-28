//! Contract errors for revocation registry

use cosmwasm_std::StdError;
use thiserror::Error;

#[derive(Error, Debug, PartialEq)]
pub enum ContractError {
    #[error("{0}")]
    Std(#[from] StdError),

    #[error("Unauthorized: {0}")]
    Unauthorized(String),

    #[error("Credential already revoked: {0}")]
    CredentialAlreadyRevoked(String),

    #[error("Credential not found: {0}")]
    CredentialNotFound(String),

    #[error("Contract is paused")]
    Paused,

    #[error("Credential issuer query failed: {0}")]
    CredentialIssuerQuery(String),
}
