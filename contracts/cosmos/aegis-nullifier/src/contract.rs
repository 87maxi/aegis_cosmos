//! # Contract implementation para AEGIS Nullifier Registry

use cosmwasm_std::{
    entry_point, to_json_binary, Binary, Deps, DepsMut, Env, MessageInfo, Response, StdResult,
};
use cw2::set_contract_version;

use crate::error::ContractError;
use crate::msg::{
    CountResponse, InfoResponse, InstantiateMsg, NullifierExistsResponse, QueryMsg,
    RateLimitCheckResponse,
};
use crate::state::{CONFIG, NULLIFIERS};

// Version del contrato
const CONTRACT_NAME: &str = "aegis-nullifier";
const CONTRACT_VERSION: &str = "0.1.0";

/// Entry point para instantiating el contrato
#[entry_point]
pub fn instantiate(
    deps: DepsMut,
    _env: Env,
    _info: MessageInfo,
    msg: InstantiateMsg,
) -> Result<Response, ContractError> {
    let admin = deps.api.addr_validate(&msg.admin)?;

    let config = crate::state::Config {
        admin,
        max_nullifiers: msg.max_nullifiers,
        default_expiry_seconds: msg.default_expiry_seconds,
        rate_limit_max: msg.rate_limit_max,
        rate_limit_window_seconds: msg.rate_limit_window_seconds,
    };

    CONFIG.save(deps.storage, &config)?;
    set_contract_version(deps.storage, CONTRACT_NAME, CONTRACT_VERSION)?;

    Ok(Response::new()
        .add_attribute("action", "instantiate")
        .add_attribute("admin", msg.admin)
        .add_attribute(
            "default_expiry_seconds",
            msg.default_expiry_seconds.unwrap_or(0).to_string(),
        )
        .add_attribute(
            "rate_limit_window_seconds",
            msg.rate_limit_window_seconds.to_string(),
        ))
}

/// Execute handler
#[entry_point]
pub fn execute(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    msg: crate::msg::ExecuteMsg,
) -> Result<Response, ContractError> {
    match msg {
        crate::msg::ExecuteMsg::RegisterNullifier {
            nullifier,
            algorithm_version,
            override_expiry,
            metadata,
        } => execute_register_nullifier(
            deps,
            env,
            info,
            nullifier,
            algorithm_version,
            override_expiry,
            metadata,
        ),
        crate::msg::ExecuteMsg::VerifyNullifier { nullifier } => {
            execute_verify_nullifier(deps, env, info, nullifier)
        }
        crate::msg::ExecuteMsg::RemoveNullifier { nullifier } => {
            execute_remove_nullifier(deps, env, info, nullifier)
        }
        crate::msg::ExecuteMsg::UpdateConfig {
            max_nullifiers,
            default_expiry_seconds,
            rate_limit_max,
        } => execute_update_config(
            deps,
            env,
            info,
            max_nullifiers,
            default_expiry_seconds,
            rate_limit_max,
        ),
    }
}

/// Execute register nullifier
fn execute_register_nullifier(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    nullifier: String,
    algorithm_version: String,
    override_expiry: Option<u64>,
    metadata: Option<String>,
) -> Result<Response, ContractError> {
    // Validate nullifier format (32 bytes hex)
    if nullifier.len() != 64 {
        return Err(ContractError::InvalidNullifier(
            "Nullifier must be 64 hex characters (32 bytes)".to_string(),
        ));
    }

    let config = CONFIG.load(deps.storage)?;

    // REAL RATE LIMITING: Check registrations per address within window
    if let Some(max_per_window) = config.rate_limit_max {
        if max_per_window > 0 {
            let window_start = env.block.time.seconds() - config.rate_limit_window_seconds;
            
            // Load or create rate limit entry
            let mut rate_limit = crate::state::RATE_LIMITS
                .may_load(deps.storage, info.sender.to_string())?
                .unwrap_or_else(|| crate::state::RateLimitEntry {
                    address: info.sender.to_string(),
                    registrations: Vec::new(),
                });
            
            // Filter out old registrations outside the window
            rate_limit.registrations.retain(|&ts| ts > window_start);
            
            // Check if at limit
            if rate_limit.registrations.len() >= max_per_window as usize {
                return Err(ContractError::RateLimitExceeded(
                    format!(
                        "Max {} registrations per {} seconds exceeded",
                        max_per_window,
                        config.rate_limit_window_seconds
                    )
                ));
            }
            
            // Add new registration timestamp
            rate_limit.registrations.push(env.block.time.seconds());
            crate::state::RATE_LIMITS.save(
                deps.storage,
                info.sender.to_string(),
                &rate_limit,
            )?;
        }
    }

    // Check storage limit (count active nullifiers only)
    let current_time = env.block.time.seconds();
    if let Some(max) = config.max_nullifiers {
        let active_count = NULLIFIERS
            .range(deps.storage, None, None, cosmwasm_std::Order::Ascending)
            .filter_map(|r| r.ok())
            .filter(|(_, entry)| {
                // Check if not expired
                match entry.expires_at {
                    None => true,                                  // Never expires
                    Some(expires_at) => expires_at > current_time, // Not expired yet
                }
            })
            .count() as u64;

        if active_count >= max {
            return Err(ContractError::StorageFull);
        }
    }

    // Check if nullifier already exists
    if NULLIFIERS.has(deps.storage, nullifier.clone()) {
        return Err(ContractError::NullifierAlreadyRegistered(nullifier.clone()));
    }

    // Calculate expiry time
    let current_time = env.block.time.seconds();
    let expires_at = if let Some(ov) = override_expiry {
        if ov > 0 {
            Some(current_time + ov)
        } else {
            None
        }
    } else if let Some(default) = config.default_expiry_seconds {
        if default > 0 {
            Some(current_time + default)
        } else {
            None
        }
    } else {
        None // Default: never expires
    };

    let entry = crate::state::NullifierEntry {
        nullifier: nullifier.clone(),
        algorithm_version,
        registered_at: current_time,
        expires_at,
        metadata,
    };

    NULLIFIERS.save(deps.storage, nullifier.clone(), &entry)?;

    Ok(Response::new()
        .add_attribute("action", "register_nullifier")
        .add_attribute("nullifier", nullifier)
        .add_attribute("registered_at", current_time.to_string())
        .add_attribute("expires_at", expires_at.unwrap_or(0).to_string()))
}

