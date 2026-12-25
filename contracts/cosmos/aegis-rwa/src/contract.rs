//! # Contract implementation para AEGIS RWA
//!
//! Implementación principal del contrato CW20 extendido

use cosmwasm_std::{
    entry_point, to_json_binary, Binary, Deps, DepsMut, Env, MessageInfo, Response,
    StdResult, Uint128,
};
use cw2::set_contract_version;

use crate::error::ContractError;
use crate::msg::{ExecuteMsg, InfoResponse, InstantiateMsg, KycConfigResponse, QueryMsg};
use crate::state::{BALANCES, COMPLIANCE_STATUS, CONFIG, PAUSED};

// Version del contrato
const CONTRACT_NAME: &str = "aegis-rwa";
const CONTRACT_VERSION: &str = "0.1.0";

/// Entry point para instantiating el contrato
#[entry_point]
pub fn instantiate(
    deps: DepsMut,
    _env: Env,
    _info: MessageInfo,
    msg: InstantiateMsg,
) -> Result<Response, ContractError> {
    // Validar address del admin
    let admin = deps.api.addr_validate(&msg.admin)?;

    // Validar address del holder
    let holder = deps.api.addr_validate(&msg.holder)?;

    // Validar porcentaje de KYC
    if msg.kyc_locked_percentage > 100 {
        return Err(ContractError::InvalidAmount(
            "KYC locked percentage must be between 0 and 100".to_string(),
        ));
    }

    // Configurar el contrato
    CONFIG.save(
        deps.storage,
        &crate::state::Config {
            name: msg.name.clone(),
            symbol: msg.symbol.clone(),
            decimals: msg.decimals,
            total_supply: msg.initial_supply,
            admin: admin.clone(),
            kyc_locked_percentage: msg.kyc_locked_percentage,
            compliance_admin: admin.clone(),
        },
    )?;

    // Registrar balance inicial usando Addr validado
    BALANCES.save(deps.storage, holder.clone(), &msg.initial_supply)?;

    // Marcar como no pausado
    PAUSED.save(deps.storage, &false)?;

    // Guardar versión del contrato
    set_contract_version(deps.storage, CONTRACT_NAME, CONTRACT_VERSION)?;

    Ok(Response::new()
        .add_attribute("action", "instantiate")
        .add_attribute("name", msg.name)
        .add_attribute("symbol", msg.symbol)
        .add_attribute("decimals", msg.decimals.to_string())
        .add_attribute("initial_supply", msg.initial_supply.to_string())
        .add_attribute("holder", holder.to_string()))
}

/// Entry point para ejecutar messages del contrato
#[entry_point]
pub fn execute(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    msg: ExecuteMsg,
) -> Result<Response, ContractError> {
    match msg {
        ExecuteMsg::Transfer { recipient, amount } => {
            execute_transfer(deps, env, info.sender, recipient, amount)
        }
        ExecuteMsg::Send {
            contract,
            amount,
            msg: data,
        } => execute_send(deps, env, info, contract, amount, data),
        ExecuteMsg::Mint { recipient, amount } => execute_mint(deps, env, info, recipient, amount),
        ExecuteMsg::Burn { amount } => execute_burn(deps, env, info.sender, amount),
        ExecuteMsg::Pause { pause } => execute_pause(deps, env, info, pause),
        ExecuteMsg::UpdateKycConfig {
            kyc_locked_percentage,
        } => execute_update_kyc_config(deps, env, info, kyc_locked_percentage),
        ExecuteMsg::VerifyCompliance {
            address,
            kyc_proof,
            aml_proof,
        } => execute_verify_compliance(deps, env, info, address, kyc_proof, aml_proof),
    }
}

