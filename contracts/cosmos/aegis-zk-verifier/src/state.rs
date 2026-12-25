//! # State management para AEGIS ZK Verifier

use cosmwasm_schema::cw_serde;
use cosmwasm_std::Addr;
use cw_storage_plus::{Item, Map};

/// Clave de verificación registrada
#[cw_serde]
pub struct VerificationKeyEntry {
    /// Version del algoritmo
    pub algorithm_version: String,
    /// Clave de verificación (base64)
    pub verification_key: String,
    /// Nombre del algoritmo
    pub algorithm_name: String,
    /// Activated timestamp
    pub activated_at: u64,
    /// Status (active, deprecated)
    pub status: VerificationKeyStatus,
}

/// Status de clave de verificación
#[cw_serde]
pub enum VerificationKeyStatus {
    /// Clave activa
    Active,
    /// Clave deprecada
    Deprecated,
}

/// Configuración del contrato
#[cw_serde]
pub struct Config {
    /// Clave de verificación por defecto
    pub default_verification_key: Option<String>,
    /// Versión de algoritmo por defecto
    pub default_algorithm_version: String,
    /// Admin del contrato
    pub admin: Addr,
}

/// Claves de almacenamiento
pub const CONFIG: Item<Config> = Item::new("config");
pub const VERIFICATION_KEYS: Map<String, VerificationKeyEntry> = Map::new("verification_keys");
pub const VERIFIED_NULLIFIERS: Map<String, ()> = Map::new("verified_nullifiers");
