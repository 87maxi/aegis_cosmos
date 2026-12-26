//! # Contract implementation para AEGIS Nullifier Registry

use cosmwasm_std::{
    entry_point, to_json_binary, Binary, Deps, DepsMut, Env, MessageInfo, Response, StdResult,
};
use cw2::set_contract_version;

use crate::error::ContractError;
use crate::msg::{CountResponse, InfoResponse, InstantiateMsg, NullifierExistsResponse, QueryMsg};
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
    };

    CONFIG.save(deps.storage, &config)?;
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
    msg: crate::msg::ExecuteMsg,
) -> Result<Response, ContractError> {
    match msg {
        crate::msg::ExecuteMsg::RegisterNullifier {
            nullifier,
            algorithm_version,
            metadata,
        } => execute_register_nullifier(deps, env, info, nullifier, algorithm_version, metadata),
        crate::msg::ExecuteMsg::VerifyNullifier { nullifier } => {
            execute_verify_nullifier(deps, env, info, nullifier)
        }
        crate::msg::ExecuteMsg::RemoveNullifier { nullifier } => {
            execute_remove_nullifier(deps, env, info, nullifier)
        }
    }
}

/// Execute register nullifier
fn execute_register_nullifier(
    deps: DepsMut,
    env: Env,
    _info: MessageInfo,
    nullifier: String,
    algorithm_version: String,
    metadata: Option<String>,
) -> Result<Response, ContractError> {
    // Validate nullifier format (32 bytes hex)
    if nullifier.len() != 64 {
        return Err(ContractError::InvalidNullifier(
            "Nullifier must be 64 hex characters (32 bytes)".to_string(),
        ));
    }

    // Check storage limit
    let config = CONFIG.load(deps.storage)?;
    if let Some(max) = config.max_nullifiers {
        let count = NULLIFIERS
            .keys_raw(deps.storage, None, None, cosmwasm_std::Order::Ascending)
            .count() as u64;
        if count >= max {
            return Err(ContractError::StorageFull);
        }
    }

    // Check if nullifier already exists
    if NULLIFIERS.has(deps.storage, nullifier.clone()) {
        return Err(ContractError::NullifierAlreadyRegistered(nullifier.clone()));
    }

    let entry = crate::state::NullifierEntry {
        nullifier: nullifier.clone(),
        algorithm_version,
        registered_at: env.block.time.seconds(),
        metadata,
    };

    NULLIFIERS.save(deps.storage, nullifier.clone(), &entry)?;

    Ok(Response::new()
        .add_attribute("action", "register_nullifier")
        .add_attribute("nullifier", nullifier)
        .add_attribute("registered_at", env.block.time.seconds().to_string()))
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

/// Query handler
#[entry_point]
pub fn query(deps: Deps, _env: Env, msg: QueryMsg) -> StdResult<Binary> {
    match msg {
        QueryMsg::NullifierExists { nullifier } => query_nullifier_exists(deps, nullifier),
        QueryMsg::Count {} => query_count(deps),
        QueryMsg::Info {} => query_info(deps),
    }
}

fn query_nullifier_exists(deps: Deps, nullifier: String) -> StdResult<Binary> {
    let entry = NULLIFIERS.may_load(deps.storage, nullifier)?;

    let response = if let Some(e) = entry {
        NullifierExistsResponse {
            exists: true,
            registered_at: Some(e.registered_at),
            algorithm_version: Some(e.algorithm_version),
        }
    } else {
        NullifierExistsResponse {
            exists: false,
            registered_at: None,
            algorithm_version: None,
        }
    };

    to_json_binary(&response)
}

fn query_count(deps: Deps) -> StdResult<Binary> {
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

fn query_info(deps: Deps) -> StdResult<Binary> {
    let config = CONFIG.load(deps.storage)?;
    let count = NULLIFIERS
        .keys_raw(deps.storage, None, None, cosmwasm_std::Order::Ascending)
        .count() as u64;

    let info = InfoResponse {
        admin: config.admin.to_string(),
        total_nullifiers: count,
        max_nullifiers: config.max_nullifiers,
    };
    to_json_binary(&info)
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
