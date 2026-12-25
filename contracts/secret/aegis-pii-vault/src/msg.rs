//! # Messages para el contrato AEGIS PII Vault

use cosmwasm_schema::{cw_serde, QueryResponses};
use cosmwasm_std::{Binary, Uint128};
use serde::{Deserialize, Serialize};

/// Inicialización del contrato
#[cw_serde]
pub struct InstantiateMsg {
    /// Admin del contrato
    pub admin: String,
    /// Algoritmo de encriptación (AES-256-GCM, ChaCha20-Poly1305)
    pub encryption_algorithm: String,
    /// Días para rotación de clave
    pub key_rotation_days: u64,
    /// Max entries permitidos
    pub max_entries: u64,
    /// Días antes de limpieza automática
    pub auto_cleanup_days: u64,
}

/// Ejecución del contrato
#[cw_serde]
pub enum ExecuteMsg {
    /// Store PII data (only within TEE)
    StorePII {
        /// User ID (anonimized)
        user_id: String,
        /// Tipo de dato (kyc, aml, document, biometric)
        data_type: String,
        /// Datos encriptados
        encrypted_data: Binary,
        /// Metadata opcional
        metadata: Option<String>,
    },
    /// Retrieve PII data
    RetrievePII {
        /// User ID
        user_id: String,
        /// Tipo de dato
        data_type: String,
    },
    /// Update PII data
    UpdatePII {
        user_id: String,
        data_type: String,
        encrypted_data: Binary,
    },
    /// Revoke access to PII
    RevokePII {
        user_id: String,
    },
    /// Delete PII (admin only)
    DeletePII {
        user_id: String,
    },
    /// Rotate encryption key (admin only)
    RotateKey,
    /// Update configuration
    UpdateConfig {
        new_config: EncryptionConfig,
    },
}

/// Respuestas de ejecución
#[cw_serde]
pub enum ExecuteResponse {
    /// PII stored
    PIISTored {
        user_id: String,
        data_type: String,
        timestamp: u64,
    },
    /// PII retrieved
    PIIRetrieved {
        user_id: String,
        data_type: String,
    },
    /// PII updated
    PIIUpdated {
        user_id: String,
        data_type: String,
        version: u32,
    },
    /// PII revoked
    PIIRevoked {
        user_id: String,
        revoked_count: u32,
    },
    /// Key rotated
    KeyRotated {
        timestamp: u64,
    },
}

/// Consultas al contrato
#[cw_serde]
#[derive(QueryResponses)]
pub enum QueryMsg {
    /// Get PII by user_id and data_type
    #[returns(Option<PIIResponse>)]
    GetPII {
        user_id: String,
        data_type: String,
    },
    /// Get PII history for user
    #[returns(PIIHistoryResponse)]
    GetPIIHistory {
        user_id: String,
    },
    /// Vault statistics
    #[returns(VaultStats)]
    VaultStats {},
    /// Configuration
    #[returns(EncryptionConfig)]
    Config {},
}

/// Response de PII
#[cw_serde]
pub struct PIIResponse {
    /// PII existe
    pub exists: bool,
    /// Entry de PII
    pub entry: Option<VaultEntry>,
}

/// History de PII
#[cw_serde]
pub struct PIIHistoryResponse {
    /// User ID
    pub user_id: String,
    /// Entries
    pub entries: Vec<VaultEntry>,
    /// Total count
    pub total_count: u64,
}

/// Statistics del vault
#[cw_serde]
pub struct VaultStats {
    /// Total entries
    pub total_count: u64,
    /// Active entries
    pub active_count: u64,
    /// Revoked entries
    pub revoked_count: u64,
    /// KYC entries
    pub kyc_count: u64,
    /// AML entries
    pub aml_count: u64,
    /// Document entries
    pub document_count: u64,
    /// Biometric entries
    pub biometric_count: u64,
    /// Other entries
    pub other_count: u64,
}

/// Info del contrato
#[cw_serde]
pub struct InfoResponse {
    /// Name del contrato
    pub name: String,
    /// Version
    pub version: String,
    /// Total entries
    pub total_entries: u64,
}

/// Configuración de encriptación
#[cw_serde]
pub struct EncryptionConfig {
    /// Admin del contrato
    pub admin: String,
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

impl std::fmt::Display for EntryStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EntryStatus::Active => write!(f, "active"),
            EntryStatus::Revoked => write!(f, "revoked"),
        }
    }
}
