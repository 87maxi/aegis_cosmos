//! Message types for revocation registry

use serde::{Deserialize, Serialize};

/// Instantiation message
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct InstantiateMsg {
    pub admin: String,
    /// Credential issuer contract address for inter-contract queries
    /// Optional for development, REQUIRED for production
    pub credential_issuer_addr: Option<String>,
}

/// Execute messages
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ExecuteMsg {
    /// Record a credential as revoked
    RecordRevocation {
        credential_id: String,
        reason: Option<String>,
    },
    /// Update admin
    UpdateAdmin {
        new_admin: String,
    },
    /// Pause/unpause
    TogglePause {},
}

/// Query messages
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum QueryMsg {
    /// Check if credential is revoked
    IsRevoked {
        credential_id: String,
    },
    /// Get revocation details
    GetRevocation {
        credential_id: String,
    },
    /// Count revoked credentials
    CountRevocations {},
    /// Get admin
    GetAdmin {},
    /// Get config
    GetConfig {},
}

/// Revocation entry
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct RevocationEntry {
    pub credential_id: String,
    pub subject_wallet: String,
    pub reason: Option<String>,
    pub revoked_at: u64,
}

/// Config response
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct ConfigResponse {
    pub admin: String,
    pub paused: bool,
    pub credential_issuer_addr: Option<String>,
}

/// Migrate message
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct MigrateMsg {
    pub new_version: String,
}
