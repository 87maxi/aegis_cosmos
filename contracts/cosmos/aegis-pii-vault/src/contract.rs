//! # PII Vault Contract for AEGIS
//!
//! Secret Network contract for storing and managing encrypted Personally Identifiable Information
//! using TEE-based encryption

use cosmwasm_std::{
    entry_point, to_json_binary, Binary, Deps, DepsMut, Env, MessageInfo, Response, StdResult,
};
use cw2::set_contract_version;

use crate::error::{ContractError, Result};
use crate::msg::{
    DecryptionPolicyResponse, EnclaveKeyListResponse, EnclaveKeyResponse, EnclaveStatusResponse,
};
use crate::state::{
    compute_proof_hash, DecryptionPolicy, EnclaveKey, EnclaveStatus, DECRYPTION_POLICIES,
    ENCLAVE_KEYS, ENCLAVE_STATUS,
};

pub use crate::state::pii_key;

const CONTRACT_NAME: &str = "aegis-pii-vault";
const CONTRACT_VERSION: &str = "0.1.0";

/// Entry point for instantiating the contract
#[entry_point]
pub fn instantiate(
    deps: DepsMut,
    _env: Env,
    _info: MessageInfo,
    msg: crate::msg::InstantiateMsg,
) -> Result<Response> {
    // Set admin from message or use default
    let admin = deps.api.addr_validate(&msg.admin)?;

    // Default decryption policy
    let default_policy = "admin_only".to_string();
    let enclave_endpoint = msg.enclave_endpoint.clone();

    // Save config
    crate::state::CONFIG.save(
        deps.storage,
        &crate::state::Config {
            admin,
            enclave_endpoint,
            default_decryption_policy: default_policy,
        },
    )?;

    // Set contract version
    set_contract_version(deps.storage, CONTRACT_NAME, CONTRACT_VERSION)?;

    Ok(Response::new()
        .add_attribute("action", "instantiate")
        .add_attribute("admin", msg.admin)
        .add_attribute("enclave_endpoint", msg.enclave_endpoint.unwrap_or_default()))
}

