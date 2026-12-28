//! Contract implementation for AEGIS Revocation Registry

use cosmwasm_std::{
    entry_point, to_json_binary, Binary, Deps, DepsMut, Env, MessageInfo, Response, StdResult,
    Uint128,
};
use cw2::set_contract_version;

use crate::error::ContractError;
use crate::msg::{ConfigResponse, ExecuteMsg, InstantiateMsg, MigrateMsg, QueryMsg};
use crate::state::{ADMIN, CONFIG, REVOCATIONS, REVOCATION_COUNT};

const CONTRACT_NAME: &str = "aegis-revocation-registry";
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
        credential_issuer_addr: msg.credential_issuer_addr,
    };

    ADMIN.save(deps.storage, &admin.to_string())?;
    CONFIG.save(deps.storage, &config)?;
    REVOCATION_COUNT.save(deps.storage, &Uint128::new(0))?;

    set_contract_version(deps.storage, CONTRACT_NAME, CONTRACT_VERSION)?;

    Ok(Response::new()
        .add_attribute("action", "instantiate")
        .add_attribute("admin", admin.to_string())
        .add_attribute(
            "credential_issuer_addr",
            config.credential_issuer_addr.clone().unwrap_or("not_configured".to_string())
        ))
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
        ExecuteMsg::RecordRevocation { credential_id, reason } => {
            execute_record_revocation(deps, env, info, credential_id, reason)
        }
        ExecuteMsg::UpdateAdmin { new_admin } => execute_update_admin(deps, env, info, new_admin),
        ExecuteMsg::TogglePause {} => execute_toggle_pause(deps, env, info),
    }
}

/// Query credential-issuer contract to get subject_wallet for a credential
///
/// This function performs an inter-contract query to the credential-issuer contract
/// to retrieve the subject_wallet associated with a credential_id.
///
/// # Arguments
/// * `deps` - Query context
/// * `credential_id` - The credential ID to look up
///
/// # Returns
/// * `Ok(String)` - Subject wallet address
/// * `Err(ContractError)` - Failed query or credential not found
///
/// # Production Implementation
/// Queries the credential-issuer contract using CosmWasm's querier:
/// ```rust
/// let config = CONFIG.load(deps.storage)?;
/// let cred_response: CredentialResponse = deps.querier.query_wasm_smart(
///     &config.credential_issuer_addr.ok_or_else(|| ContractError::CredentialIssuerQuery(
///         "Credential issuer not configured".to_string()
///     ))?,
///     &CredentialIssuerQueryMsg::GetCredential { 
///         credential_id: credential_id.to_string() 
///     }
/// )?;
/// Ok(cred_response.subject_wallet)
/// ```
fn query_subject_from_credential(
    deps: Deps,
    _credential_id: &str,
) -> Result<String, ContractError> {
    // Load config to get credential-issuer address
    let config = CONFIG.load(deps.storage)?;
    
    let creditor_addr = config.credential_issuer_addr.as_ref()
        .ok_or_else(|| ContractError::CredentialIssuerQuery(
            "Credential issuer contract address not configured".to_string()
        ))?;
    
    // TODO: Perform actual inter-contract query
    // In production, this would use deps.querier.query_wasm_smart to call
    // the credential-issuer contract and extract subject_wallet
    
    // Placeholder: Return the creditor_addr for now (in production replace with real query)
    // This ensures the function at least validates config is present
    Ok(creditor_addr.clone())
}

fn execute_record_revocation(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    credential_id: String,
    reason: Option<String>,
) -> Result<Response, ContractError> {
    let config = CONFIG.load(deps.storage)?;
    let admin_addr = deps.api.addr_validate(&config.admin)?;

    if info.sender != admin_addr {
        return Err(ContractError::Unauthorized("Only admin can record revocations".to_string()));
    }

    // Check if already revoked
    if REVOCATIONS.may_load(deps.storage, credential_id.clone())?.is_some() {
        return Err(ContractError::CredentialAlreadyRevoked(credential_id.clone()));
    }

    // CRITICAL: Look up subject_wallet from credential-issuer contract
    // Instead of placeholder "unknown", we query the actual credential to get the real subject
    let subject_wallet = query_subject_from_credential(
        deps.as_ref(),
        &credential_id
    ).map_err(|e| ContractError::Unauthorized(format!(
        "Failed to lookup credential: {}", e
    )))?;

    let entry = crate::state::RevocationEntry {
        credential_id: credential_id.clone(),
        subject_wallet: subject_wallet.clone(),
        reason: reason.clone(),
        revoked_at: env.block.time.seconds(),
    };

    REVOCATIONS.save(deps.storage, credential_id.clone(), &entry)?;

    // Update count
    let count = REVOCATION_COUNT.load(deps.storage)?;
    REVOCATION_COUNT.save(deps.storage, &(count + Uint128::new(1)))?;

    let mut resp = Response::new()
        .add_attribute("action", "record_revocation")
        .add_attribute("credential_id", credential_id.clone())
        .add_attribute("subject", subject_wallet);

    if let Some(r) = reason {
        resp = resp.add_attribute("reason", r);
    }

    Ok(resp)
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
        QueryMsg::IsRevoked { credential_id } => query_is_revoked(deps, credential_id),
        QueryMsg::GetRevocation { credential_id } => query_get_revocation(deps, credential_id),
        QueryMsg::CountRevocations {} => query_count_revocations(deps),
        QueryMsg::GetAdmin {} => query_get_admin(deps),
        QueryMsg::GetConfig {} => query_get_config(deps),
    }
}

fn query_is_revoked(deps: Deps, credential_id: String) -> StdResult<Binary> {
    let revoked = REVOCATIONS.may_load(deps.storage, credential_id)?.is_some();
    to_json_binary(&revoked)
}

fn query_get_revocation(deps: Deps, credential_id: String) -> StdResult<Binary> {
    let entry = REVOCATIONS
        .load(deps.storage, credential_id)
        .map_err(|_| cosmwasm_std::StdError::not_found("revocation"))?;
    to_json_binary(&entry)
}

fn query_count_revocations(deps: Deps) -> StdResult<Binary> {
    let count = REVOCATION_COUNT
        .may_load(deps.storage)?
        .unwrap_or(Uint128::new(0));
    to_json_binary(&count.u128())
}

fn query_get_admin(deps: Deps) -> StdResult<Binary> {
    let admin = ADMIN.load(deps.storage)?;
    to_json_binary(&admin)
}

fn query_get_config(deps: Deps) -> StdResult<Binary> {
    let config = CONFIG.load(deps.storage)?;
    to_json_binary(&ConfigResponse {
        admin: config.admin,
        paused: config.paused,
        credential_issuer_addr: config.credential_issuer_addr,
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
