//! Contract implementation for AEGIS Identity Registry

use cosmwasm_std::{
    entry_point, to_json_binary, Binary, Deps, DepsMut, Env, MessageInfo, Response, StdResult,
};
use cw2::set_contract_version;

use crate::error::ContractError;
use crate::msg::{ExecuteMsg, IdentityResponse, InstantiateMsg, QueryMsg, MigrateMsg, IdentityStatus, VerificationLevel};
use crate::state::{IdentityProfile, ADMIN, IDENTITIES};

const CONTRACT_NAME: &str = "aegis-identity-registry";
const CONTRACT_VERSION: &str = "0.1.0";

#[entry_point]
pub fn instantiate(
    deps: DepsMut,
    _env: Env,
    _info: MessageInfo,
    msg: InstantiateMsg,
) -> Result<Response, ContractError> {
    let admin = deps.api.addr_validate(&msg.admin)?;
    ADMIN.save(deps.storage, &admin.to_string())?;
    set_contract_version(deps.storage, CONTRACT_NAME, CONTRACT_VERSION)?;
    Ok(Response::new()
        .add_attribute("action", "instantiate")
        .add_attribute("admin", admin.to_string()))
}

#[entry_point]
pub fn execute(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    msg: ExecuteMsg,
) -> Result<Response, ContractError> {
    match msg {
        ExecuteMsg::RegisterIdentity {
            did,
            wallet,
            verification_level,
            metadata_hash: _,
        } => execute_register_identity(deps, info, did, wallet, verification_level),
        ExecuteMsg::UpdateVerificationLevel { wallet: _, new_level: _ } => Err(ContractError::Unauthorized(
            "Not implemented in simplified version".to_string()
        )),
        ExecuteMsg::SuspendIdentity { wallet: _, reason: _ } => Err(ContractError::Unauthorized(
            "Not implemented in simplified version".to_string()
        )),
        ExecuteMsg::ReactivateIdentity { wallet: _ } => Err(ContractError::Unauthorized(
            "Not implemented in simplified version".to_string()
        )),
        ExecuteMsg::RevokeIdentity { wallet: _, reason: _ } => Err(ContractError::Unauthorized(
            "Not implemented in simplified version".to_string()
        )),
        ExecuteMsg::UpdateMetadataHash { wallet: _, metadata_hash: _ } => Err(ContractError::Unauthorized(
            "Not implemented in simplified version".to_string()
        )),
        ExecuteMsg::TransferAdmin { new_admin: _ } => Err(ContractError::Unauthorized(
            "Not implemented in simplified version".to_string()
        )),
        ExecuteMsg::TogglePause {} => Err(ContractError::Unauthorized(
            "Not implemented in simplified version".to_string()
        )),
        ExecuteMsg::UpdateAdmin { new_admin: _ } => Err(ContractError::Unauthorized(
            "Not implemented in simplified version".to_string()
        )),
        ExecuteMsg::UpdateMaxMetadataHashSize { max_size: _ } => Err(ContractError::Unauthorized(
            "Not implemented in simplified version".to_string()
        )),
    }
}

fn execute_register_identity(
    deps: DepsMut,
    info: MessageInfo,
    did: String,
    wallet: String,
    verification_level: VerificationLevel,
) -> Result<Response, ContractError> {
    let admin_addr = deps.api.addr_validate(&ADMIN.load(deps.storage)?)?;
    if info.sender != admin_addr {
        return Err(ContractError::Unauthorized("Only admin can register identities".to_string()));
    }

    let profile = IdentityProfile {
        did: did.clone(),
        wallet: wallet.clone(),
        verification_level: u8::from(verification_level),
        created_at: 0,
        updated_at: 0,
        status: IdentityStatus::Active as u8,
    };
    IDENTITIES.save(deps.storage, wallet.clone(), &profile)?;

    Ok(Response::new()
        .add_attribute("action", "register_identity")
        .add_attribute("did", did)
        .add_attribute("wallet", wallet))
}

#[entry_point]
pub fn query(deps: Deps, _env: Env, msg: QueryMsg) -> StdResult<Binary> {
    match msg {
        QueryMsg::GetIdentity { wallet } => query_get_identity(deps, wallet),
        QueryMsg::ResolveDid { did: _ } => to_json_binary(&None::<String>),
        QueryMsg::ListIdentities { start_after: _, limit: _ } => to_json_binary(&Vec::<IdentityResponse>::new()),
        QueryMsg::CountIdentities {} => to_json_binary(&cosmwasm_std::Uint128::from(0u64)),
        QueryMsg::GetAdmin {} => {
            let admin = ADMIN.load(deps.storage)?;
            to_json_binary(&admin)
        }
        QueryMsg::GetConfig {} => to_json_binary(&serde_json::to_value(serde_json::json!({})).map_err(|e| cosmwasm_std::StdError::generic_err(e.to_string()))?),
        QueryMsg::GetVerificationCounts {} => to_json_binary(&Vec::<(String, u64)>::new()),
        QueryMsg::GetStatusCounts {} => to_json_binary(&Vec::<(String, u64)>::new()),
    }
}

fn query_get_identity(deps: Deps, wallet: String) -> StdResult<Binary> {
    let profile = IDENTITIES
        .load(deps.storage, wallet)
        .map_err(|_| cosmwasm_std::StdError::not_found("identity"))?;

    to_json_binary(&IdentityResponse {
        did: profile.did,
        wallet: profile.wallet,
        verification_level: match profile.verification_level {
            0 => VerificationLevel::None,
            1 => VerificationLevel::Basic,
            2 => VerificationLevel::Enhanced,
            3 => VerificationLevel::Institutional,
            _ => VerificationLevel::None,
        },
        created_at: profile.created_at,
        updated_at: profile.updated_at,
        metadata_hash: None,
        status: match profile.status {
            0 => IdentityStatus::Active,
            1 => IdentityStatus::Suspended,
            2 => IdentityStatus::Revoked,
            _ => IdentityStatus::Active,
        },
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
    use cosmwasm_std::{testing::mock_dependencies, Addr};

    #[test]
    fn test_instantiate() {
        let mut deps = mock_dependencies();
        let msg = InstantiateMsg {
            admin: "admin1".to_string(),
            max_metadata_hash_size: 32,
        };

        let info = MessageInfo {
            sender: Addr::unchecked("creator"),
            funds: vec![],
        };

        let env = Env {
            block: cosmwasm_std::BlockInfo {
                chain_id: "testing".to_string(),
                height: 1,
                time: cosmwasm_std::Timestamp::from_seconds(1),
            },
            contract: cosmwasm_std::ContractInfo {
                address: Addr::unchecked("contract"),
            },
            transaction: None,
        };

        let result = instantiate(deps.as_mut(), env, info, msg);
        assert!(result.is_ok());
    }
}
