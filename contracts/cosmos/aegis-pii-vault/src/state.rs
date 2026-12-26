//! # Estado del PII Vault Contract

use cosmwasm_std::{Addr, Binary, Uint128};
use cw_storage_plus::{Item, Map};
use serde::{Deserialize, Serialize};

/// Configuración del contrato
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Config {
    /// Dirección del administrador
    pub admin: Addr,
    /// TEE Enclave endpoint (opcional para enclave remoto)
    pub enclave_endpoint: Option<String>,
    /// Decryption policy default (admin_only, authorized_users, anyone)
    pub default_decryption_policy: String,
}

/// Almacenamiento de PII
/// Key: "pii:{pii_type}:{user_id}"
/// Value: Binary (encrypted data)
pub const PII_DATA: Map<String, Binary> = Map::new("pii_data");

/// Configuración del contrato
pub const CONFIG: Item<Config> = Item::new("config");

/// Claves de verificación del enclave para attestation
pub const ENCLAVE_KEYS: Map<String, EnclaveKey> = Map::new("enclave_keys");

/// Políticas de decryption por tipo de PII
pub const DECRYPTION_POLICIES: Map<String, DecryptionPolicy> = Map::new("decryption_policies");

/// Estado de attestation del enclave
pub const ENCLAVE_STATUS: Map<String, EnclaveStatus> = Map::new("enclave_status");

/// Estructura de clave de verificación del enclave
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct EnclaveKey {
    /// Algoritmo de verificación
    pub algorithm: String,
    /// Versión del algoritmo
    pub version: String,
    /// Clave pública de verificación (base64)
    pub verification_key: String,
    /// Metadata del enclave (opcional)
    pub metadata: Option<String>,
    /// Status (active, deprecated, revoked)
    pub status: String,
    /// Registered at timestamp
    pub registered_at: u64,
}

/// Política de decryption
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct DecryptionPolicy {
    /// Tipo de PII
    pub pii_type: String,
    /// Política: admin_only, authorized_users, anyone
    pub policy: String,
    /// Partes autorizadas (direcciones o roles)
    pub authorized: Vec<String>,
}

/// Estado de attestation del enclave
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct EnclaveStatus {
    /// Enclave ID
    pub enclave_id: String,
    /// Status (verified, pending, revoked)
    pub status: String,
    /// Última attestation timestamp
    pub last_attested_at: Option<u64>,
    /// Hash de la prueba de attestation
    pub proof_hash: Option<String>,
    /// Nonce usado para freshness
    pub nonce: Option<String>,
}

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
/// let key = aegis_pii_vault::pii_key("passport", "user123");
/// assert_eq!(key, "pii:passport:user123");
/// ```
pub fn pii_key(pii_type: &str, user_id: &str) -> String {
    format!("pii:{}:{}", pii_type, user_id)
}

/// Generar hash de attestation proof para tracking
pub fn compute_proof_hash(proof: &str) -> String {
    // Simple hash computation - in production use proper hash function
    format!("sha256:{}", proof.chars().take(64).collect::<String>())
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

    #[test]
    fn test_proof_hash() {
        let proof = "attestation_quote_data";
        let hash = compute_proof_hash(proof);
        assert!(hash.starts_with("sha256:"));
    }
}
