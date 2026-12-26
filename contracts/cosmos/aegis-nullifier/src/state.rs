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
    /// Timestamp de expiry (None = nunca expira)
    pub expires_at: Option<u64>,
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
    /// TTL default para nullifiers en segundos (None = nunca expira)
    pub default_expiry_seconds: Option<u64>,
    /// Rate limiting: max registrations por window
    pub rate_limit_max: Option<u64>,
    /// Rate limiting: window size en segundos
    pub rate_limit_window_seconds: u64,
}

/// Registro de rate limit por address
#[cw_serde]
pub struct RateLimitEntry {
    /// Address del registrante
    pub address: String,
    /// Timestamp del último registro en la ventana
    pub last_registration_at: u64,
    /// Count de registros en la ventana actual
    pub count_in_window: u64,
}

/// Claves de almacenamiento
pub const CONFIG: Item<Config> = Item::new("config");
pub const NULLIFIERS: Map<String, NullifierEntry> = Map::new("nullifiers");
pub const RATE_LIMITS: Map<String, RateLimitEntry> = Map::new("rate_limits");