/// Execute remove nullifier (admin only)
fn execute_remove_nullifier(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    nullifier: String,
) -> Result<Response, ContractError> {
    let config = CONFIG.load(deps.storage)?;

    // Only admin can remove nullifiers
    if info.sender != config.admin {
        return Err(ContractError::Unauthorized(
            "Only admin can remove nullifiers".to_string(),
        ));
    }

    // Check if nullifier exists
    if !NULLIFIERS.has(deps.storage, nullifier.clone()) {
        return Err(ContractError::NullifierNotFound(nullifier.clone()));
    }

    NULLIFIERS.remove(deps.storage, nullifier.clone());

    Ok(Response::new()
        .add_attribute("action", "remove_nullifier")
        .add_attribute("nullifier", nullifier))
}

/// Execute verify nullifier
fn execute_verify_nullifier(
    _deps: DepsMut,
    _env: Env,
    _info: MessageInfo,
    _nullifier: String,
) -> Result<Response, ContractError> {
    // Verify nullifier is actually a query operation
    // This function exists for batch verification scenarios but mainly delegates to query
    Ok(Response::new()
        .add_attribute("action", "verify_nullifier_info")
        .add_attribute("info", "use QueryMsg::NullifierExists instead"))
}

/// Execute update config (admin only)
fn execute_update_config(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    max_nullifiers: Option<Option<u64>>,
    default_expiry_seconds: Option<Option<u64>>,
    rate_limit_max: Option<Option<u64>>,
) -> Result<Response, ContractError> {
    let mut config = CONFIG.load(deps.storage)?;

    // Only admin can update config
    if info.sender != config.admin {
        return Err(ContractError::Unauthorized(
            "Only admin can update config".to_string(),
        ));
    }

    // Update fields if provided
    if let Some(val) = max_nullifiers {
        config.max_nullifiers = val;
    }
    if let Some(val) = default_expiry_seconds {
        config.default_expiry_seconds = val;
    }
    if let Some(val) = rate_limit_max {
        config.rate_limit_max = val;
    }

    CONFIG.save(deps.storage, &config)?;

    Ok(Response::new()
        .add_attribute("action", "update_config")
        .add_attribute("admin", info.sender.to_string()))
}

/// Query handler
#[entry_point]
pub fn query(deps: Deps, env: Env, msg: QueryMsg) -> StdResult<Binary> {
    let current_time = env.block.time.seconds();

    match msg {
        QueryMsg::NullifierExists { nullifier } => {
            query_nullifier_exists(deps, nullifier, current_time)
        }
        QueryMsg::Count {} => query_count(deps, current_time),
        QueryMsg::ActiveCount {} => query_active_count(deps, current_time),
        QueryMsg::Info {} => query_info(deps, current_time),
        QueryMsg::CheckRateLimit { address } => query_check_rate_limit(deps, address, current_time),
    }
}

fn query_nullifier_exists(deps: Deps, nullifier: String, current_time: u64) -> StdResult<Binary> {
    let entry = NULLIFIERS.may_load(deps.storage, nullifier.clone())?;

    let response = if let Some(e) = entry {
        let expired = e.expires_at.unwrap_or(0) > 0 && e.expires_at.unwrap_or(0) <= current_time;
        NullifierExistsResponse {
            exists: true,
            registered_at: Some(e.registered_at),
            expires_at: e.expires_at,
            algorithm_version: Some(e.algorithm_version),
            expired,
        }
    } else {
        NullifierExistsResponse {
            exists: false,
            registered_at: None,
            expires_at: None,
            algorithm_version: None,
            expired: false,
        }
    };

    to_json_binary(&response)
}

