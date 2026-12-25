//! # Types for Credentials

use serde::{Deserialize, Serialize};

/// Tipo de credencial
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CredentialType {
    Kyc,
    Aml,
    Both,
}

/// Status de credencial
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CredentialStatus {
    Pending,
    Verified,
    Revoked,
    Expired,
}

/// Credencial estructural
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Credential {
    /// Hash de la credencial
    pub hash: [u8; 32],
    /// Tipo de credencial
    pub credential_type: CredentialType,
    /// Status actual
    pub status: CredentialStatus,
    /// Timestamp de emisión
    pub issued_at: u64,
    /// Timestamp de expiración (opcional)
    pub expires_at: Option<u64>,
    /// Versión del algoritmo
    pub algorithm_version: String,
}
