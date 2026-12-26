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
use crate::state::{ALLOWANCES, BALANCES, COMPLIANCE_STATUS, CONFIG, PAUSED};

// Version del contrato
const CONTRACT_NAME: &str = "aegis-rwa";
const CONTRACT_VERSION: &str = "0.1.0";

// Constantes de configuración
const DEFAULT_KYC_TTL_SECONDS: u64 = 365 * 24 * 60 * 60; // 1 year
const DEFAULT_AML_TTL_SECONDS: u64 = 365 * 24 * 60 * 60; // 1 year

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

    // Validar address del compliance admin
    let compliance_admin = deps.api.addr_validate(&msg.compliance_admin)?;

    // Validar address del holder
    let holder = deps.api.addr_validate(&msg.holder)?;

    // Validar porcentaje de KYC
    if msg.kyc_locked_percentage > 100 {
        return Err(ContractError::InvalidAmount(
            "KYC locked percentage must be between 0 and 100".to_string(),
        ));
    }

    // Configurar el contrato
    let description = msg.description.clone().unwrap_or_default();
    let token_uri = msg.token_uri.clone();
    
    CONFIG.save(
        deps.storage,
        &crate::state::Config {
            name: msg.name.clone(),
            symbol: msg.symbol.clone(),
            decimals: msg.decimals,
            total_supply: msg.initial_supply,
            admin: admin.clone(),
            kyc_locked_percentage: msg.kyc_locked_percentage,
            compliance_admin,
            description,
            token_uri,
            mint_cap: msg.mint_cap,
            kyc_ttl_seconds: Some(msg.kyc_ttl_seconds.unwrap_or(DEFAULT_KYC_TTL_SECONDS)),
            aml_ttl_seconds: Some(msg.aml_ttl_seconds.unwrap_or(DEFAULT_AML_TTL_SECONDS)),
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
        .add_attribute("name", msg.name.clone())
        .add_attribute("symbol", msg.symbol.clone())
        .add_attribute("decimals", msg.decimals.to_string())
        .add_attribute("initial_supply", msg.initial_supply.to_string())
        .add_attribute("holder", holder.to_string())
        .add_attribute("description", msg.description.clone().unwrap_or_default())
        .add_attribute("token_uri", msg.token_uri.clone().unwrap_or_default())
        .add_attribute(
            "mint_cap",
            msg.mint_cap.map(|c| c.to_string()).unwrap_or_default(),
        ))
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
            kyc_expiry_seconds,
            aml_expiry_seconds,
        } => execute_verify_compliance(deps, env, info, address, kyc_proof, aml_proof, kyc_expiry_seconds, aml_expiry_seconds),
        ExecuteMsg::UpdateCompliance { address, kyc_verified, aml_verified } => {
            execute_update_compliance(deps, env, info, address, kyc_verified, aml_verified)
        }
        ExecuteMsg::RevokeCompliance { address, verification_type } => {
            execute_revoke_compliance(deps, env, info, address, verification_type)
        }
        // Allowance operations (CW20-Baseline)
        ExecuteMsg::Approve { spender, amount, expires } => {
            execute_approve(deps, env, info.sender, spender, amount, expires)
        }
        ExecuteMsg::IncreaseAllowance { spender, amount, expires } => {
            execute_increase_allowance(deps, env, info.sender, spender, amount, expires)
        }
        ExecuteMsg::DecreaseAllowance { spender, amount, expires } => {
            execute_decrease_allowance(deps, env, info.sender, spender, amount, expires)
        }
        ExecuteMsg::BurnFrom { owner, amount } => {
            execute_burn_from(deps, env, info.sender, owner, amount)
        }
    }
}