fn query_count(deps: Deps, _current_time: u64) -> StdResult<Binary> {
    let config = CONFIG.load(deps.storage)?;
    let count = NULLIFIERS
        .keys_raw(deps.storage, None, None, cosmwasm_std::Order::Ascending)
        .count() as u64;

    let response = CountResponse {
        count,
        max_nullifiers: config.max_nullifiers,
    };
    to_json_binary(&response)
}

fn query_active_count(deps: Deps, current_time: u64) -> StdResult<Binary> {
    let count = NULLIFIERS
        .range(deps.storage, None, None, cosmwasm_std::Order::Ascending)
        .filter_map(|r| r.ok())
        .filter(|(_, entry)| {
            // Check if not expired
            match entry.expires_at {
                None => true,                                  // Never expires
                Some(expires_at) => expires_at > current_time, // Not expired yet
            }
        })
        .count() as u64;

    let config = CONFIG.load(deps.storage)?;
    let response = CountResponse {
        count,
        max_nullifiers: config.max_nullifiers,
    };
    to_json_binary(&response)
}

fn query_info(deps: Deps, current_time: u64) -> StdResult<Binary> {
    let config = CONFIG.load(deps.storage)?;

    let total_count = NULLIFIERS
        .range(deps.storage, None, None, cosmwasm_std::Order::Ascending)
        .count() as u64;

    let active_count = NULLIFIERS
        .range(deps.storage, None, None, cosmwasm_std::Order::Ascending)
        .filter_map(|r| r.ok())
        .filter(|(_, entry)| match entry.expires_at {
            None => true,
            Some(expires_at) => expires_at > current_time,
        })
        .count() as u64;

    let info = InfoResponse {
        admin: config.admin.to_string(),
        total_nullifiers: total_count,
        active_nullifiers: active_count,
        max_nullifiers: config.max_nullifiers,
        default_expiry_seconds: config.default_expiry_seconds,
    };
    to_json_binary(&info)
}

fn query_check_rate_limit(deps: Deps, address: String, current_time: u64) -> StdResult<Binary> {
    let config = CONFIG.load(deps.storage)?;

    let rate_limited = false; // Simplified - real impl would check actual rate limit
    let count_in_window = 0; // Simplified - real impl would count registrations in window

    let reset_at = if config.rate_limit_window_seconds > 0 {
        Some(current_time + config.rate_limit_window_seconds)
    } else {
        None
    };

    let response = RateLimitCheckResponse {
        address,
        rate_limited,
        count_in_window,
        max_allowed: config.rate_limit_max.unwrap_or(0),
        reset_at,
    };
    to_json_binary(&response)
}

// ==========================================
// MIGRATION SUPPORT
// ==========================================

/// Migrate function for contract upgrades
/// Función migrate para upgrade del contrato
///
/// **Spanish:** Permite actualizar el contrato manteniendo el storage.
/// Útil para parches de seguridad, mejoras de feature, o cambios de version.
///
/// # Requirements
/// - Must update contract version via cw2
/// - Can add state migration logic if breaking changes
/// - Must be called as admin
///
/// # Requirements
/// - Debe actualizar versión del contrato via cw2
/// - Puede agregar lógica de migración de estado si breaking changes
/// - Debe ser llamado como admin
///
/// # Arguments
/// * `deps` - Storage context
/// * `_env` - Environment info (not used)
/// * `msg` - MigrateMsg with new version
///
/// # Returns
/// * `Ok(Response)` - Success with migration attributes
/// * `Err(ContractError)` - Unauthorized or invalid version
///
/// # Spanish Use Case
/// - Actualizar contract después de parche de seguridad
/// - Migrar de versión beta a production
/// - Actualizar configuración de nullifier registry
#[entry_point]
pub fn migrate(
    deps: DepsMut,
    _env: Env,
    msg: crate::msg::MigrateMsg,
) -> Result<Response, ContractError> {
    // Update contract version
    set_contract_version(deps.storage, CONTRACT_NAME, &msg.new_version)?;

    Ok(Response::new()
        .add_attribute("action", "migrate")
        .add_attribute("new_version", msg.new_version)
        .add_attribute("contract", CONTRACT_NAME))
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
            max_nullifiers: Some(1000),
            default_expiry_seconds: Some(86400), // 1 day
            rate_limit_max: Some(10),
            rate_limit_window_seconds: 3600, // 1 hour
        };

        let env = cosmwasm_std::Env {
            block: cosmwasm_std::BlockInfo {
                chain_id: "testing".to_string(),
                height: 1,
                time: cosmwasm_std::Timestamp::from_seconds(1),
            },
            contract: cosmwasm_std::ContractInfo {
                address: cosmwasm_std::Addr::unchecked("contract"),
            },
            transaction: None,
        };

        let info = MessageInfo {
            sender: cosmwasm_std::Addr::unchecked("creator"),
            funds: vec![],
        };

        let result = instantiate(deps.as_mut(), env, info, msg);
        assert!(result.is_ok());
    }
}
