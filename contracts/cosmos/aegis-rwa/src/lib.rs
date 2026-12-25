//! # AEGIS RWA Token
//!
//! Contrato CosmWasm para tokenización de activos del mundo real (RWA)
//! con cumplimiento AML/KYC y verificación ZK.
//!
//! ## Características
//! - Token CW20 extendido con pausas de emergencia
//! - Integración de compliance KYC/AML
//! - Soporte para transferencias restringidas
//! - Eventos para indexación off-chain

#![deny(clippy::all)]
#![allow(missing_docs)]

pub mod contract;
pub mod error;
pub mod msg;
pub mod state;

pub use crate::error::{ContractError, Result};
