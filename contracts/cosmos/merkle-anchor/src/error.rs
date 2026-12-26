//! Contract errors for merkle anchor

use cosmwasm_std::StdError;
use thiserror::Error;

#[derive(Error, Debug, PartialEq)]
pub enum ContractError {
    #[error("{0}")]
    Std(#[from] StdError),

    #[error("Unauthorized: {0}")]
    Unauthorized(String),

    #[error("Merkle root not found: {0}")]
    RootNotFound(String),

    #[error("Invalid proof: {0}")]
    InvalidProof(String),

    #[error("Contract is paused")]
    Paused,
}