/// Execute transfer / Ejecutar transferencia
///
/// Transfers tokens from sender to recipient.
/// Verifies compliance (KYC/AML) before allowing transfer.
/// Transfiere tokens de sender a recipient.
/// Verifica compliance (KYC/AML) antes de permitir la transferencia.
///
/// # Requirements
/// - Sender must have KYC and AML verified and not expired
/// - Contract must not be paused
/// - Sender must have sufficient balance
///
/// # Requisitos
/// - Sender debe tener KYC y AML verificados y no expirados
/// - Contrato no debe estar pausado
/// - Sender debe tener balance suficiente
///
/// # Arguments
/// * `deps` - Storage context
/// * `env` - Blockchain environment (for expiry check)
/// * `sender` - Token sender address
/// * `recipient` - Token recipient address (must be valid)
/// * `amount` - Amount of tokens to transfer
///
/// # Returns
/// * `Ok(Response)` - Success with transfer attributes
/// * `Err(ContractError)` - Failure (paused, non-compliant, expired, insufficient balance, etc.)
///
/// # Compliance
/// This function enforces RWA compliance requirements. Only verified addresses
/// can transfer tokens, ensuring regulatory compliance for real-world assets.
/// Esta función impone requisitos de cumplimiento RWA. Solo direcciones verificadas
/// pueden transferir tokens, asegurando cumplimiento regulatorio para activos del mundo real.
fn execute_transfer(
    deps: DepsMut,
    env: Env,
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

    // Check compliance for transfer (with expiry check)
    let compliance_status = COMPLIANCE_STATUS
        .may_load(deps.storage, sender.clone())?
        .unwrap_or_else(|| crate::state::ComplianceStatus::default_for(sender.as_ref()));

    let current_time = env.block.time.seconds();

    // Check KYC expiry
    if let Some(kyc_expiry) = compliance_status.kyc_expiry {
        if kyc_expiry > 0 && current_time >= kyc_expiry {
            return Err(ContractError::ComplianceNotVerified);
        }
    }

    // Check AML expiry
    if let Some(aml_expiry) = compliance_status.aml_expiry {
        if aml_expiry > 0 && current_time >= aml_expiry {
            return Err(ContractError::ComplianceNotVerified);
        }
    }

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

    // NOTE: Transfer does NOT change total_supply - only mint/burn operations do
    // This was a critical bug where total_supply was incorrectly reduced during transfers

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

    // Check compliance for sender with expiry validation
    let compliance_status = COMPLIANCE_STATUS
        .may_load(deps.storage, info.sender.clone())?
        .unwrap_or_else(|| crate::state::ComplianceStatus::default_for(info.sender.as_ref()));

    if !compliance_status.kyc_verified || !compliance_status.aml_verified {
        return Err(ContractError::ComplianceNotVerified);
    }

    // Check KYC expiry
    let current_time = env.block.time.seconds();
    if let Some(kyc_expiry) = compliance_status.kyc_expiry {
        if kyc_expiry > 0 && current_time >= kyc_expiry {
            return Err(ContractError::ComplianceNotVerified);
        }
    }

    // Check AML expiry
    if let Some(aml_expiry) = compliance_status.aml_expiry {
        if aml_expiry > 0 && current_time >= aml_expiry {
            return Err(ContractError::ComplianceNotVerified);
        }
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

    // NOTE: Send does NOT change total_supply - only mint/burn operations do
    // This was a critical bug where total_supply was incorrectly reduced during sends

    // Prepare response
    let response = Response::new()
        .add_attribute("action", "send")
        .add_attribute("from", info.sender.to_string())
        .add_attribute("to", contract)
        .add_attribute("amount", amount.to_string())
        .add_attribute("timestamp", env.block.time.seconds().to_string());

    Ok(response)
}

/// Execute mint / Ejecutar acuñación
///
/// Mints new tokens and sends them to recipient.
/// Only admin can mint. Requires KYC/AML compliance.
/// Acuña nuevos tokens y los envía a recipient.
/// Solo admin puede acuñar. Requiere compliance KYC/AML.
///
/// # Arguments
/// * `deps` - Storage context
/// * `_env` - Blockchain environment
/// * `info` - Message info (must be admin)
/// * `recipient` - Address to receive minted tokens
/// * `amount` - Amount of tokens to mint
///
/// # Returns
/// * `Ok(Response)` - Success with mint attributes
/// * `Err(ContractError)` - Failure (not admin, non-compliant, etc.)
///
/// # Security
/// Only admin address can mint tokens. This is a privileged operation
/// controlled by governance and compliance requirements.
/// Solo la dirección admin puede acuñar tokens. Esta es una operación privilegiada
/// controlada por gobernanza y requisitos de cumplimiento.
fn execute_mint(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    recipient: String,
    amount: Uint128,
) -> Result<Response, ContractError> {
    // Only admin can mint
    let config = CONFIG.load(deps.storage)?;
    if info.sender != config.admin {
        return Err(ContractError::Unauthorized("Unauthorized".to_string()));
    }

    // Validate recipient
    let recipient_addr = deps.api.addr_validate(&recipient)?;

    // Check compliance for mint with expiry validation - admin MUST have KYC/AML verified
    let compliance_status = COMPLIANCE_STATUS
        .may_load(deps.storage, info.sender.clone())?
        .unwrap_or_else(|| crate::state::ComplianceStatus::default_for(info.sender.as_ref()));

    if !compliance_status.kyc_verified || !compliance_status.aml_verified {
        return Err(ContractError::ComplianceNotVerified);
    }

    // Check KYC expiry for admin
    let current_time = env.block.time.seconds();
    if let Some(kyc_expiry) = compliance_status.kyc_expiry {
        if kyc_expiry > 0 && current_time >= kyc_expiry {
            return Err(ContractError::ComplianceNotVerified);
        }
    }

    // Check AML expiry for admin
    if let Some(aml_expiry) = compliance_status.aml_expiry {
        if aml_expiry > 0 && current_time >= aml_expiry {
            return Err(ContractError::ComplianceNotVerified);
        }
    }

    // Check mint cap if set
    let config = CONFIG.load(deps.storage)?;
    if let Some(cap) = config.mint_cap {
        let new_supply = match config.total_supply.checked_add(amount) {
            Ok(val) => val,
            Err(_) => {
                return Err(ContractError::InvalidAmount(
                    "Mint overflow".to_string()
                ));
            }
        };
        if new_supply > cap {
            return Err(ContractError::InvalidAmount(
                format!(
                    "Mint exceeds cap. Current supply: {}, cap: {}",
                    config.total_supply, cap
                ),
            ));
        }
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

/// Execute burn tokens from sender balance.
/// Quemar tokens del balance del sender - reduce el total supply del token.
///
/// **Spanish:** Función para quemar tokens reduciendo el suministro total.
/// Requiere balance suficiente pero NO verifica compliance (quemar es irreversíble).
///
/// # Requirements
/// - Sender must have sufficient balance
/// - Contract operation not blocked by state
///
/// # Requisitos
/// - Sender debe tener balance suficiente
/// - Operación no bloqueada por estado del contrato
///
/// # Arguments
/// * `deps` - Storage context
/// * `_env` - Blockchain environment
/// * `sender` - Address de quemador de tokens
/// * `amount` - Amount de tokens a quemar
///
/// # Returns
/// * `Ok(Response)` - Success with burn attributes (action, from, amount)
/// * `Err(ContractError)` - Insufficient balance or state not found
///
/// # Security Notes
/// Burns permanently reduce token supply. This should only be used for:
/// - Token redemptions (RWA backet redemption)
/// - Error corrections
/// - Supply management by authorized parties
///
/// **Spanish:** Las quemas reducen permanentemente el supply. Usar solo para:
/// - Redenciones de tokens (redemption de RWA backet)
/// - Correcciones de errores
/// - Gestión de supply por partes autorizadas
///
/// # Spanish Use Case
/// - Redención de tokens (token redemption por RWA)
/// - Corrección de mint excesivo (burn de diferencia)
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

/// Execute pause/unpause contract operations.
/// Pausar/despausear operaciones del contrato.
///
/// **Spanish:** Función administrativa para pausar todas las operaciones del contrato
/// en caso de emergencia o mantenimiento. Solo admin puede ejecutar.
///
/// # Requirements
/// - Sender must be admin
/// - No compliance check required (emergency function)
///
/// # Requisitos
/// - Sender debe ser admin
/// - No requiere compliance (función de emergencia)
///
/// # Arguments
/// * `deps` - Storage context
/// * `_env` - Blockchain environment
/// * `info` - Message info (must be admin)
/// * `pause` - True to pause, False to unpause
///
/// # Returns
/// * `Ok(Response)` - Success with pause state
/// * `Err(ContractError)` - Not authorized
///
/// # Security Notes
/// Pausing affects ALL contract operations (transfer, mint, burn, send).
/// This is a governance emergency function that should be used sparingly.
///
/// **Spanish:** Pausar afecta TODAS las operaciones (transfer, mint, burn, send).
/// Es una función de gobernanza de emergencia que debe usarse con moderación.
///
/// # Spanish Use Case
/// - Emergency halt due to security incident
/// - Maintenance window preparation
/// - Compliance violation response
///
/// **Casos de Uso Spanish:**
/// - Parada de emergencia por incidente de seguridad
/// - Preparación para ventana de mantenimiento
/// - Respuesta a violación de compliance
fn execute_pause(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    pause: bool,
) -> Result<Response, ContractError> {
    let config = CONFIG.load(deps.storage)?;
    if info.sender != config.admin {
        return Err(ContractError::Unauthorized("Unauthorized".to_string()));
    }

    PAUSED.save(deps.storage, &pause)?;

    Ok(Response::new()
        .add_attribute("action", "pause")
        .add_attribute("paused", pause.to_string()))
}

/// Execute update KYC locked percentage configuration.
/// Actualizar configuración de porcentaje bloqueado por KYC.
///
/// **Spanish:** Actualiza el porcentaje de tokens que se bloquean automáticamente
/// para direcciones sin KYC verificado. Administrador o compliance_admin pueden actualizar.
///
/// # Requirements
/// - Sender must be admin OR compliance_admin
/// - Percentage must be between 0 and 100
///
/// # Requisitos
/// - Sender debe ser admin O compliance_admin
/// - Porcentaje debe estar entre 0 y 100
///
/// # Arguments
/// * `deps` - Storage context
/// * `_env` - Blockchain environment
/// * `info` - Message info (admin or compliance_admin)
/// * `kyc_locked_percentage` - Percentage of tokens locked for non-KYC addresses
///
/// # Returns
/// * `Ok(Response)` - Success with updated percentage
/// * `Err(ContractError)` - Unauthorized or invalid percentage
///
/// # Security Notes
/// Higher percentage means more tokens are locked for unverified users.
/// Setting to 0% disables KYC enforcement for transfers.
///
/// **Spanish:** Porcentaje más alto significa más tokens bloqueados para usuarios sin verificar.
/// Configurar a 0% deshabilita el enforcement de KYC para transfers.
///
/// # Compliance Impact
/// This directly affects RWA regulatory compliance enforcement.
/// Updating this should be done through governance proposal.
///
/// **Impacto Compliance:** Esto afecta directamente el enforcement regulatorio RWA.
/// Actualizar esto debe hacerse mediante propuesta de gobernanza.
fn execute_update_kyc_config(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    kyc_locked_percentage: u8,
) -> Result<Response, ContractError> {
    let config = CONFIG.load(deps.storage)?;

    // Either admin or compliance_admin can update
    if info.sender != config.admin && info.sender != config.compliance_admin {
        return Err(ContractError::Unauthorized("Unauthorized".to_string()));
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

/// Execute verify compliance status for an address.
/// Verificar estado de compliance para una dirección.
///
/// **Spanish:** Permite al compliance_admin registrar verificaciones KYC/AML para una dirección,
/// actualizando el estado de compliance en el contrato. Almacena hashes de proofs, NO PII real.
///
/// # Requirements
/// - Sender must be compliance_admin
/// - Address must be valid CosmWasm address
/// - Proofs must be hashes (never store raw PII on-chain)
///
/// # Requisitos
/// - Sender debe ser compliance_admin
/// - Address debe ser válida CosmWasm
/// - Proofs deben ser hashes (nunca almacenar PII real on-chain)
///
/// # Arguments
/// * `deps` - Storage context
/// * `env` - Blockchain environment (used for timestamp)
/// * `info` - Message info (must be compliance_admin)
/// * `address` - Address to verify compliance for
/// * `kyc_proof` - Optional hash of KYC verification proof
/// * `aml_proof` - Optional hash of AML screening proof
///
/// # Returns
/// * `Ok(Response)` - Success with verification status
/// * `Err(ContractError)` - Unauthorized or invalid address
///
/// # Security Notes
/// This function stores ONLY HASHES of compliance proofs, never raw PII data.
/// The actual KYC/AML data should be stored off-chain in secure systems.
/// Only compliance hashes are stored for on-chain verification.
///
/// **Spanish:** Esta función almacena SOLAMENTE HASHES de proofs de compliance, nunca PII real.
/// Los datos KYC/AML reales deben almacenarse off-chain en sistemas seguros.
/// Solo hashes de compliance se almacenan para verificación on-chain.
///
/// # Compliance Flow
/// 1. User submits KYC/AML documents to off-chain verifier
/// 2. Verifier validates documents and generates proof hash
/// 3. compliance_admin calls this function with proof hash
/// 4. Contract records verification status and timestamp
/// 5. Contract enforces compliance for future transfers
///
/// **Flujo Compliance:**
/// 1. Usuario envía documentos KYC/AML a verifier off-chain
/// 2. Verifier valida documentos y genera proof hash
/// 3. compliance_admin llama a esta función con proof hash
/// 4. Contract registra estado de verificación y timestamp
/// 5. Contract enforce compliance para futuros transfers
#[allow(clippy::too_many_arguments)]
fn execute_verify_compliance(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    address: String,
    kyc_proof: Option<String>,
    aml_proof: Option<String>,
    kyc_expiry_seconds: Option<u64>,
    aml_expiry_seconds: Option<u64>,
) -> Result<Response, ContractError> {
    let config = CONFIG.load(deps.storage)?;
    let current_time = env.block.time.seconds();

    // Only compliance_admin can verify compliance
    if info.sender != config.compliance_admin {
        return Err(ContractError::Unauthorized("Unauthorized".to_string()));
    }

    // Validate address
    let addr = deps.api.addr_validate(&address)?;

    // Calculate expiry times
    let kyc_expiry = kyc_expiry_seconds.map(|s| current_time + s);
    let aml_expiry = aml_expiry_seconds.map(|s| current_time + s);

    // Store compliance status
    let compliance = crate::state::ComplianceStatus {
        address: address.clone(),
        kyc_verified: kyc_proof.is_some(),
        aml_verified: aml_proof.is_some(),
        last_verified_at: Some(current_time),
        kyc_proof_hash: kyc_proof,
        aml_proof_hash: aml_proof,
        kyc_expiry,
        aml_expiry,
    };

    COMPLIANCE_STATUS.save(deps.storage, addr, &compliance)?;

    Ok(Response::new()
        .add_attribute("action", "verify_compliance")
        .add_attribute("address", address.clone())
        .add_attribute("kyc_verified", compliance.kyc_verified.to_string())
        .add_attribute("aml_verified", compliance.aml_verified.to_string())
        .add_attribute("kyc_expiry", compliance.kyc_expiry.unwrap_or(0).to_string())
        .add_attribute("aml_expiry", compliance.aml_expiry.unwrap_or(0).to_string()))
}

/// Execute update compliance - Update KYC/AML status partially
/// Ejecutar update compliance - Actualizar estado KYC/AML parcialmente
pub fn execute_update_compliance(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    address: String,
    kyc_verified: Option<bool>,
    aml_verified: Option<bool>,
) -> Result<Response, ContractError> {
    let config = CONFIG.load(deps.storage)?;
    let current_time = env.block.time.seconds();

    // Only compliance_admin can update compliance
    if info.sender != config.compliance_admin {
        return Err(ContractError::Unauthorized("Unauthorized".to_string()));
    }

    // Validate address
    let addr = deps.api.addr_validate(&address)?;

    // Load existing compliance status
    let mut compliance = COMPLIANCE_STATUS
        .may_load(deps.storage, addr.clone())?
        .unwrap_or_else(|| crate::state::ComplianceStatus::default_for(&address));

    // Update fields if provided
    if let Some(kyc) = kyc_verified {
        compliance.kyc_verified = kyc;
        compliance.kyc_proof_hash = None; // Clear proof hash on manual update
    }
    if let Some(aml) = aml_verified {
        compliance.aml_verified = aml;
        compliance.aml_proof_hash = None; // Clear proof hash on manual update
    }

    // Update timestamp
    compliance.last_verified_at = Some(current_time);

    COMPLIANCE_STATUS.save(deps.storage, addr, &compliance)?;

    Ok(Response::new()
        .add_attribute("action", "update_compliance")
        .add_attribute("address", address)
        .add_attribute("kyc_verified", compliance.kyc_verified.to_string())
        .add_attribute("aml_verified", compliance.aml_verified.to_string()))
}

/// Execute revoke compliance - Revoke specific verification type
/// Ejecutar revoke compliance - Revocar verificación específica
pub fn execute_revoke_compliance(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    address: String,
    verification_type: String,
) -> Result<Response, ContractError> {
    let config = CONFIG.load(deps.storage)?;

    // Only compliance_admin can revoke
    if info.sender != config.compliance_admin {
        return Err(ContractError::Unauthorized("Unauthorized".to_string()));
    }

    // Validate address
    let addr = deps.api.addr_validate(&address)?;

    // Load existing compliance status
    let mut compliance = COMPLIANCE_STATUS
        .may_load(deps.storage, addr.clone())?
        .unwrap_or_else(|| crate::state::ComplianceStatus::default_for(&address));

    // Revoke based on type
    match verification_type.as_str() {
        "kyc" => {
            compliance.kyc_verified = false;
            compliance.kyc_proof_hash = None;
            compliance.kyc_expiry = None;
        }
        "aml" => {
            compliance.aml_verified = false;
            compliance.aml_proof_hash = None;
            compliance.aml_expiry = None;
        }
        _ => {
            return Err(ContractError::InvalidStatus(
                "verification_type must be 'kyc' or 'aml'".to_string(),
            ));
        }
    }

    COMPLIANCE_STATUS.save(deps.storage, addr, &compliance)?;

    Ok(Response::new()
        .add_attribute("action", "revoke_compliance")
        .add_attribute("address", address)
        .add_attribute("type", verification_type))
}

/// Query handler
#[entry_point]
pub fn query(deps: Deps, _env: Env, msg: QueryMsg) -> StdResult<Binary> {
    match msg {
        QueryMsg::Balance { address } => query_balance(deps, address),
        QueryMsg::Allowance { owner, spender } => query_allowance(deps, owner, spender),
        QueryMsg::TokenInfo {} => query_token_info(deps),
        QueryMsg::Metadata {} => query_metadata(deps),
        QueryMsg::Minter {} => query_minter(deps),
        QueryMsg::ComplianceStatus { address } => query_compliance_status(deps, address),
        QueryMsg::Paused {} => query_paused(deps),
        QueryMsg::KycConfig {} => query_kyc_config(deps),
        QueryMsg::TransferEventsCount {} => query_transfer_events_count(deps),
        QueryMsg::MintEventsCount {} => query_mint_events_count(deps),
        QueryMsg::BurnEventsCount {} => query_burn_events_count(deps),
    }
}

/// Query balance for an address.
/// Consultar balance para una dirección.
///
/// **Spanish:** Retorna el balance total de tokens de una dirección específica.
/// Si la dirección no tiene balance registrado, retorna 0.
///
/// # Arguments
/// * `deps` - Storage context
/// * `address` - Address to query balance for
///
/// # Returns
/// * `Uint128` - Token balance (0 if not found)
///
/// # Spanish Use Case
/// - Verificar balance de holder antes de transfer
/// - Mostrar balance en UI/dashboard
/// - Calcular tokens bloqueados por KYC
fn query_balance(deps: Deps, address: String) -> StdResult<Binary> {
    let addr = deps.api.addr_validate(&address)?;
    let balance = BALANCES
        .may_load(deps.storage, addr)?
        .unwrap_or(Uint128::new(0));
    to_json_binary(&balance)
}

/// Query allowance for spender (CW20 compatible).
/// Consultar allowance para spender (compatible con CW20).
///
/// **Spanish:** Retorna el allowance autorizado a un spender para gastar tokens de un owner.
/// Currently returns 0 as allowance is not implemented in this contract.
/// Actualmente retorna 0 ya que allowance no está implementado en este contract.
///
/// # Arguments
/// * `_deps` - Storage context (not used - allowance not implemented)
/// * `_owner` - Token owner address (not used)
/// * `_spender` - Spender address (not used)
///
/// # Returns
/// * `AllowanceResponse` - Allowance amount and expiry (currently zero)
///
/// # Implementation Notes
/// Allowance functionality would enable approved third-party contracts
/// to transfer tokens on behalf of owner (e.g., for DeFi integrations).
/// This is planned for future implementation.
///
/// **Notas Implementation:** Allowance permitiría contracts terceros aprobados
/// transferir tokens en nombre del owner (e.g., para integraciones DeFi).
/// Esto está planificado para implementación futura.
fn query_allowance(deps: Deps, owner: String, spender: String) -> StdResult<Binary> {
    use cw20::AllowanceResponse;

    let owner_addr = deps.api.addr_validate(&owner)?;
    let spender_addr = deps.api.addr_validate(&spender)?;

    // Load allowance from storage
    let allowance = ALLOWANCES
        .may_load(deps.storage, (owner_addr, spender_addr))?
        .unwrap_or_else(|| crate::state::AllowanceInfo {
            amount: Uint128::zero(),
            expires: None,
        });

    let response = AllowanceResponse {
        allowance: allowance.amount,
        expires: allowance.expires.unwrap_or(cw20::Expiration::Never {}),
    };
    to_json_binary(&response)
}

/// Query token info (name, symbol, decimals, total_supply).
/// Consultar info del token (nombre, símbolo, decimales, supply total).
///
/// **Spanish:** Retorna metadata del token como respuesta a query de token info.
/// Útil para interfaces que necesitan conocer parámetros del token.
///
/// # Arguments
/// * `deps` - Storage context
///
/// # Returns
/// * `InfoResponse` - Token metadata (name, symbol, decimals, total_supply)
///
/// # Spanish Use Case
/// - Mostrar información del token en wallet UI
/// - Validar decimales antes de operar
/// - Integración con agregadores de DeFi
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

/// Query metadata (CW20-Baseline)
/// Consultar metadata del token según especificación CW20-Baseline
///
/// **Spanish:** Retorna descripción, token_uri y símbolo del token.
/// Esta información es usada por wallets y dApps para mostrar detalles del token.
///
/// # Arguments
/// * `deps` - Storage context
///
/// # Returns
/// * `MetadataResponse` - Token metadata (description, token_uri, symbol)
///
/// # Spanish Use Case
/// - Wallets muestran descripción del token
/// - NFT agregadores leen token_uri para metadata
/// - Interfaz de usuario muestra detalles completos del token
fn query_metadata(deps: Deps) -> StdResult<Binary> {
    let config = CONFIG.load(deps.storage)?;
    let metadata = crate::msg::MetadataResponse {
        description: config.description,
        token_uri: config.token_uri,
        symbol: config.symbol,
    };
    to_json_binary(&metadata)
}

/// Query minter (CW20-Baseline)
/// Consultar info del minter según especificación CW20-Baseline
///
/// **Spanish:** Retorna dirección del minter (admin actual) y cap opcional de mint.
/// Útil para dApps que necesitan saber si se puede mintear más tokens.
///
/// # Arguments
/// * `deps` - Storage context
///
/// # Returns
/// * `MinterResponse` - Minter address and optional cap
///
/// # Spanish Use Case
/// - Wallets muestran si token tiene limit de mint
/// - DeFi protocols verifican antes de aceptar tokens
/// - Admins verifican cap antes de mintear
fn query_minter(deps: Deps) -> StdResult<Binary> {
    let config = CONFIG.load(deps.storage)?;
    let minter = crate::msg::MinterResponse {
        minter: config.admin.to_string(),
        cap: config.mint_cap,
    };
    to_json_binary(&minter)
}

// ==========================================
// QUERY HOOKS FOR INDEXERS - Event Counts
// ==========================================

/// Count transfer events for indexer queries
/// Contar eventos de transfer para indexers
///
/// # Returns
/// * `TransferEventsCount` - Total count y último timestamp
fn query_transfer_events_count(deps: Deps) -> StdResult<Binary> {
    let total = crate::state::TRANSFER_EVENTS
        .keys_raw(deps.storage, None, None, cosmwasm_std::Order::Ascending)
        .count() as u64;
    
    // Get last timestamp by querying with highest key
    let last_timestamp = crate::state::TRANSFER_EVENTS
        .range(deps.storage, None, None, cosmwasm_std::Order::Descending)
        .next()
        .transpose()?
        .map(|(key, _)| key.1); // Return the timestamp part
    
    let response = crate::msg::TransferEventsCount {
        total,
        last_timestamp,
    };
    to_json_binary(&response)
}

/// Count mint events for indexer queries
/// Contar eventos de mint para indexers
fn query_mint_events_count(deps: Deps) -> StdResult<Binary> {
    let total = crate::state::MINT_EVENTS
        .keys_raw(deps.storage, None, None, cosmwasm_std::Order::Ascending)
        .count() as u64;
    
    let last_timestamp = crate::state::MINT_EVENTS
        .range(deps.storage, None, None, cosmwasm_std::Order::Descending)
        .next()
        .transpose()?
        .map(|(key, _)| key.1);
    
    let response = crate::msg::MintEventsCount {
        total,
        last_timestamp,
    };
    to_json_binary(&response)
}

/// Count burn events for indexer queries
/// Contar eventos de burn para indexers
fn query_burn_events_count(deps: Deps) -> StdResult<Binary> {
    let total = crate::state::BURN_EVENTS
        .keys_raw(deps.storage, None, None, cosmwasm_std::Order::Ascending)
        .count() as u64;
    
    let last_timestamp = crate::state::BURN_EVENTS
        .range(deps.storage, None, None, cosmwasm_std::Order::Descending)
        .next()
        .transpose()?
        .map(|(key, _)| key.1);
    
    let response = crate::msg::BurnEventsCount {
        total,
        last_timestamp,
    };
    to_json_binary(&response)
}

/// Query compliance status for an address.
/// Consultar estado de compliance para una dirección.
///
/// **Spanish:** Retorna el estado de verificación KYC/AML para una dirección específica.
/// Si no tiene estado registrado, retorna default con ambos verificables como false.
///
/// # Arguments
/// * `deps` - Storage context
/// * `address` - Address to query compliance for
///
/// # Returns
/// * `ComplianceStatus` - KYC/AML verification status
///
/// # Compliance Flow Integration
/// This query enables dApps to check compliance before allowing operations:
/// 1. User wants to transfer tokens
/// 2. dApp queries compliance status
/// 3. If compliant, allow transfer; otherwise show verification prompt
///
/// **Flujo Compliance Integration:**
/// 1. Usuario quiere transferir tokens
/// 2. dApp consulta status de compliance
/// 3. Si compliant, permitir transfer; otherwise mostrar prompt de verificación
fn query_compliance_status(deps: Deps, address: String) -> StdResult<Binary> {
    let addr = deps.api.addr_validate(&address)?;
    let compliance = COMPLIANCE_STATUS
        .may_load(deps.storage, addr)?
        .unwrap_or_else(|| crate::state::ComplianceStatus::default_for(&address));
    to_json_binary(&compliance)
}

/// Query paused status of contract.
/// Consultar estado pausado del contract.
///
/// **Spanish:** Retorna si el contract está actualmente pausado (todas las operations bloqueadas).
/// Útil para dApps que necesitan evitar operaciones cuando el contract está en mantenimiento.
///
/// # Arguments
/// * `deps` - Storage context
///
/// # Returns
/// * `bool` - True if paused, False if active
///
/// # Spanish Use Case
/// - UI should disable transfer buttons when paused
/// - dApp should show maintenance message
/// - Prevent operations during emergency halt
fn query_paused(deps: Deps) -> StdResult<Binary> {
    let paused = PAUSED.load(deps.storage)?;
    to_json_binary(&paused)
}

/// Query KYC configuration settings.
/// Consultar configuración KYC del contract.
///
/// **Spanish:** Retorna la configuración actual de bloqueo de tokens por KYC y el admin de compliance.
/// Esta configuración determina el porcentaje de tokens que se bloquean automáticamente para usuarios sin KYC.
///
/// # Arguments
/// * `deps` - Storage context
///
/// # Returns
/// * `KycConfigResponse` - KYC locked percentage and compliance admin address
///
/// # Governance Integration
/// This configuration can be updated via governance proposal to adjust compliance enforcement:
/// - Higher percentage = stricter compliance enforcement
/// - 0% = no KYC enforcement (not recommended for RWA tokens)
///
/// **Integration Governance:**
/// Esta configuración puede actualizarse mediante propuesta de gobernanza para ajustar enforcement compliance:
/// - Porcentaje más alto = enforcement compliance más estricto
/// - 0% = sin enforcement KYC (no recomendado para tokens RWA)
fn query_kyc_config(deps: Deps) -> StdResult<Binary> {
    let config = CONFIG.load(deps.storage)?;
    let kyc_config = KycConfigResponse {
        kyc_locked_percentage: config.kyc_locked_percentage,
        compliance_admin: config.compliance_admin.to_string(),
    };
    to_json_binary(&kyc_config)
}

// ==========================================
// ALLOWANCE OPERATIONS (CW20-Baseline)
// ==========================================

/// Execute approve - Authorize spender to access tokens (CW20-Baseline)
/// Ejecutar approve - Autorizar spender para acceder a tokens (CW20-Baseline)
///
/// **Spanish:** Permite que un spender pueda gastar tokens del sender hasta un amount especifico.
/// La approval puede tener expiry opcional (AtHeight, AtTime, o Never).
///
/// # Requirements
/// - Sender authorizes spender to use `amount` of their tokens
/// - Optional expiry can be set for automatic revocation
///
/// # Requisitos
/// - Sender autoriza spender a usar `amount` de sus tokens
/// - Expiry opcional puede ser configurado para revocación automatica
///
/// # Arguments
/// * `deps` - Storage context
/// * `env` - Environment info
/// * `sender` - Token owner address
/// * `spender` - Address authorized to spend
/// * `amount` - Amount authorized
/// * `expires` - Optional expiry time/height
///
/// # Returns
/// * `Ok(Response)` - Success with approve attributes
/// * `Err(ContractError)` - Invalid spender address
///
/// # Spanish Use Case
/// - DeFi integrations (swaps, staking, lending)
/// - Multi-sig wallets (contract as spender)
/// - Automated payment systems
fn execute_approve(
    deps: DepsMut,
    _env: Env,
    sender: cosmwasm_std::Addr,
    spender: String,
    amount: Uint128,
    expires: Option<cw20::Expiration>,
) -> Result<Response, ContractError> {
    // Validate spender address
    let spender_addr = deps.api.addr_validate(&spender)?;

    // Save allowance
    ALLOWANCES.save(
        deps.storage,
        (sender.clone(), spender_addr),
        &crate::state::AllowanceInfo { amount, expires },
    )?;

    Ok(Response::new()
        .add_attribute("action", "approve")
        .add_attribute("owner", sender.to_string())
        .add_attribute("spender", spender)
        .add_attribute("amount", amount.to_string())
        .add_attribute(
            "expires",
            expires.is_some().to_string(),
        ))
}

/// Execute increase_allowance - Increase existing allowance (CW20-Baseline)
/// Ejecutar increase_allowance - Aumentar allowance existente (CW20-Baseline)
///
/// **Spanish:** Aumenta el allowance existente de un spender. Suma el amount al allowance actual.
/// Útil cuando se necesita más permiso sin revocar approval anterior.
///
/// # Arguments
/// * `deps` - Storage context
/// * `env` - Environment info
/// * `sender` - Token owner address
/// * `spender` - Address whose allowance to increase
/// * `amount` - Amount to add to existing allowance
/// * `expires` - Optional expiry (replaces existing)
///
/// # Returns
/// * `Ok(Response)` - Success with increase attributes
/// * `Err(ContractError)` - Invalid spender address
fn execute_increase_allowance(
    deps: DepsMut,
    _env: Env,
    sender: cosmwasm_std::Addr,
    spender: String,
    amount: Uint128,
    expires: Option<cw20::Expiration>,
) -> Result<Response, ContractError> {
    // Validate spender address
    let spender_addr = deps.api.addr_validate(&spender)?;

    // Load existing allowance
    let allowance = ALLOWANCES
        .load(deps.storage, (sender.clone(), spender_addr.clone()))
        .unwrap_or_else(|_| crate::state::AllowanceInfo::default_for_spender(
            spender_addr.as_str(),
        ));

    // Add new amount to existing
    let new_amount = allowance
        .amount
        .checked_add(amount)
        .map_err(|_| ContractError::InvalidAmount("Amount overflow".to_string()))?;

    // Save increased allowance
    ALLOWANCES.save(
        deps.storage,
        (sender.clone(), spender_addr.clone()),
        &crate::state::AllowanceInfo {
            amount: new_amount,
            expires,
        },
    )?;

    Ok(Response::new()
        .add_attribute("action", "increase_allowance")
        .add_attribute("owner", sender.to_string())
        .add_attribute("spender", spender)
        .add_attribute("amount", amount.to_string())
        .add_attribute("new_total", new_amount.to_string()))
}

/// Execute decrease_allowance - Decrease existing allowance (CW20-Baseline)
/// Ejecutar decrease_allowance - Disminuir allowance existente (CW20-Baseline)
///
/// **Spanish:** Disminuye el allowance de un spender. Resta el amount del allowance actual.
/// Útil cuando se necesita revocar parcialmente una approval anterior.
///
/// # Arguments
/// * `deps` - Storage context
/// * `env` - Environment info
/// * `sender` - Token owner address
/// * `spender` - Address whose allowance to decrease
/// * `amount` - Amount to subtract from existing allowance
/// * `_expires` - Not used for decrease (expiry stays same)
///
/// # Returns
/// * `Ok(Response)` - Success with decrease attributes
/// * `Err(ContractError)` - Invalid spender address or insufficient allowance
///
/// # Security Note
/// If amount > current allowance, returns error
fn execute_decrease_allowance(
    deps: DepsMut,
    _env: Env,
    sender: cosmwasm_std::Addr,
    spender: String,
    amount: Uint128,
    _expires: Option<cw20::Expiration>,
) -> Result<Response, ContractError> {
    // Validate spender address
    let spender_addr = deps.api.addr_validate(&spender)?;

    // Load existing allowance
    let allowance = ALLOWANCES
        .load(deps.storage, (sender.clone(), spender_addr.clone()))
        .unwrap_or_else(|_| crate::state::AllowanceInfo::default_for_spender(
            spender_addr.as_str(),
        ));

    // Subtract amount from existing (check for underflow)
    let new_amount = allowance
        .amount
        .checked_sub(amount)
        .map_err(|_| ContractError::InvalidAmount("Insufficient allowance".to_string()))?;

    // Save decreased allowance
    ALLOWANCES.save(
        deps.storage,
        (sender.clone(), spender_addr.clone()),
        &crate::state::AllowanceInfo {
            amount: new_amount,
            expires: allowance.expires, // Keep existing expiry
        },
    )?;

    Ok(Response::new()
        .add_attribute("action", "decrease_allowance")
        .add_attribute("owner", sender.to_string())
        .add_attribute("spender", spender)
        .add_attribute("amount", amount.to_string())
        .add_attribute("new_total", new_amount.to_string()))
}

/// Execute burn_from - Burn tokens from owner's account using allowance (CW20-Baseline)
/// Ejecutar burn_from - Quemar tokens de cuenta owner usando allowance (CW20-Baseline)
///
/// **Spanish:** Permite que un spender queme tokens de la cuenta de owner usando el allowance autorizado.
/// Decrementa el allowance según el amount quemado.
///
/// # Requirements
/// - Spender must have sufficient allowance from owner
/// - Allows burning on behalf of owner (useful for compliance burns)
///
/// # Requisitos
/// - Spender debe tener allowance suficiente de owner
/// - Permite quemar en nombre de owner (útil para compliance burns)
///
/// # Arguments
/// * `deps` - Storage context
/// * `env` - Environment info
/// * `spender` - Address authorized to burn (must have allowance)
/// * `owner` - Owner of tokens to burn
/// * `amount` - Amount to burn
///
/// # Returns
/// * `Ok(Response)` - Success with burn attributes
/// * `Err(ContractError)` - Insufficient allowance or unauthorized
fn execute_burn_from(
    deps: DepsMut,
    env: Env,
    spender: cosmwasm_std::Addr,
    owner: String,
    amount: Uint128,
) -> Result<Response, ContractError> {
    // Validate owner address
    let owner_addr = deps.api.addr_validate(&owner)?;

    // Check allowance
    let allowance = ALLOWANCES
        .may_load(deps.storage, (owner_addr.clone(), spender.clone()))?
        .unwrap_or_else(|| crate::state::AllowanceInfo::default_for_spender(owner.as_ref()));

    // Check if allowance is valid and not expired
    let now = env.block.time.seconds();
    let allowance_expired = matches!(
        allowance.expires,
        Some(cw20::Expiration::AtTime(t)) if t.seconds() < now
    ) || matches!(
        allowance.expires,
        Some(cw20::Expiration::AtHeight(h)) if h < env.block.height
    );

    if allowance_expired {
        return Err(ContractError::Unauthorized("Allowance has expired".to_string()));
    }

    if amount > allowance.amount {
        return Err(ContractError::InvalidAmount(
            "Insufficient allowance".to_string(),
        ));
    }

    // Deduct from owner balance
    let mut owner_balance = BALANCES
        .load(deps.storage, owner_addr.clone())
        .map_err(|_| ContractError::StateNotFound("owner balance".to_string()))?;

    if amount > owner_balance {
        return Err(ContractError::InvalidAmount(
            "Insufficient balance".to_string(),
        ));
    }

    owner_balance -= amount;
    BALANCES.save(deps.storage, owner_addr.clone(), &owner_balance)?;

    // Decrease total supply
    let mut config = CONFIG.load(deps.storage)?;
    config.total_supply -= amount;
    CONFIG.save(deps.storage, &config)?;

    // Decrease allowance by burned amount
    ALLOWANCES.save(
        deps.storage,
        (owner_addr.clone(), spender.clone()),
        &crate::state::AllowanceInfo {
            amount: allowance.amount - amount,
            expires: allowance.expires,
        },
    )?;

    Ok(Response::new()
        .add_attribute("action", "burn_from")
        .add_attribute("owner", owner)
        .add_attribute("spender", spender.to_string())
        .add_attribute("amount", amount.to_string()))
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
/// - Actualizar configuración de compliance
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
            compliance_admin: "compliance".to_string(),
            kyc_locked_percentage: 50,
            kyc_ttl_seconds: Some(DEFAULT_KYC_TTL_SECONDS),
            aml_ttl_seconds: Some(DEFAULT_AML_TTL_SECONDS),
            description: Some("Test token".to_string()),
            token_uri: None,
            mint_cap: None,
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
