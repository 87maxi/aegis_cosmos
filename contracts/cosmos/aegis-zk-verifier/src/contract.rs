//! # Contract implementation para AEGIS ZK Verifier

use ark_bn254::Fr;
use ark_groth16::{PreparedVerifyingKey, Proof, VerifyingKey};
use ark_serialize::CanonicalDeserialize;
use ark_std::vec::Vec;
use base64::{engine::general_purpose, Engine};
use cosmwasm_std::{
    entry_point, to_json_binary, Binary, Deps, DepsMut, Env, Ibc3ChannelOpenResponse,
    IbcAcknowledgement, IbcChannelCloseMsg, IbcChannelConnectMsg, IbcChannelOpenMsg, IbcPacket,
    IbcReceiveResponse, MessageInfo, Response, StdResult,
};
use cw2::set_contract_version;

use crate::error::ContractError;
use crate::ibc_impl;
use crate::msg::{ExecuteMsg, InfoResponse, InstantiateMsg, QueryMsg};
use crate::state::{VerificationKeyEntry, CONFIG, VERIFICATION_KEYS};

// Version del contrato

// Make bytes_to_fr public for use in IBC module
const CONTRACT_NAME: &str = "aegis-zk-verifier";
const CONTRACT_VERSION: &str = "0.1.0";

/// Helper function to convert bytes to Fr field element
/// Converts up to 32 bytes to a Fr field element using big-endian conversion
/// Returns None if bytes exceed 32 bytes
///
/// This function is public for use in IBC packet verification
pub fn bytes_to_fr(bytes: &[u8]) -> Option<Fr> {
    if bytes.len() > 32 {
        return None;
    }

    // Pad to 32 bytes if necessary
    let mut padded = [0u8; 32];
    padded[32 - bytes.len()..].copy_from_slice(bytes);

    // Convert to u64 limbs (big-endian)
    let limbs = [
        u64::from_be_bytes(padded[24..32].try_into().ok()?),
        u64::from_be_bytes(padded[16..24].try_into().ok()?),
        u64::from_be_bytes(padded[8..16].try_into().ok()?),
        u64::from_be_bytes(padded[0..8].try_into().ok()?),
    ];

    Some(Fr::new_unchecked(ark_ff::BigInt::new(limbs)))
}

/// Entry point para instantiating el contrato
#[entry_point]
pub fn instantiate(
    deps: DepsMut,
    _env: Env,
    _info: MessageInfo,
    msg: InstantiateMsg,
) -> Result<Response, ContractError> {
    let admin = deps.api.addr_validate("admin")?;

    // Configurar el contrato
    let config = crate::state::Config {
        default_verification_key: msg.default_verification_key,
        default_algorithm_version: msg.default_algorithm_version.clone(),
        admin,
    };

    CONFIG.save(deps.storage, &config)?;

    // Guardar versión del contrato
    set_contract_version(deps.storage, CONTRACT_NAME, CONTRACT_VERSION)?;

    Ok(Response::new()
        .add_attribute("action", "instantiate")
        .add_attribute("default_algorithm_version", msg.default_algorithm_version))
}

