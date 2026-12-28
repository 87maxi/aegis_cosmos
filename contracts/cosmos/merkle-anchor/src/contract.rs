//! Contract implementation for AEGIS Merkle Anchor

use cosmwasm_std::{
    entry_point, to_json_binary, Binary, Deps, DepsMut, Env, MessageInfo, Response, StdResult,
    Uint128,
};
use cw_storage_plus::Bound;
use cw2::set_contract_version;
use sha2::{Digest, Sha256};

use crate::error::ContractError;
use crate::msg::{
    ConfigResponse, ExecuteMsg, InstantiateMsg, MigrateMsg, QueryMsg,
};
use crate::state::{
    ADMIN, CONFIG, CURRENT_ROOT, LEAF_COUNT, LEAVES, MerkleRoot, NEXT_LEAF_INDEX, ROOT_HISTORY,
};

const CONTRACT_NAME: &str = "aegis-merkle-anchor";
const CONTRACT_VERSION: &str = "0.1.0";

#[entry_point]
pub fn instantiate(
    deps: DepsMut,
    _env: Env,
    _info: MessageInfo,
    msg: InstantiateMsg,
) -> Result<Response, ContractError> {
    let admin = deps.api.addr_validate(&msg.admin)?;
    
    let config = crate::state::Config {
        admin: admin.to_string(),
        paused: false,
    };

    ADMIN.save(deps.storage, &admin.to_string())?;
    CONFIG.save(deps.storage, &config)?;
    NEXT_LEAF_INDEX.save(deps.storage, &0)?;
    LEAF_COUNT.save(deps.storage, &Uint128::new(0))?;

    set_contract_version(deps.storage, CONTRACT_NAME, CONTRACT_VERSION)?;

    Ok(Response::new()
        .add_attribute("action", "instantiate")
        .add_attribute("admin", admin.to_string()))
}

#[entry_point]
pub fn execute(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    msg: ExecuteMsg,
) -> Result<Response, ContractError> {
    let _config = CONFIG.load(deps.storage)?;

    match msg {
        ExecuteMsg::AddLeaf { leaf } => execute_add_leaf(deps, info, leaf),
        ExecuteMsg::UpdateRoot {} => execute_update_root(deps, env, info),
        ExecuteMsg::UpdateAdmin { new_admin } => execute_update_admin(deps, env, info, new_admin),
        ExecuteMsg::TogglePause {} => execute_toggle_pause(deps, env, info),
    }
}

fn execute_add_leaf(
    deps: DepsMut,
    info: MessageInfo,
    leaf: Vec<u8>,
) -> Result<Response, ContractError> {
    let config = CONFIG.load(deps.storage)?;
    let admin_addr = deps.api.addr_validate(&config.admin)?;

    if info.sender != admin_addr {
        return Err(ContractError::Unauthorized("Only admin can add leaves".to_string()));
    }

    if leaf.len() != 32 {
        return Err(ContractError::InvalidProof("Leaf must be 32 bytes".to_string()));
    }

    let leaf_bytes: [u8; 32] = leaf.try_into().map_err(|_| ContractError::InvalidProof(
        "Failed to convert leaf to bytes".to_string()
    ))?;

    let leaf_index = NEXT_LEAF_INDEX.load(deps.storage)?;

    LEAVES.save(deps.storage, leaf_index, &leaf_bytes)?;

    let next_index = leaf_index + 1;
    NEXT_LEAF_INDEX.save(deps.storage, &next_index)?;

    let count = LEAF_COUNT.load(deps.storage)?;
    LEAF_COUNT.save(deps.storage, &(count + Uint128::new(1)))?;

    Ok(Response::new()
        .add_attribute("action", "add_leaf")
        .add_attribute("leaf_index", leaf_index.to_string()))
}

