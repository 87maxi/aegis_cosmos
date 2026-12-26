//! Contract errors for aegis-identity-registry (simplified)

use cosmwasm_std::StdError;
use thiserror::Error;

#[derive(Error, Debug, PartialEq)]
pub enum ContractError {
    #[error("{0}")]
    Std(#[from] StdError),

    #[error("Unauthorized: {0}")]
    Unauthorized(String),

    #[error("DID already registered: {0}")]
    DidAlreadyRegistered(String),

    #[error("Wallet already registered: {0}")]
    WalletAlreadyRegistered(String),

    #[error("Identity not found: {0}")]
    IdentityNotFound(String),
}
