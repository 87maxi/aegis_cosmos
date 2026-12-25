//! # State management para AEGIS PII Vault

use cosmwasm_schema::cw_serde;
use cosmwasm_std::{Addr, Binary};
use cw_storage_plus::{Item, Map};

/// Entry en el vault
#[cw_serde]
pub struct VaultEntry {
    /// User ID (anonimized)
    pub user_id: String,
    /// Tipo de dato
    pub data_type: String,
    /// Datos encriptados
    pub encrypted_data: Binary,
    /// Timestamp de creación
    pub created_at: u64,
    /// Timestamp de última actualización
    pub updated_at: u64,
    /// Status
    pub status: EntryStatus,
    /// Metadata opcional
    pub metadata: Option<String>,
    /// Version
    pub version: u32,
    /// Timestamp de revocación
    pub revoked_at: Option<u64>,
}

/// Status de entry
#[cw_serde]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EntryStatus {
    /// Active
    Active,
    /// Revoked
    Revoked,
}

impl Default for EntryStatus {
    fn default() -> Self {
        EntryStatus::Active
    }
}

/// Configuración del contrato
#[cw_serde]
pub struct EncryptionConfig {
    /// Admin del contrato
    pub admin: Addr,
    /// Algoritmo de encriptación
    pub encryption_algorithm: String,
    /// Días para rotación de clave
    pub key_rotation_days: u64,
    /// Max entries
    pub max_entries: u64,
    /// Días para cleanup automático
    pub auto_cleanup_days: u64,
    /// Timestamp de última rotación
    pub last_key_rotation: Option<u64>,
}

/// Claves de almacenamiento
pub const CONFIG: Item<EncryptionConfig> = Item::new("config");
pub const PII_VAULT: Map<String, VaultEntry> = Map::new("pii_vault");
