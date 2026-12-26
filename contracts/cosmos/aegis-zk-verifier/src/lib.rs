//! # AEGIS ZK Verifier
//!
//! CosmWasm contract for Groth16 proof verification

#![deny(clippy::all)]
#![allow(missing_docs)]

pub mod contract;
pub mod error;
pub mod ibc;
pub mod ibc_impl;
pub mod msg;
pub mod state;

// Re-exports
pub use crate::error::{ContractError, Result};
pub use crate::ibc::{IbcAcknowledgement, IbcPacketData};
