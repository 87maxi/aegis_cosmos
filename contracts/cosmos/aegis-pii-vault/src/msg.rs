//! # Messages para el PII Vault Contract

use cosmwasm_schema::{cw_serde, QueryResponses};
use cosmwasm_std::Binary;

/// Inicialización del contrato
#[cw_serde]
pub struct InstantiateMsg {
    /// Admin address for management
    pub admin: String,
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
}

/// Respuesta de PII
#[cw_serde]
pub struct PiiResponse {
    /// Whether PII exists
    pub exists: bool,
    /// Encrypted data (hex encoded)
    pub encrypted_data: Option<String>,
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
}