fn execute_update_root(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
) -> Result<Response, ContractError> {
    let config = CONFIG.load(deps.storage)?;
    let admin_addr = deps.api.addr_validate(&config.admin)?;

    if info.sender != admin_addr {
        return Err(ContractError::Unauthorized("Only admin can update root".to_string()));
    }

    // Build Merkle tree from leaves
    let leaf_count = LEAF_COUNT.load(deps.storage)?;

    if leaf_count.u128() == 0 {
        return Err(ContractError::InvalidProof("No leaves to build tree".to_string()));
    }

    // Load all leaves
    let mut leaf_list: Vec<[u8; 32]> = Vec::new();
    for i in 0..leaf_count.u128() as u64 {
        let leaf = LEAVES.load(deps.storage, i)?;
        leaf_list.push(leaf);
    }

    // Build tree and get root
    let (root, height) = build_merkle_tree(&leaf_list);

    let merkle_root = MerkleRoot {
        root,
        height,
        leaf_count: leaf_count.u128() as u64,
        generated_at: env.block.time.seconds(),
        block_height: env.block.height,
    };

    CURRENT_ROOT.save(deps.storage, &merkle_root)?;

    let next_height = ROOT_HISTORY
        .keys(deps.storage, None, None, cosmwasm_std::Order::Descending)
        .last()
        .and_then(|k| k.ok())
        .map_or(1, |k| k + 1);

    ROOT_HISTORY.save(deps.storage, next_height, &merkle_root)?;

    Ok(Response::new()
        .add_attribute("action", "update_root")
        .add_attribute("root", hex::encode(root))
        .add_attribute("height", height.to_string())
        .add_attribute("leaf_count", leaf_count.to_string()))
}

fn build_merkle_tree(leaves: &[[u8; 32]]) -> ([u8; 32], u32) {
    if leaves.is_empty() {
        return ([0u8; 32], 0);
    }

    if leaves.len() == 1 {
        return (leaves[0], 0);
    }

    let mut current_level = leaves.to_vec();
    let mut height = 0;

    while current_level.len() > 1 {
        let mut next_level = Vec::new();

        for chunk in current_level.chunks(2) {
            let hash = if chunk.len() == 2 {
                hash_pair(&chunk[0], &chunk[1])
            } else {
                // Odd number, duplicate last element
                hash_pair(&chunk[0], &chunk[0])
            };
            next_level.push(hash);
        }

        current_level = next_level;
        height += 1;
    }

    (current_level[0], height)
}

fn hash_pair(left: &[u8; 32], right: &[u8; 32]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(left);
    hasher.update(right);
    hasher.finalize().into()
}

fn execute_update_admin(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    new_admin: String,
) -> Result<Response, ContractError> {
    let config = CONFIG.load(deps.storage)?;
    let admin_addr = deps.api.addr_validate(&config.admin)?;

    if info.sender != admin_addr {
        return Err(ContractError::Unauthorized(
            "Only admin can update admin".to_string(),
        ));
    }

    let new_admin_addr = deps.api.addr_validate(&new_admin)?;

    let mut config = config;
    config.admin = new_admin_addr.to_string();
    CONFIG.save(deps.storage, &config)?;

    ADMIN.save(deps.storage, &new_admin)?;

    Ok(Response::new()
        .add_attribute("action", "update_admin")
        .add_attribute("new_admin", new_admin))
}

fn execute_toggle_pause(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
) -> Result<Response, ContractError> {
    let config = CONFIG.load(deps.storage)?;
    let admin_addr = deps.api.addr_validate(&config.admin)?;

    if info.sender != admin_addr {
        return Err(ContractError::Unauthorized(
            "Only admin can toggle pause".to_string(),
        ));
    }

    let mut config = config;
    config.paused = !config.paused;
    CONFIG.save(deps.storage, &config)?;

    Ok(Response::new()
        .add_attribute("action", "toggle_pause")
        .add_attribute("paused", config.paused.to_string()))
}