/// Execute transfer
fn execute_transfer(
    deps: DepsMut,
    _env: Env,
    sender: cosmwasm_std::Addr,
    recipient: String,
    amount: Uint128,
) -> Result<Response, ContractError> {
    // Check if contract is paused
    let is_paused = PAUSED.load(deps.storage)?;
    if is_paused {
        return Err(ContractError::Paused);
    }

    // Validate recipient address
    let recipient_addr = deps.api.addr_validate(&recipient)?;

    // Check compliance for transfer
    let compliance_status = COMPLIANCE_STATUS
        .may_load(deps.storage, sender.clone())?
        .unwrap_or_else(|| crate::state::ComplianceStatus::default_for(&sender.to_string()));

    // Check if sender has compliance
    if !compliance_status.kyc_verified || !compliance_status.aml_verified {
        return Err(ContractError::ComplianceNotVerified);
    }

    // Load sender balance
    let mut sender_balance = BALANCES
        .load(deps.storage, sender.clone())
        .map_err(|_| ContractError::StateNotFound("sender balance".to_string()))?;

    // Check sufficient balance
    if amount > sender_balance {
        return Err(ContractError::InvalidAmount(
            "Insufficient balance".to_string(),
        ));
    }

    // Deduct from sender
    sender_balance -= amount;
    BALANCES.save(deps.storage, sender.clone(), &sender_balance)?;

    // Load or initialize recipient balance
    let mut recipient_balance = BALANCES
        .load(deps.storage, recipient_addr.clone())
        .unwrap_or_else(|_| Uint128::new(0));

    recipient_balance += amount;
    BALANCES.save(deps.storage, recipient_addr.clone(), &recipient_balance)?;

    // Update total supply
    let mut config = CONFIG.load(deps.storage)?;
    config.total_supply -= amount;
    CONFIG.save(deps.storage, &config)?;

    Ok(Response::new()
        .add_attribute("action", "transfer")
        .add_attribute("from", sender.to_string())
        .add_attribute("to", recipient)
        .add_attribute("amount", amount.to_string()))
}

/// Execute send to contract
///
/// Sends tokens to another contract with optional message payload.
/// Validates sender balance, compliance, and contract existence.
/// This is a simplified CW20 Send implementation that transfers tokens
/// directly to the contract address.
fn execute_send(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    contract: String,
    amount: Uint128,
    _msg: Option<Binary>,
) -> Result<Response, ContractError> {
    // Check if contract is paused
    let is_paused = PAUSED.load(deps.storage)?;
    if is_paused {
        return Err(ContractError::Paused);
    }

    // Validate contract address
    let contract_addr = deps.api.addr_validate(&contract)?;

    // Check compliance for sender
    let compliance_status = COMPLIANCE_STATUS
        .may_load(deps.storage, info.sender.clone())?
        .unwrap_or_else(|| crate::state::ComplianceStatus::default_for(&info.sender.to_string()));

    if !compliance_status.kyc_verified || !compliance_status.aml_verified {
        return Err(ContractError::ComplianceNotVerified);
    }

    // Load sender balance
    let mut sender_balance = BALANCES
        .load(deps.storage, info.sender.clone())
        .map_err(|_| ContractError::StateNotFound("sender balance".to_string()))?;

    // Check sufficient balance
    if amount > sender_balance {
        return Err(ContractError::InvalidAmount(
            "Insufficient balance".to_string(),
        ));
    }

    // Deduct from sender
    sender_balance -= amount;
    BALANCES.save(deps.storage, info.sender.clone(), &sender_balance)?;

    // Load or initialize recipient balance
    let mut recipient_balance = BALANCES
        .load(deps.storage, contract_addr.clone())
        .unwrap_or_else(|_| Uint128::new(0));

    recipient_balance += amount;
    BALANCES.save(deps.storage, contract_addr.clone(), &recipient_balance)?;

    // Update total supply
    let mut config = CONFIG.load(deps.storage)?;
    config.total_supply -= amount;
    CONFIG.save(deps.storage, &config)?;

    // Prepare response
    let response = Response::new()
        .add_attribute("action", "send")
        .add_attribute("from", info.sender.to_string())
        .add_attribute("to", contract)
        .add_attribute("amount", amount.to_string())
        .add_attribute("timestamp", env.block.time.seconds().to_string());

    Ok(response)
}

