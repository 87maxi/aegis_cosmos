//! # AEGIS Nullifier Registry
//!
//! Contrato para registro de nullifiers y prevención de replay attacks

#![deny(clippy::all)]
#![allow(missing_docs)]

pub mod contract;
pub mod error;
pub mod msg;
pub mod state;

pub use crate::error::{ContractError, Result};
