//! # AEGIS PII Vault (Secret Network)
//!
//! Contrato Secret Network para almacenamiento seguro de PII en TEE

#![deny(missing_docs)]
#![deny(clippy::all)]

pub mod contract;
pub mod error;
pub mod msg;
pub mod state;

pub use crate::error::{ContractError, Result};
