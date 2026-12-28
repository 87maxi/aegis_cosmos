//! Contract implementation for AEGIS Credential Issuer

use cosmwasm_std::{
    entry_point, to_json_binary, Binary, Deps, DepsMut, Env, MessageInfo, Response, StdResult,
    Uint128,
};
use cw2::set_contract_version;

use crate::error::ContractError;
use crate::msg::{
    ConfigResponse, CredentialCountsResponse, CredentialResponse, CredentialStatus,
    ExecuteMsg, InstantiateMsg, IssuerResponse, MigrateMsg, QueryMsg, VerificationLevel,
};
use crate::state::{
    ACTIVE_COUNT, CREDENTIALS, CREDENTIALS_BY_SUBJECT, Config, EXPIRED_COUNT, ISSUER,
    NEXT_CREDENTIAL_ID, REVOKED_COUNT, CONFIG,
    level_to_u8, status_to_u8, u8_to_level, u8_to_status,
};

const CONTRACT_NAME: &str = "aegis-credential-issuer";
const CONTRACT_VERSION: &str = "0.1.0";

#[entry_point]
pub fn instantiate(
    deps: DepsMut,
    _env: Env,
    _info: MessageInfo,
    msg: InstantiateMsg,
) -> Result<Response, ContractError> {
    let issuer = deps.api.addr_validate(&msg.issuer_name)?;
    
    let config = Config {
        issuer: issuer.to_string(),
        issuer_name: msg.issuer_name,
        verification_url: msg.verification_url,
        default_expiration_days: msg.default_expiration_days,
        paused: false,
    };

    ISSUER.save(deps.storage, &issuer.to_string())?;
    CONFIG.save(deps.storage, &config)?;
    NEXT_CREDENTIAL_ID.save(deps.storage, &1)?;
    ACTIVE_COUNT.save(deps.storage, &Uint128::new(0))?;
    REVOKED_COUNT.save(deps.storage, &Uint128::new(0))?;
    EXPIRED_COUNT.save(deps.storage, &Uint128::new(0))?;

    set_contract_version(deps.storage, CONTRACT_NAME, CONTRACT_VERSION)?;

    Ok(Response::new()
        .add_attribute("action", "instantiate")
        .add_attribute("issuer", config.issuer))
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
        ExecuteMsg::IssueCredential {
            subject_wallet,
            verification_level,
            jurisdiction_hash,
            sanctions_list_hash,
            expiration_days,
        } => execute_issue_credential(
            deps,
            env,
            info,
            subject_wallet.clone(),
            verification_level,
            jurisdiction_hash.clone(),
            sanctions_list_hash.clone(),
            expiration_days,
        ),
        ExecuteMsg::RevokeCredential { credential_id, reason } => {
            execute_revoke_credential(deps, env, info, credential_id.clone(), reason)
        }
        ExecuteMsg::UpdateIssuer {
            issuer_name,
            verification_url,
            default_expiration_days,
        } => execute_update_issuer(deps, env, info, issuer_name, verification_url, default_expiration_days),
        ExecuteMsg::TogglePause {} => execute_toggle_pause(deps, info),
        ExecuteMsg::TransferIssuer { new_issuer } => execute_transfer_issuer(deps, env, info, new_issuer),
    }
}

fn execute_issue_credential(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    subject_wallet: String,
    verification_level: VerificationLevel,
    jurisdiction_hash: Option<Binary>,
    sanctions_list_hash: Binary,
    expiration_days: Option<u64>,
) -> Result<Response, ContractError> {
    let config = CONFIG.load(deps.storage)?;
    let issuer_addr = deps.api.addr_validate(&config.issuer)?;

    if info.sender != issuer_addr {
        return Err(ContractError::Unauthorized(
            "Only issuer can issue credentials".to_string(),
        ));
    }

    let now = env.block.time.seconds();
    let expiration = expiration_days.map(|days| now + (days * 24 * 60 * 60));
    
    // Generate unique credential ID
    let next_id = NEXT_CREDENTIAL_ID.load(deps.storage)?;
    let credential_id = format!("aegis-cred-{:012}", next_id);

    // Check if credential already exists
    if CREDENTIALS.may_load(deps.storage, credential_id.clone())?.is_some() {
        return Err(ContractError::CredentialAlreadyIssued(credential_id.clone()));
    }

    // Create credential
    let credential = crate::state::Credential {
        id: credential_id.clone(),
        subject_wallet: subject_wallet.clone(),
        verification_level: level_to_u8(verification_level),
        jurisdiction_hash,
        sanctions_list_hash,
        issuance_date: now,
        expiration_date: expiration,
        status: status_to_u8(CredentialStatus::Active),
        revoked_at: None,
        revoke_reason: None,
    };

    // Save credential
    CREDENTIALS.save(deps.storage, credential_id.clone(), &credential)?;

    // Add to subject index
    let mut subject_credentials = CREDENTIALS_BY_SUBJECT
        .load(deps.storage, subject_wallet.clone())
        .unwrap_or_default();
    subject_credentials.push(credential_id.clone());
    CREDENTIALS_BY_SUBJECT.save(deps.storage, subject_wallet.clone(), &subject_credentials)?;

    // Update counts
    let active_count = ACTIVE_COUNT.load(deps.storage)?;
    ACTIVE_COUNT.save(deps.storage, &(active_count + Uint128::new(1)))?;

    // Update next ID
    NEXT_CREDENTIAL_ID.save(deps.storage, &(next_id + 1))?;

    Ok(Response::new()
        .add_attribute("action", "issue_credential")
        .add_attribute("credential_id", credential_id)
        .add_attribute("subject", subject_wallet.clone())
        .add_attribute("verification_level", format!("{:?}", verification_level))
        .add_attribute("expiration_days", expiration.map(|e| (e - now) / 86400).unwrap_or(0).to_string()))
}

