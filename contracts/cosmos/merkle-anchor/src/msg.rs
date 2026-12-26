//! Message types for merkle anchor

use serde::{Deserialize, Serialize};

/// Instantiation message
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct InstantiateMsg {
    pub admin: String,
}

/// Execute messages
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ExecuteMsg {
    AddLeaf { leaf: Vec<u8> },
    UpdateRoot {},
    UpdateAdmin { new_admin: String },
    TogglePause {},
}

/// Query messages
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum QueryMsg {
    GetCurrentRoot {},
    GetRootHistory {
        start_after: Option<u64>,
        limit: Option<u32>,
    },
    VerifyProof {
        leaf: Vec<u8>,
        proof: Vec<Vec<u8>>,
        index: u64,
    },
    CountLeaves {},
    GetAdmin {},
    GetConfig {},
}

/// Merkle root entry
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct MerkleRoot {
    pub root: [u8; 32],
    pub height: u32,
    pub leaf_count: u64,
    pub generated_at: u64,
    pub block_height: u64,
}

/// Config response
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct ConfigResponse {
    pub admin: String,
    pub paused: bool,
    pub current_root: Option<[u8; 32]>,
}

/// Migrate message
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct MigrateMsg {
    pub new_version: String,
}

