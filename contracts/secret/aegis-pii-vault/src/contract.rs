# # AEGIS PII Vault (Secret Network)
//!
//! Contrato Secret Network para almacenamiento seguro de PII en TEE
//!
//! Este contrato implementa un vault encriptado para datos PII (Personally Identifiable Information)
//! que se procesan exclusivamente dentro del Trusted Execution Environment (TEE) de Secret Network.

#![deny(missing_docs)]
#![deny(clippy::all)]

use cosmwasm_std::{entry_point, to_json_binary, Binary, Deps, DepsMut, Env, MessageInfo, Response, StdResult};
use cw2::{get_contract_version, set_contract_version};

use crate::error::{ContractError, Result};
use crate::msg::{
    ExecuteMsg, InfoResponse, InstantiateMsg, QueryMsg,
};
use crate::state::{CONFIG, PII_VAULT, VaultEntry, EncryptionConfig};

// Version del contrato
const CONTRACT_NAME: &str = "aegis-pii-vault";
const CONTRACT_VERSION: &str = "0.1.0";

#[entry_point]
pub fn instantiate(
    deps: DepsMut,
    _env: Env,
    _info: MessageInfo,
    msg: InstantiateMsg,
) -> Result<Response, ContractError> {
    let admin = deps.api.addr_validate(&msg.admin)?;

    let config = EncryptionConfig {
        admin: admin.clone(),
        encryption_algorithm: msg.encryption_algorithm,
        key_rotation_days: msg.key_rotation_days,
        max_entries: msg.max_entries,
        auto_cleanup_days: msg.auto_cleanup_days,
    };

    CONFIG.save(deps.storage, &config)?;

    set_contract_version(deps.storage, CONTRACT_NAME, CONTRACT_VERSION)?;

    Ok(Response::new()
        .add_attribute("action", "instantiate")
        .add_attribute("admin", msg.admin)
        .add_attribute("encryption_algorithm", msg.encryption_algorithm))
}

#[entry_point]
pub fn execute(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    msg: ExecuteMsg,
) -> Result<Response, ContractError> {
    match msg {
        ExecuteMsg::StorePII { user_id, data_type, encrypted_data, metadata } => {
            execute_store_pii(deps, env, info.sender, user_id, data_type, encrypted_data, metadata)
        }
        ExecuteMsg::RetrievePII { user_id, data_type } => {
            execute_retrieve_pii(deps, env, info.sender, user_id, data_type)
        }
        ExecuteMsg::UpdatePII { user_id, data_type, encrypted_data } => {
            execute_update_pii(deps, env, info.sender, user_id, data_type, encrypted_data)
        }
        ExecuteMsg::RevokePII { user_id } => {
            execute_revoke_pii(deps, env, info.sender, user_id)
        }
        ExecuteMsg::DeletePII { user_id } => {
            execute_delete_pii(deps, env, info.sender, user_id)
        }
        ExecuteMsg::RotateKey => {
            execute_rotate_key(deps, env, info)
        }
        ExecuteMsg::UpdateConfig { new_config } => {
            execute_update_config(deps, env, info, new_config)
        }
    }
}

/// Store PII data (only within TEE)
fn execute_store_pii(
    deps: DepsMut,
    env: Env,
    _sender: cosmwasm_std::Addr,
    user_id: String,
    data_type: String,
    encrypted_data: Binary,
    metadata: Option<String>,
) -> Result<Response, ContractError> {
    // Check if PII can be stored (requires TEE verification)
    // This is a placeholder - actual TEE verification would happen here
    
    let config = CONFIG.load(deps.storage)?;
    
    // Check storage limit
    let current_count = PII_VAULT.keys_raw(deps.storage, None, None, cosmwasm_std::Order::Ascending).count();
    if current_count >= config.max_entries as usize {
        return Err(ContractError::StorageFull);
    }

    let entry = VaultEntry {
        user_id: user_id.clone(),
        data_type: data_type.clone(),
        encrypted_data,
        created_at: env.block.time.seconds(),
        updated_at: env.block.time.seconds(),
        status: EntryStatus::Active,
        metadata,
        version: 1,
    };

    PII_VAULT.save(deps.storage, &format!("{}:{}", user_id, data_type), &entry)?;

    Ok(Response::new()
        .add_attribute("action", "store_pii")
        .add_attribute("user_id", user_id)
        .add_attribute("data_type", data_type)
        .add_attribute("timestamp", env.block.time.seconds().to_string()))
}

