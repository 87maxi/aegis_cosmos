//! Message types for credential issuer

use cosmwasm_std::Binary;
use serde::{Deserialize, Serialize};

/// Verification level
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Copy)]
pub enum VerificationLevel {
    None,
    Basic,
    Enhanced,
    Institutional,
}

/// Credential status
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Copy)]
pub enum CredentialStatus {
    Active,
    Revoked,
    Expired,
}

/// Instantiation message
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct InstantiateMsg {
    pub issuer_name: String,
    pub verification_url: String,
    pub default_expiration_days: u64,
}

/// Execute messages
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ExecuteMsg {
    /// Issue a new credential
    IssueCredential {
        /// Wallet address of the subject
        subject_wallet: String,
        /// Verification level achieved
        verification_level: VerificationLevel,
        /// Jurisdiction hash (optional)
        jurisdiction_hash: Option<Binary>,
        /// Sanctions list hash
        sanctions_list_hash: Binary,
        /// Expiration in days
        expiration_days: Option<u64>,
    },
    /// Revoke a credential
    RevokeCredential {
        /// Credential ID
        credential_id: String,
        /// Reason for revocation
        reason: Option<String>,
    },
    /// Update issuer configuration
    UpdateIssuer {
        /// New issuer name
        issuer_name: Option<String>,
        /// New verification URL
        verification_url: Option<String>,
        /// New default expiration
        default_expiration_days: Option<u64>,
    },
    /// Pause/unpause the contract
    TogglePause {},
    /// Transfer issuer role
    TransferIssuer {
        new_issuer: String,
    },
}

/// Query messages
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum QueryMsg {
    /// Get credential by ID
    GetCredential {
        credential_id: String,
    },
    /// Get credentials by subject
    GetCredentialsBySubject {
        subject_wallet: String,
        start_after: Option<String>,
        limit: Option<u32>,
    },
    /// Check if credential is revoked
    IsCredentialRevoked {
        credential_id: String,
    },
    /// Count total credentials
    CountCredentials {},
    /// Count credentials by status
    CountCredentialsByStatus {},
    /// Get issuer info
    GetIssuer {},
    /// Get config
    GetConfig {},
}

/// Credential response
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct CredentialResponse {
    pub id: String,
    pub subject_wallet: String,
    pub verification_level: VerificationLevel,
    pub jurisdiction_hash: Option<Binary>,
    pub sanctions_list_hash: Binary,
    pub issuance_date: u64,
    pub expiration_date: Option<u64>,
    pub status: CredentialStatus,
    pub revoked_at: Option<u64>,
    pub revoke_reason: Option<String>,
}

/// Credential issuer response
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct IssuerResponse {
    pub name: String,
    pub verification_url: String,
}

/// Config response
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct ConfigResponse {
    pub issuer: String,
    pub issuer_name: String,
    pub verification_url: String,
    pub default_expiration_days: u64,
    pub paused: bool,
}

/// Credential counts response
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct CredentialCountsResponse {
    pub active: u64,
    pub revoked: u64,
    pub expired: u64,
}

/// Migrate message
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct MigrateMsg {
    pub new_version: String,
}