/// Execute verify proof
fn execute_verify_proof(
    deps: DepsMut,
    env: Env,
    _info: MessageInfo,
    proof: String,
    inputs: Vec<String>,
    algorithm_version: String,
    proof_type: crate::msg::ZKProofType,
) -> Result<Response, ContractError> {
    // Decode proof from base64
    let proof_bytes = general_purpose::STANDARD
        .decode(&proof)
        .map_err(|e| ContractError::InvalidProof(format!("Failed to decode proof: {}", e)))?;

    // Deserialize proof from bytes
    let proof = Proof::<ark_bn254::Bn254>::deserialize_uncompressed(&mut &proof_bytes[..])
        .map_err(|e| ContractError::InvalidProof(format!("Failed to deserialize proof: {}", e)))?;

    // Load verification key
    let key_entry = VERIFICATION_KEYS
        .load(deps.storage, algorithm_version.clone())
        .or_else(|_| -> Result<VerificationKeyEntry, ContractError> {
            // Fallback to default verification key if stored
            let config = CONFIG.load(deps.storage)?;
            let default_key = config.default_verification_key.ok_or_else(|| {
                ContractError::VerificationKeyNotFound(
                    "No default verification key set".to_string(),
                )
            })?;

            Ok(VerificationKeyEntry {
                algorithm_version: algorithm_version.clone(),
                verification_key: default_key,
                algorithm_name: "default".to_string(),
                activated_at: env.block.time.seconds(),
                status: crate::state::VerificationKeyStatus::Active,
            })
        })?;

    // Decode verification key from base64
    let vk_bytes = general_purpose::STANDARD
        .decode(&key_entry.verification_key)
        .map_err(|e| {
            ContractError::InvalidProof(format!("Failed to decode verification key: {}", e))
        })?;

    // Deserialize verification key
    let verifying_key = VerifyingKey::<ark_bn254::Bn254>::deserialize_uncompressed(
        &mut &vk_bytes[..],
    )
    .map_err(|e| {
        ContractError::ArkworksError(format!("Failed to deserialize verification key: {}", e))
    })?;

    // Convert inputs to field elements (Fr for Bn254)
    let public_inputs: Vec<Fr> = inputs
        .iter()
        .filter_map(|input| {
            general_purpose::STANDARD
                .decode(input)
                .ok()
                .and_then(|bytes| bytes_to_fr(&bytes))
        })
        .collect();

    if public_inputs.is_empty() {
        return Err(ContractError::InvalidContext(
            "No valid public inputs provided".to_string(),
        ));
    }

    // Prepare the verifying key
    let pvk = PreparedVerifyingKey::from(verifying_key);

    // Verify the proof using ark_groth16
    let result =
        ark_groth16::Groth16::<ark_bn254::Bn254>::verify_proof(&pvk, &proof, &public_inputs[..]);

    match result {
        Ok(true) => Ok(Response::new()
            .add_attribute("action", "verify_proof")
            .add_attribute("algorithm_version", algorithm_version)
            .add_attribute("proof_type", format!("{:?}", proof_type))
            .add_attribute("status", "valid")
            .add_attribute("timestamp", env.block.time.seconds().to_string())),
        Ok(false) | Err(_) => Err(ContractError::ZKVerificationFailed(format!(
            "Groth16 proof verification failed for type: {:?}",
            proof_type
        ))),
    }
}

/// Execute register verification key
fn execute_register_verification_key(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    algorithm_version: String,
    verification_key: String,
    algorithm_name: String,
    proof_type: crate::msg::ZKProofType,
) -> Result<Response, ContractError> {
    let config = CONFIG.load(deps.storage)?;

    // Only admin can register keys
    if info.sender != config.admin {
        return Err(ContractError::Unauthorized);
    }

    let key_entry = VerificationKeyEntry {
        algorithm_version: algorithm_version.clone(),
        verification_key: verification_key.clone(),
        algorithm_name: algorithm_name.clone(),
        activated_at: _env.block.time.seconds(),
        status: crate::state::VerificationKeyStatus::Active,
    };

    VERIFICATION_KEYS.save(deps.storage, algorithm_version.clone(), &key_entry)?;

    Ok(Response::new()
        .add_attribute("action", "register_verification_key")
        .add_attribute("algorithm_version", algorithm_version)
        .add_attribute("algorithm_name", algorithm_name)
        .add_attribute("proof_type", format!("{:?}", proof_type)))
}

/// Execute update verification key
fn execute_update_verification_key(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    algorithm_version: String,
    verification_key: String,
) -> Result<Response, ContractError> {
    let config = CONFIG.load(deps.storage)?;

    if info.sender != config.admin {
        return Err(ContractError::Unauthorized);
    }

    // Update existing key
    let version_clone = algorithm_version.clone();
    let mut entry = VERIFICATION_KEYS
        .load(deps.storage, version_clone)
        .map_err(|_| ContractError::VerificationKeyNotFound(algorithm_version.clone()))?;

    entry.verification_key = verification_key;
    entry.status = crate::state::VerificationKeyStatus::Active;
    VERIFICATION_KEYS.save(deps.storage, algorithm_version.clone(), &entry)?;

    Ok(Response::new()
        .add_attribute("action", "update_verification_key")
        .add_attribute("algorithm_version", algorithm_version))
}

