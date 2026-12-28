//! Message types for identity registry

use cosmwasm_std::Binary;
use serde::{Deserialize, Serialize};

/// Instantiation message
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct InstantiateMsg {
    pub admin: String,
    pub max_metadata_hash_size: u32,
}

/// Verification level
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Copy)]
pub enum VerificationLevel {
    None,
    Basic,
    Enhanced,
    Institutional,
}

impl TryFrom<u8> for VerificationLevel {
    type Error = ();
    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(VerificationLevel::None),
            1 => Ok(VerificationLevel::Basic),
            2 => Ok(VerificationLevel::Enhanced),
            3 => Ok(VerificationLevel::Institutional),
            _ => Err(()),
        }
    }
}

impl From<VerificationLevel> for u8 {
    fn from(val: VerificationLevel) -> Self {
        match val {
            VerificationLevel::None => 0,
            VerificationLevel::Basic => 1,
            VerificationLevel::Enhanced => 2,
            VerificationLevel::Institutional => 3,
        }
    }
}

/// Identity status
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Copy)]
pub enum IdentityStatus {
    Active,
    Suspended,
    Revoked,
}

impl TryFrom<u8> for IdentityStatus {
    type Error = ();
    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(IdentityStatus::Active),
            1 => Ok(IdentityStatus::Suspended),
            2 => Ok(IdentityStatus::Revoked),
            _ => Err(()),
        }
    }
}

/// Execute messages
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ExecuteMsg {
    RegisterIdentity {
        did: String,
        wallet: String,
        verification_level: VerificationLevel,
        metadata_hash: Option<Binary>,
    },
    UpdateVerificationLevel {
        wallet: String,
        new_level: VerificationLevel,
    },
    SuspendIdentity {
        wallet: String,
        reason: Option<String>,
    },
    ReactivateIdentity {
        wallet: String,
    },
    RevokeIdentity {
        wallet: String,
        reason: Option<String>,
    },
    UpdateMetadataHash {
        wallet: String,
        metadata_hash: Binary,
    },
    TransferAdmin {
        new_admin: String,
    },
    TogglePause {},
    UpdateAdmin {
        new_admin: String,
    },
    UpdateMaxMetadataHashSize {
        max_size: u32,
    },
}

/// Query messages
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum QueryMsg {
    GetIdentity {
        wallet: String,
    },
    ResolveDid {
        did: String,
    },
    ListIdentities {
        start_after: Option<String>,
        limit: Option<u32>,
    },
    CountIdentities {},
    GetAdmin {},
    GetConfig {},
    GetVerificationCounts {},
    GetStatusCounts {},
}

/// Response types
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct IdentityResponse {
    pub did: String,
    pub wallet: String,
    pub verification_level: VerificationLevel,
    pub created_at: u64,
    pub updated_at: u64,
    pub metadata_hash: Option<Binary>,
    pub status: IdentityStatus,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct CountResponse {
    pub count: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct ConfigResponse {
    pub admin: String,
    pub max_metadata_hash_size: u32,
    pub paused: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct VerificationCountsResponse {
    pub none: u64,
    pub basic: u64,
    pub enhanced: u64,
    pub institutional: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct StatusCountsResponse {
    pub active: u64,
    pub suspended: u64,
    pub revoked: u64,
}

/// Migrate message
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct MigrateMsg {
    pub new_version: String,
}