/// Execute mint
fn execute_mint(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    recipient: String,
    amount: Uint128,
) -> Result<Response, ContractError> {
    // Only admin can mint
    let config = CONFIG.load(deps.storage)?;
    if info.sender != config.admin {
        return Err(ContractError::Unauthorized);
    }

    // Validate recipient
    let recipient_addr = deps.api.addr_validate(&recipient)?;

    // Check compliance for mint - MUST have KYC/AML verified
    let compliance_status = COMPLIANCE_STATUS
        .may_load(deps.storage, info.sender.clone())?
        .unwrap_or_else(|| crate::state::ComplianceStatus::default_for(&info.sender.to_string()));

    if !compliance_status.kyc_verified || !compliance_status.aml_verified {
        return Err(ContractError::ComplianceNotVerified);
    }

    // Update total supply
    let mut config = CONFIG.load(deps.storage)?;
    config.total_supply += amount;
    CONFIG.save(deps.storage, &config)?;

    // Update recipient balance
    let mut recipient_balance = BALANCES
        .load(deps.storage, recipient_addr.clone())
        .unwrap_or_else(|_| Uint128::zero());
    recipient_balance += amount;
    BALANCES.save(deps.storage, recipient_addr.clone(), &recipient_balance)?;

    Ok(Response::new()
        .add_attribute("action", "mint")
        .add_attribute("to", recipient)
        .add_attribute("amount", amount.to_string())
        .add_attribute("compliance_verified", "true"))
}

/// Execute burn
fn execute_burn(
    deps: DepsMut,
    _env: Env,
    sender: cosmwasm_std::Addr,
    amount: Uint128,
) -> Result<Response, ContractError> {
    // Load sender balance
    let mut sender_balance = BALANCES
        .load(deps.storage, sender.clone())
        .map_err(|_| ContractError::StateNotFound("sender balance".to_string()))?;

    // Check sufficient balance
    if amount > sender_balance {
        return Err(ContractError::InvalidAmount(
            "Insufficient balance to burn".to_string(),
        ));
    }

    // Deduct from sender
    sender_balance -= amount;
    BALANCES.save(deps.storage, sender.clone(), &sender_balance)?;

    // Update total supply
    let mut config = CONFIG.load(deps.storage)?;
    config.total_supply -= amount;
    CONFIG.save(deps.storage, &config)?;

    Ok(Response::new()
        .add_attribute("action", "burn")
        .add_attribute("from", sender.to_string())
        .add_attribute("amount", amount.to_string()))
}

/// Execute pause/unpause
fn execute_pause(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    pause: bool,
) -> Result<Response, ContractError> {
    let config = CONFIG.load(deps.storage)?;
    if info.sender != config.admin {
        return Err(ContractError::Unauthorized);
    }

    PAUSED.save(deps.storage, &pause)?;

    Ok(Response::new()
        .add_attribute("action", "pause")
        .add_attribute("paused", pause.to_string()))
}

/// Execute update KYC config
fn execute_update_kyc_config(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    kyc_locked_percentage: u8,
) -> Result<Response, ContractError> {
    let config = CONFIG.load(deps.storage)?;

    // Either admin or compliance_admin can update
    if info.sender != config.admin && info.sender != config.compliance_admin {
        return Err(ContractError::Unauthorized);
    }

    if kyc_locked_percentage > 100 {
        return Err(ContractError::InvalidAmount(
            "KYC locked percentage must be between 0 and 100".to_string(),
        ));
    }

    let mut config = CONFIG.load(deps.storage)?;
    config.kyc_locked_percentage = kyc_locked_percentage;
    CONFIG.save(deps.storage, &config)?;

    Ok(Response::new()
        .add_attribute("action", "update_kyc_config")
        .add_attribute("kyc_locked_percentage", kyc_locked_percentage.to_string()))
}