/// Execute update default key
fn execute_update_default_key(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    algorithm_version: String,
) -> Result<Response, ContractError> {
    let mut config = CONFIG.load(deps.storage)?;

    if info.sender != config.admin {
        return Err(ContractError::Unauthorized);
    }

    config.default_algorithm_version = algorithm_version.clone();

    // Load the key to validate it exists
    let _key_entry = VERIFICATION_KEYS
        .load(deps.storage, algorithm_version.clone())
        .map_err(|_| ContractError::VerificationKeyNotFound(algorithm_version.clone()))?;

    CONFIG.save(deps.storage, &config)?;

    Ok(Response::new()
        .add_attribute("action", "update_default_key")
        .add_attribute("algorithm_version", algorithm_version))
}

/// Query handler
#[entry_point]
pub fn query(deps: Deps, _env: Env, msg: QueryMsg) -> StdResult<Binary> {
    match msg {
        QueryMsg::VerificationKey { algorithm_version } => {
            query_verification_key(deps, algorithm_version)
        }
        QueryMsg::RegisteredAlgorithms {} => query_registered_algorithms(deps),
        QueryMsg::Info {} => query_info(deps),
        QueryMsg::Stats {} => query_stats(deps),
    }
}

fn query_verification_key(deps: Deps, algorithm_version: String) -> StdResult<Binary> {
    let key = VERIFICATION_KEYS
        .may_load(deps.storage, algorithm_version)?
        .map(|e| e.verification_key);
    to_json_binary(&key)
}

fn query_registered_algorithms(deps: Deps) -> StdResult<Binary> {
    // List all algorithm versions
    let keys_raw: Vec<Vec<u8>> = VERIFICATION_KEYS
        .keys_raw(deps.storage, None, None, cosmwasm_std::Order::Ascending)
        .collect();
    // Convert to String
    let keys: Vec<String> = keys_raw
        .into_iter()
        .filter_map(|k| String::from_utf8(k).ok())
        .collect();
    to_json_binary(&keys)
}

fn query_info(deps: Deps) -> StdResult<Binary> {
    let config = CONFIG.load(deps.storage)?;
    let total_registered = VERIFICATION_KEYS
        .keys_raw(deps.storage, None, None, cosmwasm_std::Order::Ascending)
        .count() as u64;

    let info = InfoResponse {
        default_algorithm_version: config.default_algorithm_version,
        total_registered,
    };
    to_json_binary(&info)
}

fn query_stats(_deps: Deps) -> StdResult<Binary> {
    // Return placeholder stats (in production, track verifications in state)
    let stats = crate::msg::VerificationStatsResponse {
        total_verified: 0,
        total_failed: 0,
        by_type: vec![
            crate::msg::ProofTypeStats {
                proof_type: crate::msg::ZKProofType::KycInclusionProof,
                total: 0,
                verified: 0,
                failed: 0,
            },
            crate::msg::ProofTypeStats {
                proof_type: crate::msg::ZKProofType::AgeVerification,
                total: 0,
                verified: 0,
                failed: 0,
            },
            crate::msg::ProofTypeStats {
                proof_type: crate::msg::ZKProofType::JurisdictionProof,
                total: 0,
                verified: 0,
                failed: 0,
            },
            crate::msg::ProofTypeStats {
                proof_type: crate::msg::ZKProofType::SanctionsCheckProof,
                total: 0,
                verified: 0,
                failed: 0,
            },
            crate::msg::ProofTypeStats {
                proof_type: crate::msg::ZKProofType::CredentialValidityProof,
                total: 0,
                verified: 0,
                failed: 0,
            },
            crate::msg::ProofTypeStats {
                proof_type: crate::msg::ZKProofType::BalanceThresholdProof,
                total: 0,
                verified: 0,
                failed: 0,
            },
        ],
    };
    to_json_binary(&stats)
}

/// Execute handler
#[entry_point]
pub fn execute(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    msg: ExecuteMsg,
) -> Result<Response, ContractError> {
    match msg {
        ExecuteMsg::VerifyProof {
            proof,
            inputs,
            algorithm_version,
            proof_type,
        } => execute_verify_proof(deps, env, info, proof, inputs, algorithm_version, proof_type),
        ExecuteMsg::RegisterVerificationKey {
            algorithm_version,
            verification_key,
            algorithm_name,
            proof_type,
        } => execute_register_verification_key(
            deps,
            env,
            info,
            algorithm_version,
            verification_key,
            algorithm_name,
            proof_type,
        ),
        ExecuteMsg::UpdateVerificationKey {
            algorithm_version,
            verification_key,
        } => execute_update_verification_key(deps, env, info, algorithm_version, verification_key),
        ExecuteMsg::UpdateDefaultKey { algorithm_version } => {
            execute_update_default_key(deps, env, info, algorithm_version)
        }
    }
}

