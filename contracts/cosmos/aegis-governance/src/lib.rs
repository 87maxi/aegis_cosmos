//! # AEGIS Governance
//!
//! Contrato de gobernanza para actualizaciones cripto-ágiles

#![deny(clippy::all)]
#![allow(missing_docs)]

pub mod algorithm_registry;
pub mod contract;
pub mod error;
pub mod msg;
pub mod state;

pub use crate::algorithm_registry::AlgorithmStatus;
pub use crate::error::{ContractError, Result};
