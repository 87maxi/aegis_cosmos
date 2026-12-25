//! # PII Vault Contract for AEGIS
//!
//! Secret Network contract for storing and managing encrypted Personally Identifiable Information
//! using TEE-based encryption

use cosmwasm_std::{
    entry_point, to_json_binary, Binary, Deps, DepsMut, Env, MessageInfo, Response, StdResult,
};
use cw2::set_contract_version;

#[path = "error.rs"]
mod error;
#[path = "msg.rs"]
mod msg;
#[path = "state.rs"]
mod state;

pub use crate::error::{ContractError, Result};

const CONTRACT_NAME: &str = "aegis-pii-vault";
const CONTRACT_VERSION: &str = "0.1.0";

/// Entry point for instantiating the contract
#[entry_point]
pub fn instantiate(
    deps: DepsMut,
    _env: Env,
    _info: MessageInfo,
    msg: msg::InstantiateMsg,
) -> Result<Response> {
    // Set admin from message or use default
    let admin = deps.api.addr_validate(&msg.admin)?;

    // Save config
    state::CONFIG.save(deps.storage, &state::Config { admin })?;

    // Set contract version
    set_contract_version(deps.storage, CONTRACT_NAME, CONTRACT_VERSION)?;

    Ok(Response::new()
        .add_attribute("action", "instantiate")
        .add_attribute("admin", msg.admin))
}

/// Execute handler
#[entry_point]
pub fn execute(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    msg: msg::ExecuteMsg,
) -> Result<Response> {
    match msg {
        msg::ExecuteMsg::StorePii {
            user_id,
            pii_type,
            encrypted_data,
        } => execute_store_pii(deps, env, info, user_id, pii_type, encrypted_data),
        msg::ExecuteMsg::GetPii { user_id, pii_type } => {
            execute_get_pii(deps, env, info, user_id, pii_type)
        }
        msg::ExecuteMsg::DeletePii { user_id, pii_type } => {
            execute_delete_pii(deps, env, info, user_id, pii_type)
        }
        msg::ExecuteMsg::UpdateAdmin { new_admin } => {
            execute_update_admin(deps, env, info, new_admin)
        }
    }
}

fn execute_store_pii(
    deps: DepsMut,
    _env: Env,
    _info: MessageInfo,
    user_id: String,
    pii_type: String,
    encrypted_data: Binary,
) -> Result<Response> {
    // Validate input
    if user_id.is_empty() {
        return Err(ContractError::InvalidInput(
            "User ID cannot be empty".to_string(),
        ));
    }

    // Store encrypted PII in secret storage using helper function
    let pii_key = state::pii_key(&pii_type, &user_id);
    state::PII_DATA.save(deps.storage, pii_key, &encrypted_data)?;

    Ok(Response::new()
        .add_attribute("action", "store_pii")
        .add_attribute("user_id", &user_id)
        .add_attribute("pii_type", &pii_type)
        .add_attribute("status", "stored"))
}

fn execute_get_pii(
    deps: DepsMut,
    _env: Env,
    _info: MessageInfo,
    user_id: String,
    pii_type: String,
) -> Result<Response> {
    let pii_key = state::pii_key(&pii_type, &user_id);

    match state::PII_DATA.load(deps.storage, pii_key)? {
        encrypted_data => Ok(Response::new()
            .add_attribute("action", "get_pii")
            .add_attribute("user_id", &user_id)
            .add_attribute("pii_type", &pii_type)
            .add_attribute("status", "found")
            .add_attribute("encrypted_data", hex::encode(&encrypted_data))),
    }
}

fn execute_delete_pii(
    deps: DepsMut,
    _env: Env,
    _info: MessageInfo,
    user_id: String,
    pii_type: String,
) -> Result<Response> {
    let pii_key = state::pii_key(&pii_type, &user_id);

    state::PII_DATA.remove(deps.storage, pii_key);

    Ok(Response::new()
        .add_attribute("action", "delete_pii")
        .add_attribute("user_id", &user_id)
        .add_attribute("pii_type", &pii_type)
        .add_attribute("status", "deleted"))
}

fn execute_update_admin(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    new_admin: String,
) -> Result<Response> {
    let config = state::CONFIG.load(deps.storage)?;

    if info.sender != config.admin {
        return Err(ContractError::Unauthorized);
    }

    let new_admin_addr = deps.api.addr_validate(&new_admin)?;
    state::CONFIG.save(
        deps.storage,
        &state::Config {
            admin: new_admin_addr,
        },
    )?;

    Ok(Response::new()
        .add_attribute("action", "update_admin")
        .add_attribute("new_admin", new_admin))
}

/// Query handler
#[entry_point]
pub fn query(deps: Deps, env: Env, msg: msg::QueryMsg) -> StdResult<Binary> {
    match msg {
        msg::QueryMsg::GetPii { user_id, pii_type } => query_get_pii(deps, env, user_id, pii_type),
        msg::QueryMsg::Config {} => query_config(deps),
        msg::QueryMsg::ListPii { user_id } => query_list_pii(deps, user_id),
    }
}

fn query_get_pii(deps: Deps, _env: Env, user_id: String, pii_type: String) -> StdResult<Binary> {
    let pii_key = format!("pii:{}:{}", pii_type, user_id);
    let encrypted_data = state::PII_DATA.may_load(deps.storage, pii_key)?;

    to_json_binary(&msg::PiiResponse {
        exists: encrypted_data.is_some(),
        encrypted_data: encrypted_data.map(|d| hex::encode(&d)),
    })
}

fn query_config(deps: Deps) -> StdResult<Binary> {
    let config = state::CONFIG.load(deps.storage)?;
    to_json_binary(&msg::ConfigResponse {
        admin: config.admin.to_string(),
    })
}

fn query_list_pii(_deps: Deps, user_id: String) -> StdResult<Binary> {
    // PII types listing requires Map prefix iteration which is complex
    // For now return empty list - this will be enhanced with Secret Network's encrypted queries
    to_json_binary(&msg::PiiListResponse {
        user_id,
        pii_types: vec![],
    })
}