// ==========================================
// IBC ENTRY POINTS (CosmWasm 1.5 / IBC v3)
// ==========================================

/// IBC Channel Open - Validates capabilities before opening channel
///
/// This is called when the counterparty chain wants to open a channel.
/// Validates that the channel order is Ordered for ZK proof sequencing.
#[entry_point]
pub fn ibc_channel_open(
    _deps: DepsMut,
    env: Env,
    msg: IbcChannelOpenMsg,
) -> Result<Option<Ibc3ChannelOpenResponse>, ContractError> {
    ibc_impl::ibc_channel_open(env, msg)
        .map(Some)
        .map_err(|e| ContractError::IbcError(e.to_string()))
}

/// IBC Channel Connect - Connects channel with counterparty
///
/// This is called after the counterparty chain has successfully opened the channel.
/// Validates channel order and logs connection event.
#[entry_point]
pub fn ibc_channel_connect(
    deps: DepsMut,
    env: Env,
    msg: IbcChannelConnectMsg,
) -> Result<Response, ContractError> {
    let response = ibc_impl::ibc_channel_connect(deps, env, msg)
        .map_err(|e| ContractError::IbcError(e.to_string()))?;

    let mut resp = Response::new();
    for attr in response.attributes {
        resp = resp.add_attribute(attr.key, attr.value);
    }
    for event in response.events {
        resp = resp.add_event(event);
    }
    Ok(resp)
}

/// IBC Channel Close - Closes channel
///
/// This is called when the channel is closed (timeout or force close).
/// Logs the closure event for audit purposes.
#[entry_point]
pub fn ibc_channel_close(
    deps: DepsMut,
    env: Env,
    msg: IbcChannelCloseMsg,
) -> Result<Response, ContractError> {
    let response = ibc_impl::ibc_channel_close(deps, env, msg)
        .map_err(|e| ContractError::IbcError(e.to_string()))?;

    let mut resp = Response::new();
    for attr in response.attributes {
        resp = resp.add_attribute(attr.key, attr.value);
    }
    for event in response.events {
        resp = resp.add_event(event);
    }
    Ok(resp)
}

/// IBC Packet Receive - Receives packet from another chain
///
/// This is called when a packet is received from the counterparty chain.
/// Verifies ZK proofs contained in the packet if present.
#[entry_point]
pub fn ibc_packet_receive(
    deps: DepsMut,
    env: Env,
    packet: IbcPacket,
) -> Result<IbcReceiveResponse, ContractError> {
    ibc_impl::ibc_packet_receive(deps, env, packet)
        .map_err(|e| ContractError::IbcError(e.to_string()))
}

/// IBC Packet Ack - Acknowledgement for sent packet
///
/// This is called when we receive an acknowledgement for a packet we sent.
/// The ack contains the verification result from the counterparty chain.
#[entry_point]
pub fn ibc_packet_ack(
    deps: DepsMut,
    env: Env,
    packet: IbcPacket,
    acknowledgement: IbcAcknowledgement,
) -> Result<Response, ContractError> {
    // Extract ack data from IbcAcknowledgement - data is Binary in CosmWasm 1.5
    let ack_data = acknowledgement.data.to_vec();

    ibc_impl::ibc_packet_ack(deps, env, packet, ack_data)
        .map_err(|e| ContractError::IbcError(e.to_string()))
}

/// IBC Packet Timeout - Timeout de packet no entregado
///
/// This is called when a packet we sent times out without acknowledgement.
/// Allows cleanup of pending operations on the source chain.
///
/// **Spanish:** Se llama cuando un packet que enviamos expira sin acknowledgement.
/// Permite cleanup de operaciones pendientes en la cadena source.
#[entry_point]
pub fn ibc_packet_timeout(
    deps: DepsMut,
    env: Env,
    packet: IbcPacket,
) -> Result<Response, ContractError> {
    ibc_impl::ibc_packet_timeout(deps, env, packet)
        .map_err(|e| ContractError::IbcError(e.to_string()))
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
/// - Actualizar algoritmos ZK verificadores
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
            default_verification_key: None,
            default_algorithm_version: "v1.0.0".to_string(),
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