/// Retrieve PII data (only within TEE)
fn execute_retrieve_pii(
    deps: DepsMut,
    _env: Env,
    _sender: cosmwasm_std::Addr,
    user_id: String,
    data_type: String,
) -> Result<Response, ContractError> {
    // Check access permissions (requires TEE verification)
    
    let key = format!("{}:{}", user_id, data_type);
    let entry = PII_VAULT
        .load(deps.storage, &key)
        .map_err(|_| ContractError::PIINotFound(key))?;

    // Verify entry is active
    if entry.status != EntryStatus::Active {
        return Err(ContractError::PIIRevoked);
    }

    Ok(Response::new()
        .add_attribute("action", "retrieve_pii")
        .add_attribute("user_id", user_id)
        .add_attribute("data_type", data_type))
}

/// Update PII data
fn execute_update_pii(
    deps: DepsMut,
    env: Env,
    _sender: cosmwasm_std::Addr,
    user_id: String,
    data_type: String,
    encrypted_data: Binary,
) -> Result<Response, ContractError> {
    let key = format!("{}:{}", user_id, data_type);
    let mut entry = PII_VAULT
        .load(deps.storage, &key)
        .map_err(|_| ContractError::PIINotFound(key))?;

    entry.encrypted_data = encrypted_data;
    entry.updated_at = env.block.time.seconds();
    entry.version += 1;

    PII_VAULT.save(deps.storage, &key, &entry)?;

    Ok(Response::new()
        .add_attribute("action", "update_pii")
        .add_attribute("user_id", user_id)
        .add_attribute("data_type", data_type)
        .add_attribute("version", entry.version.to_string()))
}

/// Revoke PII access
fn execute_revoke_pii(
    deps: DepsMut,
    env: Env,
    _sender: cosmwasm_std::Addr,
    user_id: String,
) -> Result<Response, ContractError> {
    let mut entries_to_revoke = Vec::new();
    
    // Find all entries for this user
    for (key, entry) in PII_VAULT.range(deps.storage, None, None, cosmwasm_std::Order::Ascending) {
        let entry = entry?;
        if entry.user_id == user_id {
            entries_to_revoke.push(key);
        }
    }

    for key in entries_to_revoke {
        let mut entry = PII_VAULT.load(deps.storage, &key)?;
        entry.status = EntryStatus::Revoked;
        entry.revoked_at = Some(env.block.time.seconds());
        PII_VAULT.save(deps.storage, &key, &entry)?;
    }

    Ok(Response::new()
        .add_attribute("action", "revoke_pii")
        .add_attribute("user_id", user_id)
        .add_attribute("revoked_count", entries_to_revoke.len().to_string()))
}

/// Delete PII data (admin only)
fn execute_delete_pii(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    user_id: String,
) -> Result<Response, ContractError> {
    let config = CONFIG.load(deps.storage)?;
    
    // Only admin can delete
    if info.sender != config.admin {
        return Err(ContractError::Unauthorized);
    }

    // Delete all entries for user
    let mut deleted_count = 0;
    
    for (key, entry) in PII_VAULT.range(deps.storage, None, None, cosmwasm_std::Order::Ascending) {
        let entry = entry?;
        if entry.user_id == user_id {
            PII_VAULT.remove(deps.storage, &key)?;
            deleted_count += 1;
        }
    }

    Ok(Response::new()
        .add_attribute("action", "delete_pii")
        .add_attribute("user_id", user_id)
        .add_attribute("deleted_count", deleted_count.to_string()))
}

/// Rotate encryption key
fn execute_rotate_key(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
) -> Result<Response, ContractError> {
    let mut config = CONFIG.load(deps.storage)?;
    
    // Only admin can rotate key
    if info.sender != config.admin {
        return Err(ContractError::Unauthorized);
    }

    config.last_key_rotation = env.block.time.seconds();
    config.save(deps.storage)?;

    // In a real implementation, all encrypted data would be re-encrypted with the new key
    
    Ok(Response::new()
        .add_attribute("action", "rotate_key")
        .add_attribute("timestamp", env.block.time.seconds().to_string()))
}