fn execute_revoke_credential(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    credential_id: String,
    reason: Option<String>,
) -> Result<Response, ContractError> {
    let config = CONFIG.load(deps.storage)?;
    let issuer_addr = deps.api.addr_validate(&config.issuer)?;

    if info.sender != issuer_addr {
        return Err(ContractError::Unauthorized(
            "Only issuer can revoke credentials".to_string(),
        ));
    }

    let mut credential = CREDENTIALS
        .load(deps.storage, credential_id.clone())
        .map_err(|_| ContractError::CredentialNotFound(credential_id.clone()))?;

    if credential.status == status_to_u8(CredentialStatus::Revoked) {
        return Err(ContractError::CredentialAlreadyRevoked(credential_id.clone()));
    }

    if credential.status == status_to_u8(CredentialStatus::Expired) {
        return Err(ContractError::CredentialAlreadyRevoked(credential_id));
    }

    let now = env.block.time.seconds();
    credential.status = status_to_u8(CredentialStatus::Revoked);
    credential.revoked_at = Some(now);
    credential.revoke_reason = reason.clone();

    CREDENTIALS.save(deps.storage, credential_id.clone(), &credential)?;

    // Update counts
    let active_count = ACTIVE_COUNT.load(deps.storage)?;
    ACTIVE_COUNT.save(deps.storage, &(active_count - Uint128::new(1)))?;

    let revoked_count = REVOKED_COUNT.load(deps.storage)?;
    REVOKED_COUNT.save(deps.storage, &(revoked_count + Uint128::new(1)))?;

    let mut resp = Response::new()
        .add_attribute("action", "revoke_credential")
        .add_attribute("credential_id", credential_id.clone());

    if let Some(ref r) = reason {
        resp = resp.add_attribute("reason", r.clone());
    }

    Ok(resp)
}

fn execute_update_issuer(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    issuer_name: Option<String>,
    verification_url: Option<String>,
    default_expiration_days: Option<u64>,
) -> Result<Response, ContractError> {
    let config = CONFIG.load(deps.storage)?;
    let issuer_addr = deps.api.addr_validate(&config.issuer)?;

    if info.sender != issuer_addr {
        return Err(ContractError::Unauthorized(
            "Only issuer can update issuer config".to_string(),
        ));
    }

    let mut config = config;

    if let Some(name) = issuer_name {
        config.issuer_name = name;
    }
    if let Some(url) = verification_url {
        config.verification_url = url;
    }
    if let Some(days) = default_expiration_days {
        config.default_expiration_days = days;
    }

    CONFIG.save(deps.storage, &config)?;

    Ok(Response::new()
        .add_attribute("action", "update_issuer")
        .add_attribute("issuer_name", config.issuer_name))
}

fn execute_toggle_pause(
    deps: DepsMut,
    info: MessageInfo,
) -> Result<Response, ContractError> {
    let config = CONFIG.load(deps.storage)?;
    let issuer_addr = deps.api.addr_validate(&config.issuer)?;

    if info.sender != issuer_addr {
        return Err(ContractError::Unauthorized(
            "Only issuer can toggle pause".to_string(),
        ));
    }

    let mut config = config;
    config.paused = !config.paused;
    CONFIG.save(deps.storage, &config)?;

    Ok(Response::new()
        .add_attribute("action", "toggle_pause")
        .add_attribute("paused", config.paused.to_string()))
}

fn execute_transfer_issuer(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    new_issuer: String,
) -> Result<Response, ContractError> {
    let config = CONFIG.load(deps.storage)?;
    let issuer_addr = deps.api.addr_validate(&config.issuer)?;

    if info.sender != issuer_addr {
        return Err(ContractError::Unauthorized(
            "Only current issuer can transfer issuer role".to_string(),
        ));
    }

    let new_issuer_addr = deps.api.addr_validate(&new_issuer)?;

    let mut config = config;
    config.issuer = new_issuer_addr.to_string();
    CONFIG.save(deps.storage, &config)?;

    ISSUER.save(deps.storage, &new_issuer)?;

    Ok(Response::new()
        .add_attribute("action", "transfer_issuer")
        .add_attribute("old_issuer", info.sender.to_string())
        .add_attribute("new_issuer", new_issuer))
}

