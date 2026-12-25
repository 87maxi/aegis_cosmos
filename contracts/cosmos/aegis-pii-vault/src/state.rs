//! # Estado del PII Vault Contract

use cosmwasm_std::{Addr, Binary};
use cw_storage_plus::{Item, Map};
use serde::{Deserialize, Serialize};

/// Configuración del contrato
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Config {
    /// Dirección del administrador
    pub admin: Addr,
}

/// Almacenamiento de PII
/// Key: "pii:{pii_type}:{user_id}"
/// Value: Binary (encrypted data)
pub const PII_DATA: Map<String, Binary> = Map::new("pii_data");

/// Configuración del contrato
pub const CONFIG: Item<Config> = Item::new("config");

/// Generar key de PII para almacenamiento
///
/// Formato: "pii:{pii_type}:{user_id}"
///
/// # Arguments
/// * `pii_type` - Tipo de PII (ej: "passport", "id_card", "driver_license")
/// * `user_id` - Identificador único del usuario
///
/// # Examples
/// ```
/// let key = pii_key("passport", "user123");
/// assert_eq!(key, "pii:passport:user123");
/// ```
pub fn pii_key(pii_type: &str, user_id: &str) -> String {
    format!("pii:{}:{}", pii_type, user_id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pii_key_generation() {
        assert_eq!(pii_key("passport", "user123"), "pii:passport:user123");
        assert_eq!(pii_key("id_card", "alice"), "pii:id_card:alice");
        assert_eq!(
            pii_key("driver_license", "bob123"),
            "pii:driver_license:bob123"
        );
    }

    #[test]
    fn test_pii_key_empty_values() {
        assert_eq!(pii_key("", "user123"), "pii::user123");
        assert_eq!(pii_key("passport", ""), "pii:passport:");
    }
}