/// Update configuration
fn execute_update_config(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    new_config: EncryptionConfig,
) -> Result<Response, ContractError> {
    let config = CONFIG.load(deps.storage)?;
    
    // Only admin can update config
    if info.sender != config.admin {
        return Err(ContractError::Unauthorized);
    }

    new_config.save(deps.storage)?;

    Ok(Response::new()
        .add_attribute("action", "update_config"))
}

#[entry_point]
pub fn query(deps: Deps, _env: Env, msg: QueryMsg) -> StdResult<Binary> {
    match msg {
        QueryMsg::GetPII { user_id, data_type } => {
            query_get_pii(deps, user_id, data_type)
        }
        QueryMsg::GetPIIHistory { user_id } => {
            query_get_pii_history(deps, user_id)
        }
        QueryMsg::VaultStats {} => {
            query_vault_stats(deps)
        }
        QueryMsg::Config {} => {
            query_config(deps)
        }
    }
}

/// Query PII data
fn query_get_pii(
    deps: Deps,
    user_id: String,
    data_type: String,
) -> Result<Binary, ContractError> {
    let key = format!("{}:{}", user_id, data_type);
    let entry = PII_VAULT
        .may_load(deps.storage, &key)?
        .ok_or(ContractError::PIINotFound(key))?;

    to_json_binary(&PIIResponse {
        exists: true,
        entry: Some(entry),
    })
}

/// Query PII history for a user
fn query_get_pii_history(
    deps: Deps,
    user_id: String,
) -> Result<Binary, ContractError> {
    let mut entries = Vec::new();
    
    for (key, entry) in PII_VAULT.range(deps.storage, None, None, cosmwasm_std::Order::Ascending) {
        let entry = entry?;
        if entry.user_id == user_id {
            entries.push(entry);
        }
    }

    to_json_binary(&PIIHistoryResponse {
        user_id,
        entries,
        total_count: entries.len() as u64,
    })
}

/// Query vault statistics
fn query_vault_stats(
    deps: Deps,
) -> Result<Binary, ContractError> {
    let mut stats = VaultStats::default();
    
    for (_, entry) in PII_VAULT.range(deps.storage, None, None, cosmwasm_std::Order::Ascending) {
        let entry = entry?;
        match entry.status {
            EntryStatus::Active => stats.active_count += 1,
            EntryStatus::Revoked => stats.revoked_count += 1,
        }
        stats.total_count += 1;
        
        // Categorize by data type
        match entry.data_type.as_str() {
            "kyc" => stats.kyc_count += 1,
            "aml" => stats.aml_count += 1,
            "document" => stats.document_count += 1,
            "biometric" => stats.biometric_count += 1,
            _ => stats.other_count += 1,
        }
    }

    to_json_binary(&stats)
}

/// Query configuration
fn query_config(
    deps: Deps,
) -> Result<Binary, ContractError> {
    let config = CONFIG.load(deps.storage)?;
    to_json_binary(&config)
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmwasm_std::testing::mock_dependencies;

    #[test]
    fn test_instantiate() {
        let mut deps = mock_dependencies();
        let msg = InstantiateMsg {
            admin: "admin".to_string(),
            encryption_algorithm: "AES-256-GCM".to_string(),
            key_rotation_days: 90,
            max_entries: 1000,
            auto_cleanup_days: 365,
        };

        let env = cosmwasm_std::Env {
            chain_id: cosmwasm_std::ChainId::from_string("testing").unwrap(),
            block: cosmwasm_std::BlockInfo {
                height: 1,
                time: cosmwasm_std::Timestamp::from_seconds(1),
                index: 0,
            },
            contract: cosmwasm_std::Addr::unchecked("contract"),
        };

        let info = MessageInfo {
            sender: cosmwasm_std::Addr::unchecked("creator"),
            funds: vec![],
        };

        let result = instantiate(deps.as_mut(), env, info, msg);
        assert!(result.is_ok());
    }
}