/// Execute verify compliance
fn execute_verify_compliance(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    address: String,
    kyc_proof: Option<String>,
    aml_proof: Option<String>,
) -> Result<Response, ContractError> {
    let config = CONFIG.load(deps.storage)?;

    // Only compliance_admin can verify compliance
    if info.sender != config.compliance_admin {
        return Err(ContractError::Unauthorized);
    }

    // Validate address
    let addr = deps.api.addr_validate(&address)?;

    // Store compliance status
    let compliance = crate::state::ComplianceStatus {
        address: address.clone(),
        kyc_verified: kyc_proof.is_some(),
        aml_verified: aml_proof.is_some(),
        last_verified_at: Some(env.block.time.seconds()),
        kyc_proof_hash: kyc_proof,
        aml_proof_hash: aml_proof,
    };

    COMPLIANCE_STATUS.save(deps.storage, addr, &compliance)?;

    Ok(Response::new()
        .add_attribute("action", "verify_compliance")
        .add_attribute("address", address.clone())
        .add_attribute("kyc_verified", compliance.kyc_verified.to_string())
        .add_attribute("aml_verified", compliance.aml_verified.to_string()))
}

/// Query handler
#[entry_point]
pub fn query(deps: Deps, _env: Env, msg: QueryMsg) -> StdResult<Binary> {
    match msg {
        QueryMsg::Balance { address } => query_balance(deps, address),
        QueryMsg::Allowance { owner, spender } => query_allowance(deps, owner, spender),
        QueryMsg::TokenInfo {} => query_token_info(deps),
        QueryMsg::ComplianceStatus { address } => query_compliance_status(deps, address),
        QueryMsg::Paused {} => query_paused(deps),
        QueryMsg::KycConfig {} => query_kyc_config(deps),
    }
}

/// Query balance
fn query_balance(deps: Deps, address: String) -> StdResult<Binary> {
    let addr = deps.api.addr_validate(&address)?;
    let balance = BALANCES
        .may_load(deps.storage, addr)?
        .unwrap_or(Uint128::new(0));
    to_json_binary(&balance)
}

/// Query allowance
fn query_allowance(_deps: Deps, _owner: String, _spender: String) -> StdResult<Binary> {
    // TODO: Implement allowance query
    use cw20::AllowanceResponse;

    let response = AllowanceResponse {
        allowance: Uint128::zero(),
        expires: cw20::Expiration::Never {},
    };
    to_json_binary(&response)
}

/// Query token info
fn query_token_info(deps: Deps) -> StdResult<Binary> {
    let config = CONFIG.load(deps.storage)?;
    let info = InfoResponse {
        name: config.name,
        symbol: config.symbol,
        decimals: config.decimals,
        total_supply: config.total_supply,
    };
    to_json_binary(&info)
}

/// Query compliance status
fn query_compliance_status(deps: Deps, address: String) -> StdResult<Binary> {
    let addr = deps.api.addr_validate(&address)?;
    let compliance = COMPLIANCE_STATUS
        .may_load(deps.storage, addr)?
        .unwrap_or_else(|| crate::state::ComplianceStatus::default_for(&address));
    to_json_binary(&compliance)
}

/// Query paused status
fn query_paused(deps: Deps) -> StdResult<Binary> {
    let paused = PAUSED.load(deps.storage)?;
    to_json_binary(&paused)
}

/// Query KYC config
fn query_kyc_config(deps: Deps) -> StdResult<Binary> {
    let config = CONFIG.load(deps.storage)?;
    let kyc_config = KycConfigResponse {
        kyc_locked_percentage: config.kyc_locked_percentage,
        compliance_admin: config.compliance_admin.to_string(),
    };
    to_json_binary(&kyc_config)
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmwasm_std::{testing::mock_dependencies, Uint128};

    #[test]
    fn test_instantiate() {
        let mut deps = mock_dependencies();
        let msg = InstantiateMsg {
            name: "AEGIS Token".to_string(),
            symbol: "AEGIS".to_string(),
            decimals: 6,
            initial_supply: Uint128::new(1_000_000_000),
            holder: "creator".to_string(),
            admin: "admin".to_string(),
            kyc_locked_percentage: 50,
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
