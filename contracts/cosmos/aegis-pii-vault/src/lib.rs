//! # AEGIS PII Vault
//!
//! Secret Network contract para almacenamiento seguro de información personalmente identificable (PII)
//! usando encriptación TEE-based

pub mod contract;
pub mod error;
pub mod msg;
pub mod state;

pub use crate::error::{ContractError, Result};
pub use crate::state::pii_key;
