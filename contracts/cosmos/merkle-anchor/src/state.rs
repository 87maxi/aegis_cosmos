//! State management for merkle anchor

use cosmwasm_std::Uint128;
use cw_storage_plus::{Item, Map};
use serde::{Deserialize, Serialize};

/// Merkle root entry
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct MerkleRoot {
    pub root: [u8; 32],
    pub height: u32,
    pub leaf_count: u64,
    pub generated_at: u64,
    pub block_height: u64,
}

/// Global configuration
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Config {
    pub admin: String,
    pub paused: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            admin: "admin".to_string(),
            paused: false,
        }
    }
}

/// Key mappings
pub const CURRENT_ROOT: Item<MerkleRoot> = Item::new("current_root");
pub const ROOT_HISTORY: Map<u64, MerkleRoot> = Map::new("root_history");
pub const LEAVES: Map<u64, [u8; 32]> = Map::new("leaves");
pub const ADMIN: Item<String> = Item::new("admin");
pub const CONFIG: Item<Config> = Item::new("config");
pub const NEXT_LEAF_INDEX: Item<u64> = Item::new("next_leaf_index");
pub const LEAF_COUNT: Item<Uint128> = Item::new("leaf_count");