#[entry_point]
pub fn query(deps: Deps, _env: Env, msg: QueryMsg) -> StdResult<Binary> {
    match msg {
        QueryMsg::GetCredential { credential_id } => query_get_credential(deps, credential_id),
        QueryMsg::GetCredentialsBySubject {
            subject_wallet,
            start_after,
            limit,
        } => query_get_credentials_by_subject(deps, subject_wallet, start_after, limit),
        QueryMsg::IsCredentialRevoked { credential_id } => {
            query_is_credential_revoked(deps, credential_id)
        }
        QueryMsg::CountCredentials {} => query_count_credentials(deps),
        QueryMsg::CountCredentialsByStatus {} => query_count_credentials_by_status(deps),
        QueryMsg::GetIssuer {} => query_get_issuer(deps),
        QueryMsg::GetConfig {} => query_get_config(deps),
    }
}

fn query_get_credential(deps: Deps, credential_id: String) -> StdResult<Binary> {
    let credential = CREDENTIALS
        .load(deps.storage, credential_id)
        .map_err(|_| cosmwasm_std::StdError::not_found("credential"))?;

    to_json_binary(&CredentialResponse {
        id: credential.id,
        subject_wallet: credential.subject_wallet,
        verification_level: u8_to_level(credential.verification_level),
        jurisdiction_hash: credential.jurisdiction_hash,
        sanctions_list_hash: credential.sanctions_list_hash,
        issuance_date: credential.issuance_date,
        expiration_date: credential.expiration_date,
        status: u8_to_status(credential.status),
        revoked_at: credential.revoked_at,
        revoke_reason: credential.revoke_reason,
    })
}

fn query_get_credentials_by_subject(
    deps: Deps,
    subject_wallet: String,
    start_after: Option<String>,
    limit: Option<u32>,
) -> StdResult<Binary> {
    let ids = CREDENTIALS_BY_SUBJECT
        .may_load(deps.storage, subject_wallet)?
        .unwrap_or_default();

    let credentials: StdResult<Vec<CredentialResponse>> = ids
        .iter()
        .skip_while(|id| start_after.as_ref().is_some_and(|s| *id <= s))
        .take(limit.unwrap_or(20) as usize)
        .map(|id| {
            let cred = CREDENTIALS.load(deps.storage, id.clone())?;
            Ok(CredentialResponse {
                id: cred.id,
                subject_wallet: cred.subject_wallet,
                verification_level: u8_to_level(cred.verification_level),
                jurisdiction_hash: cred.jurisdiction_hash,
                sanctions_list_hash: cred.sanctions_list_hash,
                issuance_date: cred.issuance_date,
                expiration_date: cred.expiration_date,
                status: u8_to_status(cred.status),
                revoked_at: cred.revoked_at,
                revoke_reason: cred.revoke_reason,
            })
        })
        .collect();

    to_json_binary(&credentials?)
}

fn query_is_credential_revoked(deps: Deps, credential_id: String) -> StdResult<Binary> {
    let credential = CREDENTIALS
        .may_load(deps.storage, credential_id)?
        .map(|c| c.status == status_to_u8(CredentialStatus::Revoked))
        .unwrap_or(false);

    to_json_binary(&credential)
}

fn query_count_credentials(deps: Deps) -> StdResult<Binary> {
    let active = ACTIVE_COUNT.may_load(deps.storage)?.unwrap_or(Uint128::new(0));
    let revoked = REVOKED_COUNT.may_load(deps.storage)?.unwrap_or(Uint128::new(0));
    let expired = EXPIRED_COUNT.may_load(deps.storage)?.unwrap_or(Uint128::new(0));
    to_json_binary(&(active + revoked + expired))
}

fn query_count_credentials_by_status(deps: Deps) -> StdResult<Binary> {
    let active = ACTIVE_COUNT.may_load(deps.storage)?.unwrap_or(Uint128::new(0));
    let revoked = REVOKED_COUNT.may_load(deps.storage)?.unwrap_or(Uint128::new(0));
    let expired = EXPIRED_COUNT.may_load(deps.storage)?.unwrap_or(Uint128::new(0));

    to_json_binary(&CredentialCountsResponse {
        active: active.u128() as u64,
        revoked: revoked.u128() as u64,
        expired: expired.u128() as u64,
    })
}

fn query_get_issuer(deps: Deps) -> StdResult<Binary> {
    let _issuer = ISSUER.load(deps.storage)?;
    let config = CONFIG.load(deps.storage)?;

    to_json_binary(&IssuerResponse {
        name: config.issuer_name,
        verification_url: config.verification_url,
    })
}

fn query_get_config(deps: Deps) -> StdResult<Binary> {
    let config = CONFIG.load(deps.storage)?;

    to_json_binary(&ConfigResponse {
        issuer: config.issuer,
        issuer_name: config.issuer_name,
        verification_url: config.verification_url,
        default_expiration_days: config.default_expiration_days,
        paused: config.paused,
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
            issuer_name: "issuer1".to_string(),
            verification_url: "https://aegis.network".to_string(),
            default_expiration_days: 365,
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
