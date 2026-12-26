//! State management for identity registry

use cosmwasm_std::Addr;
use cw_storage_plus::{Item, Map};
use serde::{Deserialize, Serialize};

/// Verification level
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Copy)]
pub enum VerificationLevel {
    None,
    Basic,
    Enhanced,
    Institutional,
}

/// Identity status
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Copy)]
pub enum IdentityStatus {
    Active,
    Suspended,
    Revoked,
}

/// Identity profile
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct IdentityProfile {
    pub did: String,
    pub wallet: String,
    pub verification_level: u8,
    pub created_at: u64,
    pub updated_at: u64,
    pub status: u8,
}

pub const IDENTITIES: Map<String, IdentityProfile> = Map::new("identities");
pub const ADMIN: Item<String> = Item::new("admin");
