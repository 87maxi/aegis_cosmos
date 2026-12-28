//! State management for revocation registry

use cosmwasm_std::Uint128;
use cw_storage_plus::{Item, Map};
use serde::{Deserialize, Serialize};

/// Revocation entry
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct RevocationEntry {
    pub credential_id: String,
    pub subject_wallet: String,
    pub reason: Option<String>,
    pub revoked_at: u64,
}

/// Global configuration
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Config {
    /// Admin address
    pub admin: String,
    /// Whether contract is paused
    pub paused: bool,
    /// Credential issuer contract address (for inter-contract queries)
    pub credential_issuer_addr: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            admin: "admin".to_string(),
            paused: false,
            credential_issuer_addr: None,
        }
    }
}

/// Key mappings
pub const REVOCATIONS: Map<String, RevocationEntry> = Map::new("revocations");
pub const ADMIN: Item<String> = Item::new("admin");
pub const CONFIG: Item<Config> = Item::new("config");
pub const REVOCATION_COUNT: Item<Uint128> = Item::new("revocation_count");
