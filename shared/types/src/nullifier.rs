//! # Types for Nullifiers

use serde::{Deserialize, Serialize};

/// Nullifier único
pub type Nullifier = [u8; 32];

/// Registro de nullifier
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NullifierEntry {
    /// Nullifier hash
    pub nullifier: Nullifier,
    /// Version del algoritmo
    pub algorithm_version: String,
    /// Timestamp de registro
    pub registered_at: u64,
    /// Metadata opcional
    pub metadata: Option<String>,
}