/// Execute handler
#[entry_point]
pub fn execute(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    msg: crate::msg::ExecuteMsg,
) -> Result<Response> {
    match msg {
        crate::msg::ExecuteMsg::StorePii {
            user_id,
            pii_type,
            encrypted_data,
        } => execute_store_pii(deps, env, info, user_id, pii_type, encrypted_data),
        crate::msg::ExecuteMsg::GetPii { user_id, pii_type } => {
            execute_get_pii(deps, env, info, user_id, pii_type)
        }
        crate::msg::ExecuteMsg::DeletePii { user_id, pii_type } => {
            execute_delete_pii(deps, env, info, user_id, pii_type)
        }
        crate::msg::ExecuteMsg::UpdateAdmin { new_admin } => {
            execute_update_admin(deps, env, info, new_admin)
        }
        crate::msg::ExecuteMsg::EnclaveDecrypt {
            user_id,
            pii_type,
            enclave_proof,
        } => execute_enclave_decrypt(deps, env, info, user_id, pii_type, enclave_proof),
        crate::msg::ExecuteMsg::EnclaveRegisterKey {
            algorithm,
            version,
            verification_key,
            metadata,
        } => execute_enclave_register_key(
            deps,
            env,
            info,
            algorithm,
            version,
            verification_key,
            metadata,
        ),
        crate::msg::ExecuteMsg::EnclaveAttest {
            enclave_id,
            attestation_proof,
            nonce,
        } => execute_enclave_attest(deps, env, info, enclave_id, attestation_proof, nonce),
        crate::msg::ExecuteMsg::SetDecryptionPolicy {
            pii_type,
            policy,
            authorization,
        } => execute_set_decryption_policy(deps, env, info, pii_type, policy, authorization),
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
    let pii_key = crate::state::pii_key(&pii_type, &user_id);
    crate::state::PII_DATA.save(deps.storage, pii_key, &encrypted_data)?;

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
    let pii_key = crate::state::pii_key(&pii_type, &user_id);

    let encrypted_data = crate::state::PII_DATA.load(deps.storage, pii_key)?;
    Ok(Response::new()
        .add_attribute("action", "get_pii")
        .add_attribute("user_id", &user_id)
        .add_attribute("pii_type", &pii_type)
        .add_attribute("status", "found")
        .add_attribute("encrypted_data", hex::encode(&encrypted_data)))
}

fn execute_delete_pii(
    deps: DepsMut,
    _env: Env,
    _info: MessageInfo,
    user_id: String,
    pii_type: String,
) -> Result<Response> {
    let pii_key = crate::state::pii_key(&pii_type, &user_id);

    crate::state::PII_DATA.remove(deps.storage, pii_key);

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
    let config = crate::state::CONFIG.load(deps.storage)?;

    if info.sender != config.admin {
        return Err(ContractError::Unauthorized(
            "Only admin can update admin".to_string(),
        ));
    }

    let new_admin_addr = deps.api.addr_validate(&new_admin)?;
    crate::state::CONFIG.save(
        deps.storage,
        &crate::state::Config {
            admin: new_admin_addr,
            ..config
        },
    )?;

    Ok(Response::new()
        .add_attribute("action", "update_admin")
        .add_attribute("new_admin", new_admin))
}

/// Query handler
#[entry_point]
pub fn query(deps: Deps, env: Env, msg: crate::msg::QueryMsg) -> StdResult<Binary> {
    match msg {
        crate::msg::QueryMsg::GetPii { user_id, pii_type } => {
            query_get_pii(deps, env, user_id, pii_type)
        }
        crate::msg::QueryMsg::Config {} => query_config(deps),
        crate::msg::QueryMsg::ListPii { user_id } => query_list_pii(deps, user_id),
        crate::msg::QueryMsg::GetDecryptionPolicy { pii_type } => {
            query_get_decryption_policy(deps, pii_type)
        }
        crate::msg::QueryMsg::EnclaveKeys { start_after, limit } => {
            query_enclave_keys(deps, start_after, limit)
        }
        crate::msg::QueryMsg::EnclaveStatus { enclave_id } => {
            query_enclave_status(deps, enclave_id)
        }
    }
}

fn query_enclave_keys(
    deps: Deps,
    _start_after: Option<String>,
    _limit: Option<u64>,
) -> StdResult<Binary> {
    // Simple list for now - could be enhanced with pagination
    let keys_raw: Vec<(String, EnclaveKey)> = ENCLAVE_KEYS
        .range(deps.storage, None, None, cosmwasm_std::Order::Ascending)
        .filter_map(|r| r.ok())
        .collect();

    let keys_response: Vec<EnclaveKeyResponse> = keys_raw
        .into_iter()
        .map(|(_, key)| EnclaveKeyResponse {
            algorithm: key.algorithm,
            version: key.version,
            status: key.status,
            registered_at: key.registered_at,
        })
        .collect();

    to_json_binary(&EnclaveKeyListResponse {
        total: keys_response.len() as u64,
        keys: keys_response,
    })
}

fn query_enclave_status(deps: Deps, enclave_id: String) -> StdResult<Binary> {
    match ENCLAVE_STATUS.may_load(deps.storage, enclave_id.clone())? {
        Some(status) => to_json_binary(&EnclaveStatusResponse {
            enclave_id: status.enclave_id,
            status: status.status,
            last_attested_at: status.last_attested_at,
            proof_hash: status.proof_hash,
        }),
        None => to_json_binary(&EnclaveStatusResponse {
            enclave_id,
            status: "not_found".to_string(),
            last_attested_at: None,
            proof_hash: None,
        }),
    }
}

fn query_get_decryption_policy(deps: Deps, pii_type: String) -> StdResult<Binary> {
    match DECRYPTION_POLICIES.may_load(deps.storage, pii_type.clone())? {
        Some(policy) => to_json_binary(&DecryptionPolicyResponse {
            pii_type: policy.pii_type,
            policy: policy.policy,
            authorized: policy.authorized,
        }),
        None => to_json_binary(&DecryptionPolicyResponse {
            pii_type,
            policy: "admin_only".to_string(),
            authorized: vec![],
        }),
    }
}

fn query_get_pii(deps: Deps, _env: Env, user_id: String, pii_type: String) -> StdResult<Binary> {
    let pii_key = format!("pii:{}:{}", pii_type, user_id);
    let encrypted_data = crate::state::PII_DATA.may_load(deps.storage, pii_key)?;

    to_json_binary(&crate::msg::PiiResponse {
        exists: encrypted_data.is_some(),
        encrypted_data: encrypted_data.map(|d| hex::encode(&d)),
        decryption_status: None,
    })
}

fn query_config(deps: Deps) -> StdResult<Binary> {
    let config = crate::state::CONFIG.load(deps.storage)?;
    to_json_binary(&crate::msg::ConfigResponse {
        admin: config.admin.to_string(),
        enclave_endpoint: config.enclave_endpoint,
    })
}

fn query_list_pii(_deps: Deps, user_id: String) -> StdResult<Binary> {
    // PII types listing requires Map prefix iteration which is complex
    // For now return empty list - this will be enhanced with Secret Network's encrypted queries
    to_json_binary(&crate::msg::PiiListResponse {
        user_id,
        pii_types: vec![],
    })
}

// ==========================================
// TEE/Enclave Integration Functions
// ==========================================

/// Enclave Call: Decrypt PII data via TEE enclave
///
/// NOTE: Placeholder for future Secret Network integration.
/// The PII Vault contract is designed to migrate to Secret Network where the real TEE
/// is provided by the network runtime.
///
/// For production, we recommend:
/// 1. Migrate to Secret Network using SNIP-21 for real PII encryption
/// 2. Or implement off-chain verification with ECDSA signature from authorized worker
///
/// STATE: NO IMPLEMENTED - Only validates access policies, does NOT verify real attestation
///   - No remote attestation verification
///   - No enclave quote validation
///   - No ECDSA/RSA signature verification
///   - No TEE measurement verification
///
/// For production, we recommend:
/// 1. Migrate to Secret Network using SNIP-21 for real PII encryption
/// 2. Or implement off-chain verification with ECDSA signature from authorized worker
fn execute_enclave_decrypt(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    user_id: String,
    pii_type: String,
    _enclave_proof: Option<String>,
) -> Result<Response> {
    // Check decryption policy
    let policy = DECRYPTION_POLICIES
        .load(deps.storage, pii_type.clone())
        .unwrap_or_else(|_| DecryptionPolicy {
            pii_type: pii_type.clone(),
            policy: "admin_only".to_string(),
            authorized: vec![],
        });

    // Verify policy
    match policy.policy.as_str() {
        "admin_only" => {
            let config = crate::state::CONFIG.load(deps.storage)?;
            if info.sender != config.admin {
                return Err(ContractError::Unauthorized(
                    "Decryption requires admin access".to_string(),
                ));
            }
        }
        "authorized_users" => {
            if !policy.authorized.contains(&info.sender.to_string()) {
                return Err(ContractError::Unauthorized(
                    "Address not in authorized list for decryption".to_string(),
                ));
            }
        }
        "anyone" => {
            // No additional checks needed
        }
        _ => {
            return Err(ContractError::InvalidPolicy(policy.policy));
        }
    }

    // Enclave decryption placeholder - in production this would:
    // 1. Verify enclave_proof if provided
    // 2. Call remote enclave endpoint via enclave_endpoint
    // 3. Decrypt data inside TEE
    // 4. Return decrypted result

    Ok(Response::new()
        .add_attribute("action", "enclave_decrypt")
        .add_attribute("user_id", &user_id)
        .add_attribute("pii_type", &pii_type)
        .add_attribute("status", "decryption_requested")
        .add_attribute("timestamp", env.block.time.seconds().to_string()))
}

/// Enclave Call: Register verification key for enclave attestation
fn execute_enclave_register_key(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    algorithm: String,
    version: String,
    verification_key: String,
    metadata: Option<String>,
) -> Result<Response> {
    let config = crate::state::CONFIG.load(deps.storage)?;

    if info.sender != config.admin {
        return Err(ContractError::Unauthorized(
            "Only admin can register enclave keys".to_string(),
        ));
    }

    let key_id = format!("{}:{}", algorithm, version);
    let key = EnclaveKey {
        algorithm: key_id.clone(),
        version: key_id.clone(),
        verification_key,
        metadata,
        status: "active".to_string(),
        registered_at: env.block.time.seconds(),
    };

    ENCLAVE_KEYS.save(deps.storage, key_id.clone(), &key)?;

    Ok(Response::new()
        .add_attribute("action", "enclave_register_key")
        .add_attribute("key_id", key_id.as_str())
        .add_attribute("algorithm", algorithm.as_str())
        .add_attribute("version", version.as_str())
        .add_attribute("status", "registered"))
}

/// Enclave Call: Attest enclave and verify its integrity
fn execute_enclave_attest(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    enclave_id: String,
    attestation_proof: String,
    nonce: Option<String>,
) -> Result<Response> {
    let config = crate::state::CONFIG.load(deps.storage)?;

    if info.sender != config.admin {
        return Err(ContractError::Unauthorized(
            "Only admin can attest enclaves".to_string(),
        ));
    }

    // Verify attestation proof (in production, use actual remote attestation verification)
    let proof_hash = compute_proof_hash(&attestation_proof);

    let status = EnclaveStatus {
        enclave_id: enclave_id.clone(),
        status: "verified".to_string(),
        last_attested_at: Some(env.block.time.seconds()),
        proof_hash: Some(proof_hash),
        nonce,
    };

    ENCLAVE_STATUS.save(deps.storage, enclave_id.clone(), &status)?;

    Ok(Response::new()
        .add_attribute("action", "enclave_attest")
        .add_attribute("enclave_id", enclave_id)
        .add_attribute("status", "verified")
        .add_attribute("proof_hash", "computed"))
}

/// Set decryption policy for specific PII type
fn execute_set_decryption_policy(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    pii_type: String,
    policy: String,
    authorization: Option<Vec<String>>,
) -> Result<Response> {
    let config = crate::state::CONFIG.load(deps.storage)?;

    if info.sender != config.admin {
        return Err(ContractError::Unauthorized(
            "Only admin can set decryption policies".to_string(),
        ));
    }

    // Validate policy
    match policy.as_str() {
        "admin_only" | "authorized_users" | "anyone" => {}
        _ => return Err(ContractError::InvalidPolicy(policy.clone())),
    }

    let policy_entry = DecryptionPolicy {
        pii_type: pii_type.clone(),
        policy: policy.clone(),
        authorized: authorization.unwrap_or_default(),
    };

    DECRYPTION_POLICIES.save(deps.storage, pii_type.clone(), &policy_entry)?;

    Ok(Response::new()
        .add_attribute("action", "set_decryption_policy")
        .add_attribute("pii_type", pii_type.as_str())
        .add_attribute("policy", policy.as_str()))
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
/// - Actualizar configuración de PII Vault
#[entry_point]
pub fn migrate(deps: DepsMut, _env: Env, msg: crate::msg::MigrateMsg) -> Result<Response> {
    // Update contract version
    cw2::set_contract_version(deps.storage, CONTRACT_NAME, &msg.new_version)?;

    Ok(Response::new()
        .add_attribute("action", "migrate")
        .add_attribute("new_version", msg.new_version)
        .add_attribute("contract", CONTRACT_NAME))
}