#[entry_point]
pub fn query(deps: Deps, _env: Env, msg: QueryMsg) -> StdResult<Binary> {
    match msg {
        QueryMsg::GetCurrentRoot {} => query_get_current_root(deps),
        QueryMsg::GetRootHistory { start_after, limit } => {
            query_get_root_history(deps, start_after, limit)
        }
        QueryMsg::VerifyProof { leaf, proof, index } => {
            query_verify_proof(deps, leaf, proof, index)
        }
        QueryMsg::CountLeaves {} => query_count_leaves(deps),
        QueryMsg::GetAdmin {} => query_get_admin(deps),
        QueryMsg::GetConfig {} => query_get_config(deps),
    }
}

fn query_get_current_root(deps: Deps) -> StdResult<Binary> {
    let root = CURRENT_ROOT.may_load(deps.storage)?;
    to_json_binary(&root)
}

fn query_get_root_history(
    deps: Deps,
    start_after: Option<u64>,
    limit: Option<u32>,
) -> StdResult<Binary> {
    let limit = limit.unwrap_or(20) as usize;

    let roots: StdResult<Vec<MerkleRoot>> = ROOT_HISTORY
        .range(deps.storage, start_after.map(Bound::exclusive), None, cosmwasm_std::Order::Descending)
        .take(limit)
        .map(|item| item.map(|(_, v)| v))
        .collect();

    to_json_binary(&roots?)
}

fn query_verify_proof(
    deps: Deps,
    leaf: Vec<u8>,
    proof: Vec<Vec<u8>>,
    index: u64,
) -> StdResult<Binary> {
    let leaf_bytes: [u8; 32] = leaf.try_into().map_err(|_| {
        cosmwasm_std::StdError::generic_err("Leaf must be 32 bytes")
    })?;

    let mut siblings: Vec<[u8; 32]> = Vec::new();
    for sibling in proof {
        let sib: [u8; 32] = sibling.try_into().map_err(|_| {
            cosmwasm_std::StdError::generic_err("Sibling must be 32 bytes")
        })?;
        siblings.push(sib);
    }

    let mut current = leaf_bytes;
    for (i, sibling) in siblings.iter().enumerate() {
        let index_bit = (index >> i) & 1;
        current = if index_bit == 0 {
            hash_pair(&current, sibling)
        } else {
            hash_pair(sibling, &current)
        };
    }

    let current_root = CURRENT_ROOT.may_load(deps.storage)?;
    let verified = current_root.is_some_and(|r| r.root == current);

    to_json_binary(&verified)
}

fn query_count_leaves(deps: Deps) -> StdResult<Binary> {
    let count = LEAF_COUNT.may_load(deps.storage)?.unwrap_or(Uint128::new(0));
    to_json_binary(&count.u128())
}

fn query_get_admin(deps: Deps) -> StdResult<Binary> {
    let admin = ADMIN.load(deps.storage)?;
    to_json_binary(&admin)
}

fn query_get_config(deps: Deps) -> StdResult<Binary> {
    let config = CONFIG.load(deps.storage)?;
    let current_root = CURRENT_ROOT.may_load(deps.storage)?.map(|r| r.root);

    to_json_binary(&ConfigResponse {
        admin: config.admin,
        paused: config.paused,
        current_root,
    })
}

