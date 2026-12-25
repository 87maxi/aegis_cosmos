//! # State management para AEGIS Nullifier Registry

use cosmwasm_schema::cw_serde;
use cosmwasm_std::Addr;
use cw_storage_plus::{Item, Map};

/// Registro de nullifier
#[cw_serde]
pub struct NullifierEntry {
    /// Nullifier hash
    pub nullifier: String,
    /// Version del algoritmo
    pub algorithm_version: String,
    /// Timestamp de registro
    pub registered_at: u64,
    /// Metadata opcional
    pub metadata: Option<String>,
}

/// Configuración del contrato
#[cw_serde]
pub struct Config {
    /// Admin del contrato
    pub admin: Addr,
    /// Max nullifiers to store
    pub max_nullifiers: Option<u64>,
}

/// Claves de almacenamiento
pub const CONFIG: Item<Config> = Item::new("config");
pub const NULLIFIERS: Map<String, NullifierEntry> = Map::new("nullifiers");
