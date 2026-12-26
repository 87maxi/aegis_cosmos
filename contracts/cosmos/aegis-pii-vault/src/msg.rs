//! # Messages para el PII Vault Contract

use cosmwasm_schema::{cw_serde, QueryResponses};
use cosmwasm_std::Binary;

/// Inicialización del contrato
#[cw_serde]
pub struct InstantiateMsg {
    /// Admin address for management
    pub admin: String,
    /// TEE Enclave endpoint URL (opcional para enclave remoto)
    pub enclave_endpoint: Option<String>,
}

/// Ejecución del contrato
#[cw_serde]
pub enum ExecuteMsg {
    /// Store encrypted PII data
    StorePii {
        /// User identifier
        user_id: String,
        /// Type of PII (identity, financial, health, etc.)
        pii_type: String,
        /// Encrypted data (TEE-encrypted)
        encrypted_data: Binary,
    },
    /// Retrieve encrypted PII data
    GetPii {
        /// User identifier
        user_id: String,
        /// Type of PII to retrieve
        pii_type: String,
    },
    /// Delete PII data
    DeletePii {
        /// User identifier
        user_id: String,
        /// Type of PII to delete
        pii_type: String,
    },
    /// Update admin address
    UpdateAdmin {
        /// New admin address
        new_admin: String,
    },
    /// Enclave Call: Decrypt PII data via TEE enclave
    /// Realiza decryption dentro del enclave TEE seguro
    EnclaveDecrypt {
        /// User identifier
        user_id: String,
        /// Type of PII
        pii_type: String,
        /// Enclave proof of decryption request
        enclave_proof: Option<String>,
    },
    /// Enclave Call: Register verification key for enclave attestation
    /// Registra clave de verificación para atestación del enclave
    EnclaveRegisterKey {
        /// Algoritmo de verificación
        algorithm: String,
        /// Versión del algoritmo
        version: String,
        /// Clave pública de verificación (base64)
        verification_key: String,
        /// Metadata del enclave (opcional)
        metadata: Option<String>,
    },
    /// Enclave Call: Attest enclave and verify its integrity
    /// Atesta el enclave y verifica su integridad
    EnclaveAttest {
        /// Enclave identifier
        enclave_id: String,
        /// Remote attestation proof (quote)
        attestation_proof: String,
        /// Nonce para freshness
        nonce: Option<String>,
    },
    /// Set decryption policy for specific PII type
    /// Configura política de decryption para tipo específico de PII
    SetDecryptionPolicy {
        /// Type of PII
        pii_type: String,
        /// Policy: who can decrypt (admin_only, authorized_users, anyone)
        policy: String,
        /// Required authorization (list of addresses or roles)
        authorization: Option<Vec<String>>,
    },
}

/// Consultas al contrato
#[cw_serde]
#[derive(QueryResponses)]
pub enum QueryMsg {
    /// Get PII data
    #[returns(PiiResponse)]
    GetPii { user_id: String, pii_type: String },
    /// Get contract config
    #[returns(ConfigResponse)]
    Config {},
    /// List PII types for user
    #[returns(PiiListResponse)]
    ListPii { user_id: String },
    /// Get decryption policy
    #[returns(DecryptionPolicyResponse)]
    GetDecryptionPolicy { pii_type: String },
    /// List registered enclave keys
    #[returns(EnclaveKeyListResponse)]
    EnclaveKeys {
        start_after: Option<String>,
        limit: Option<u64>,
    },
    /// Get enclave attestation status
    #[returns(EnclaveStatusResponse)]
    EnclaveStatus { enclave_id: String },
}

/// Respuesta de PII
#[cw_serde]
pub struct PiiResponse {
    /// Whether PII exists
    pub exists: bool,
    /// Encrypted data (hex encoded)
    pub encrypted_data: Option<String>,
    /// Decryption status
    pub decryption_status: Option<String>,
}

/// Lista de PII types
#[cw_serde]
pub struct PiiListResponse {
    /// User ID
    pub user_id: String,
    /// Available PII types
    pub pii_types: Vec<String>,
}

/// Config del contrato
#[cw_serde]
pub struct ConfigResponse {
    /// Admin address
    pub admin: String,
    /// Enclave endpoint
    pub enclave_endpoint: Option<String>,
}

/// Policy de decryption
#[cw_serde]
pub struct DecryptionPolicyResponse {
    /// PII type
    pub pii_type: String,
    /// Policy type
    pub policy: String,
    /// Authorized parties
    pub authorized: Vec<String>,
}

/// Lista de keys de enclave
#[cw_serde]
pub struct EnclaveKeyListResponse {
    /// Total de keys
    pub total: u64,
    /// Lista de keys
    pub keys: Vec<EnclaveKeyResponse>,
}

/// Response de clave de enclave
#[cw_serde]
pub struct EnclaveKeyResponse {
    /// Algorithm identifier
    pub algorithm: String,
    /// Version
    pub version: String,
    /// Status (active, deprecated)
    pub status: String,
    /// Registered at
    pub registered_at: u64,
}

/// Status de attestation de enclave
#[cw_serde]
pub struct EnclaveStatusResponse {
    /// Enclave ID
    pub enclave_id: String,
    /// Status (verified, pending, revoked)
    pub status: String,
    /// Last attestation time
    pub last_attested_at: Option<u64>,
    /// Attestation proof hash
    pub proof_hash: Option<String>,
}

/// Mensaje de migración para upgrades del contrato
#[cw_serde]
pub struct MigrateMsg {
    /// Nueva versión del contrato
    pub new_version: String,
}
