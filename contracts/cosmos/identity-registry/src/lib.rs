//! # Identity Registry Contract
//!
//! Decentralized DID (Decentralized Identifier) registry for institutional wallets.
//! Manages identity profiles with verification levels and status tracking.

pub mod contract;
pub mod error;
pub mod msg;
pub mod state;

#[cfg(test)]
mod tests;
