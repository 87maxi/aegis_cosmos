//! State management for credential issuer

use cosmwasm_std::Uint128;
use cw_storage_plus::{Item, Map};
use serde::{Deserialize, Serialize};

use crate::msg::{CredentialStatus, VerificationLevel};
use cosmwasm_std::Binary;

/// Credential data stored on-chain
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Credential {
    pub id: String,
    pub subject_wallet: String,
    pub verification_level: u8,
    pub jurisdiction_hash: Option<Binary>,
    pub sanctions_list_hash: Binary,
    pub issuance_date: u64,
    pub expiration_date: Option<u64>,
    pub status: u8,
    pub revoked_at: Option<u64>,
    pub revoke_reason: Option<String>,
}

/// Global configuration
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Config {
    /// Issuer address
    pub issuer: String,
    /// Issuer name
    pub issuer_name: String,
    /// Verification URL
    pub verification_url: String,
    /// Default expiration in days
    pub default_expiration_days: u64,
    /// Whether contract is paused
    pub paused: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            issuer: "issuer".to_string(),
            issuer_name: "AEGIS Credential Issuer".to_string(),
            verification_url: "https://aegis.network/verify".to_string(),
            default_expiration_days: 365,
            paused: false,
        }
    }
}

/// Key mappings
pub const CREDENTIALS: Map<String, Credential> = Map::new("credentials");
pub const CREDENTIALS_BY_SUBJECT: Map<String, Vec<String>> = Map::new("credentials_by_subject");
pub const ISSUER: Item<String> = Item::new("issuer");
pub const CONFIG: Item<Config> = Item::new("config");
pub const NEXT_CREDENTIAL_ID: Item<u64> = Item::new("next_credential_id");

/// Counts
pub const ACTIVE_COUNT: Item<Uint128> = Item::new("active_count");
pub const REVOKED_COUNT: Item<Uint128> = Item::new("revoked_count");
pub const EXPIRED_COUNT: Item<Uint128> = Item::new("expired_count");

/// Helper function to convert VerificationLevel to u8
pub fn level_to_u8(level: VerificationLevel) -> u8 {
    match level {
        VerificationLevel::None => 0,
        VerificationLevel::Basic => 1,
        VerificationLevel::Enhanced => 2,
        VerificationLevel::Institutional => 3,
    }
}

/// Helper function to convert VerificationLevel from u8
pub fn u8_to_level(level: u8) -> VerificationLevel {
    match level {
        0 => VerificationLevel::None,
        1 => VerificationLevel::Basic,
        2 => VerificationLevel::Enhanced,
        3 => VerificationLevel::Institutional,
        _ => VerificationLevel::None,
    }
}

/// Helper function to convert CredentialStatus to u8
pub fn status_to_u8(status: CredentialStatus) -> u8 {
    match status {
        CredentialStatus::Active => 0,
        CredentialStatus::Revoked => 1,
        CredentialStatus::Expired => 2,
    }
}

/// Helper function to convert CredentialStatus from u8
pub fn u8_to_status(status: u8) -> CredentialStatus {
    match status {
        0 => CredentialStatus::Active,
        1 => CredentialStatus::Revoked,
        2 => CredentialStatus::Expired,
        _ => CredentialStatus::Active,
    }
}
