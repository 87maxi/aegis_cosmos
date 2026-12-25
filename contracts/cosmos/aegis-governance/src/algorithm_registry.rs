//! # Algorithm Registry
//!
//! Registro de algoritmos criptográficos para cripto-agilidad

use cosmwasm_schema::cw_serde;
use cosmwasm_std::{Addr, Uint128};
use cw_storage_plus::{Item, Map};

/// Registro de algoritmo
#[cw_serde]
pub struct AlgorithmEntry {
    /// ID único del algoritmo
    pub id: String,
    /// Nombre del algoritmo
    pub name: String,
    /// Versión semántica
    pub version: String,
    /// Status (active, deprecated, retired)
    pub status: AlgorithmStatus,
    /// Fecha de activación
    pub activated_at: u64,
    /// Fecha de deprecación (opcional)
    pub deprecated_at: Option<u64>,
    /// Clave pública de verificación (base64)
    pub verification_key: String,
    /// Metadata del algoritmo
    pub metadata: Option<String>,
}

/// Status de algoritmo
#[cw_serde]
pub enum AlgorithmStatus {
    /// Algoritmo activo y en uso
    Active,
    /// Algoritmo deprecado pero aún soportado
    Deprecated,
    /// Algoritmo retirado (no usar)
    Retired,
}

impl std::fmt::Display for AlgorithmStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AlgorithmStatus::Active => write!(f, "active"),
            AlgorithmStatus::Deprecated => write!(f, "deprecated"),
            AlgorithmStatus::Retired => write!(f, "retired"),
        }
    }
}

/// Configuración de algoritmos
#[cw_serde]
pub struct AlgorithmConfig {
    /// Admin del registro
    pub admin: Addr,
    /// Algoritmo activo actual
    pub active_algorithm_id: String,
    /// Máximo número de algoritmos soportados
    pub max_algorithms: u64,
    /// Periodo mínimo de deprecación antes de retiro (días)
    pub deprecation_period_days: u64,
}

/// Claves de almacenamiento
pub const ALGORITHMS: Map<String, AlgorithmEntry> = Map::new("algorithms");
pub const CONFIG: Item<AlgorithmConfig> = Item::new("config");
pub const ALGORITHM_HISTORY: Map<u64, AlgorithmEntry> = Map::new("algorithm_history");
pub const USAGE_COUNTS: Map<String, Uint128> = Map::new("usage_counts");

/// Response de algoritmo para queries
#[cw_serde]
pub struct AlgorithmEntryResponse {
    /// ID
    pub id: String,
    /// Nombre
    pub name: String,
    /// Versión
    pub version: String,
    /// Status
    pub status: AlgorithmStatus,
    /// Activated at
    pub activated_at: u64,
    /// Deprecated at
    pub deprecated_at: Option<u64>,
    /// Metadata
    pub metadata: Option<String>,
}

/// Lista de algoritmos
#[cw_serde]
pub struct AlgorithmListResponse {
    /// Total de algoritmos
    pub total: u64,
    /// Lista de algoritmos
    pub algorithms: Vec<AlgorithmEntryResponse>,
}