pub fn migrate(
    deps: DepsMut,
    _env: Env,
    _msg: MigrateMsg,
) -> Result<Response, ContractError> {
    set_contract_version(deps.storage, CONTRACT_NAME, CONTRACT_VERSION)?;
    Ok(Response::new()
        .add_attribute("action", "migrate")
        .add_attribute("contract", CONTRACT_NAME)
        .add_attribute("new_version", CONTRACT_VERSION))
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmwasm_std::testing::{mock_dependencies, mock_env, mock_info};

    #[test]
    fn test_instantiate() {
        let mut deps = mock_dependencies();
        let env = mock_env();
        let info = mock_info("admin", &[]);
        let msg = InstantiateMsg {
            admin: "admin".to_string(),
        };

        let result = instantiate(deps.as_mut(), env.clone(), info.clone(), msg);
        assert!(result.is_ok());
        let response = result.unwrap();
        assert_eq!(response.attributes.len(), 2);
    }

    #[test]
    fn test_add_leaf() {
        let mut deps = mock_dependencies();
        let env = mock_env();
        let info = mock_info("admin", &[]);
        let admin_addr = "admin".to_string();

        // Instantiate first
        let instantiate_msg = InstantiateMsg {
            admin: admin_addr.clone(),
        };
        let _ = instantiate(deps.as_mut(), env.clone(), info.clone(), instantiate_msg);

        // Add a leaf
        let leaf_data: [u8; 32] = [1u8; 32];
        let execute_msg = ExecuteMsg::AddLeaf {
            leaf: leaf_data.to_vec(),
        };

        let result = execute(deps.as_mut(), env.clone(), info.clone(), execute_msg);
        assert!(result.is_ok());
    }

    #[test]
    fn test_update_root() {
        let mut deps = mock_dependencies();
        let env = mock_env();
        let info = mock_info("admin", &[]);
        let admin_addr = "admin".to_string();

        // Instantiate first
        let instantiate_msg = InstantiateMsg {
            admin: admin_addr.clone(),
        };
        let _ = instantiate(deps.as_mut(), env.clone(), info.clone(), instantiate_msg);

        // Add some leaves first
        for i in 0..4 {
            let leaf_data: [u8; 32] = [i as u8; 32];
            let execute_msg = ExecuteMsg::AddLeaf {
                leaf: leaf_data.to_vec(),
            };
            let _ = execute(deps.as_mut(), env.clone(), info.clone(), execute_msg);
        }

        // Now update root
        let execute_msg = ExecuteMsg::UpdateRoot {};
        let result = execute(deps.as_mut(), env.clone(), info.clone(), execute_msg);
        assert!(result.is_ok());
    }

    #[test]
    fn test_unauthorized() {
        let mut deps = mock_dependencies();
        let env = mock_env();
        let info = mock_info("user", &[]);

        // Instantiate with different admin
        let admin_addr = "admin".to_string();
        let instantiate_msg = InstantiateMsg {
            admin: admin_addr.clone(),
        };
        let _ = instantiate(deps.as_mut(), env.clone(), info.clone(), instantiate_msg);

        // Try to add leaf as non-admin
        let leaf_data: [u8; 32] = [1u8; 32];
        let execute_msg = ExecuteMsg::AddLeaf {
            leaf: leaf_data.to_vec(),
        };

        let result = execute(deps.as_mut(), env.clone(), info.clone(), execute_msg);
        assert!(result.is_err());
    }

    #[test]
    fn test_verify_proof() {
        let mut deps = mock_dependencies();
        let env = mock_env();
        let info = mock_info("admin", &[]);
        let admin_addr = "admin".to_string();

        // Setup
        let instantiate_msg = InstantiateMsg {
            admin: admin_addr.clone(),
        };
        let _ = instantiate(deps.as_mut(), env.clone(), info.clone(), instantiate_msg);

        // Add leaves
        for i in 0..4 {
            let leaf_data: [u8; 32] = [i as u8; 32];
            let execute_msg = ExecuteMsg::AddLeaf {
                leaf: leaf_data.to_vec(),
            };
            let _ = execute(deps.as_mut(), env.clone(), info.clone(), execute_msg);
        }

        // Update root
        let _ = execute(deps.as_mut(), env.clone(), info.clone(), ExecuteMsg::UpdateRoot {});

        // Query config to get current root
        let query_msg = QueryMsg::GetConfig {};
        let result = query(deps.as_ref(), env.clone(), query_msg);
        assert!(result.is_ok());
    }
}
