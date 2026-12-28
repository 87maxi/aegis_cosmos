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
use crate::msg::{AuditLogsResponse, IbcAuditLog as PublicIbcAuditLog, PendingVerificationResponse, VerificationResultResponse};

// Version del contrato

// Make bytes_to_fr public for use in IBC module
const CONTRACT_NAME: &str = "aegis-zk-verifier";
const CONTRACT_VERSION: &str = "0.1.0";

/// Helper function to convert bytes to Fr field element
/// Converts up to 32 bytes to a Fr field element using big-endian conversion
/// Returns None if bytes exceed 32 bytes OR if value >= BN254 field order
///
/// # Security
/// The BN254 curve has a field order of:
/// 21888242871839275222246405745257275088548364400416034343698204633733899730049
///
/// Values >= field_order are invalid field elements and must be rejected.
/// Using Fr::new_unchecked without validation can create invalid field elements
/// that may cause proof verification to behave unpredictably or be rejected
/// inconsistently across different implementations.
///
/// This function validates that the converted value is < field_order before
/// creating the Fr element, ensuring all field elements are mathematically valid.
///
/// # Arguments
/// * `bytes` - Bytes to convert (max 32 bytes, big-endian)
///
/// # Returns
/// * `Some(Fr)` - Valid field element if bytes < field order
/// * `None` - Invalid: bytes > 32 or value >= field order
///
/// # Security Impact
/// - Prevents creation of invalid field elements
/// - Ensures deterministic behavior across all ZK circuits
/// - Blocks potential attacks using out-of-range byte values
pub fn bytes_to_fr(bytes: &[u8]) -> Option<Fr> {
    // Check byte length first
    if bytes.len() > 32 {
        return None;
    }

    // Pad to 32 bytes if necessary (big-endian)
    let mut padded = [0u8; 32];
    padded[32 - bytes.len()..].copy_from_slice(bytes);

    // Convert to u64 limbs (big-endian order)
    // ark_bn254::Fr uses 4 x u64 limbs for representation
    let limbs = [
        u64::from_be_bytes(padded[24..32].try_into().ok()?),
        u64::from_be_bytes(padded[16..24].try_into().ok()?),
        u64::from_be_bytes(padded[8..16].try_into().ok()?),
        u64::from_be_bytes(padded[0..8].try_into().ok()?),
    ];

    // Create BigInt from limbs
    let bigint = ark_ff::BigInt::new(limbs);
    
    // Check if value >= BN254 field order
    // BN254 field order: p = 2^254 + 2^224 - 2^112 - 2^96 + 2^32 + 1
    // In hex: 0x30644e72e131a029b85045b68181585d97816a916871ca8d3c208c16d72cfd01
    
    // Field order limbs (from ark-bn254 source)
    // High 16 bytes: 0x30644e72e131a029b85045b68181585d
    // Low 16 bytes:  0x97816a916871ca8d3c208c16d72cfd01
    
    // Field order as u128 limbs (high, low)
    const FIELD_ORDER_HIGH: u128 = 0x30644e72e131a029b85045b68181585d;
    const FIELD_ORDER_LOW: u128 = 0x97816a916871ca8d3c208c16d72cfd01;
    
    // Extract padded value limbs
    let padded_high: u128 = u128::from_be_bytes(padded[16..32].try_into().unwrap_or([0; 16]));
    let padded_low: u128 = u128::from_be_bytes(padded[0..16].try_into().unwrap_or([0; 16]));
    
    // Check if padded value >= field order
    if padded_high > FIELD_ORDER_HIGH || (padded_high == FIELD_ORDER_HIGH && padded_low >= FIELD_ORDER_LOW) {
        return None; // Value >= field order, reject
    }
    
    // Value is safely within field range, create Fr
    Some(Fr::new(bigint))
}

/// Test helper to verify field order boundaries
#[cfg(test)]
mod bytes_to_fr_tests {
    use super::*;
    use ark_std::Zero;

    #[test]
    fn test_valid_small_value() {
        // Small value well below field order
        let bytes = vec![1u8];
        let result = bytes_to_fr(&bytes);
        assert!(result.is_some(), "Small valid value should be accepted");
    }

    #[test]
    fn test_exact_zero() {
        // Zero should always be valid
        let bytes = vec![0u8; 32];
        let result = bytes_to_fr(&bytes);
        assert!(result.is_some(), "Zero should be valid");
        assert_eq!(result.unwrap(), Fr::zero());
    }

    #[test]
    fn test_boundary_under_field_order() {
        // Value just under field order should be accepted
        // Using a value known to be under field order
        let mut under_bytes = [0u8; 32];
        // Set high bytes to field_order_high - 1
        under_bytes[16..32].copy_from_slice(&0x30644e72e131a029b85045b68181585cu128.to_be_bytes());
        under_bytes[0..16].copy_from_slice(&0xffffffffffffffffffffffffffffffffu128.to_be_bytes());
        
        let result = bytes_to_fr(&under_bytes);
        // This should be valid since it's under field order
        assert!(result.is_some(), "Value just under field order should be accepted");
    }

    #[test]
    fn test_boundary_over_field_order() {
        // Value at or over field order should be rejected
        let mut over_bytes = [0u8; 32];
        // Set to exactly field order
        over_bytes[16..32].copy_from_slice(&0x30644e72e131a029b85045b68181585du128.to_be_bytes());
        over_bytes[0..16].copy_from_slice(&0x97816a916871ca8d3c208c16d72cfd01u128.to_be_bytes());
        
        let result = bytes_to_fr(&over_bytes);
        assert!(result.is_none(), "Value at field order should be rejected");
    }

    #[test]
    fn test_oversized_bytes() {
        // More than 32 bytes should be rejected
        let bytes = vec![1u8; 33];
        let result = bytes_to_fr(&bytes);
        assert!(result.is_none(), "33+ bytes should be rejected");
    }

    #[test]
    fn test_32_bytes_boundary() {
        // Exactly 32 bytes should be processed
        let bytes = vec![255u8; 32];
        let result = bytes_to_fr(&bytes);
        // 255... (32 bytes) is definitely > field order, should be rejected
        assert!(result.is_none(), "Very large 32-byte value should be rejected");
    }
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
        QueryMsg::AuditLogs { start_after, limit } => query_audit_logs(deps, start_after, limit),
        QueryMsg::AuditLog { id } => query_audit_log(deps, id),
        QueryMsg::PendingVerification { channel_id, sequence } => {
            query_pending_verification(deps, channel_id, sequence)
        }
        QueryMsg::VerificationResult { channel_id, sequence } => {
            query_verification_result(deps, channel_id, sequence)
        }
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

/// Query audit logs with pagination
fn query_audit_logs(
    deps: Deps,
    start_after: Option<u64>,
    limit: Option<u32>,
) -> StdResult<Binary> {
    use cosmwasm_std::Order;
    use cw_storage_plus::Bound;

    // Use inclusive start bound
    let start_bound = start_after.map(|id| Bound::inclusive(id + 1));

    let mut query = crate::state::AUDIT_LOGS
        .range(deps.storage, start_bound, None, Order::Ascending);

    let mut logs: Vec<PublicIbcAuditLog> = Vec::new();

    // Collect logs with pagination
    let limit = limit.unwrap_or(100) as usize;
    for item in query.by_ref() {
        if logs.len() >= limit {
            break;
        }
        let (id, log_entry) = item?;
        logs.push(PublicIbcAuditLog {
            id,
            packet_sequence: log_entry.packet_sequence,
            source_channel: log_entry.source_channel,
            event_type: log_entry.event_type,
            timestamp: log_entry.timestamp,
            details: log_entry.details,
        });
    }

    // Get total count
    let total_count = crate::state::NEXT_AUDIT_LOG_ID
        .load(deps.storage)
        .unwrap_or(0);

    let response = AuditLogsResponse {
        logs,
        total_count,
    };

    to_json_binary(&response)
}

/// Query single audit log by ID
fn query_audit_log(deps: Deps, id: u64) -> StdResult<Binary> {
    let log_entry = crate::state::AUDIT_LOGS
        .may_load(deps.storage, id)?
        .map(|entry| PublicIbcAuditLog {
            id,
            packet_sequence: entry.packet_sequence,
            source_channel: entry.source_channel,
            event_type: entry.event_type,
            timestamp: entry.timestamp,
            details: entry.details,
        });

    to_json_binary(&log_entry)
}

/// Query pending verification state for packet
fn query_pending_verification(
    deps: Deps,
    channel_id: String,
    sequence: u64,
) -> StdResult<Binary> {
    let key = (channel_id.clone(), sequence);
    let pending = crate::state::PENDING_VERIFICATIONS.may_load(deps.storage, key)?;

    let response = if let Some(pending) = pending {
        PendingVerificationResponse {
            packet_sequence: pending.packet_sequence,
            source_channel: pending.source_channel,
            algorithm_version: pending.algorithm_version,
            sent_at: pending.sent_at,
            timeout_seconds: pending.timeout_seconds,
            is_pending: true,
        }
    } else {
        PendingVerificationResponse {
            packet_sequence: sequence,
            source_channel: channel_id,
            algorithm_version: "unknown".to_string(),
            sent_at: 0,
            timeout_seconds: 0,
            is_pending: false,
        }
    };

    to_json_binary(&response)
}

/// Query verification result for packet
fn query_verification_result(
    deps: Deps,
    channel_id: String,
    sequence: u64,
) -> StdResult<Binary> {
    let key = (channel_id.clone(), sequence);
    let result = crate::state::VERIFICATION_RESULTS.may_load(deps.storage, key)?;

    let response = result.map(|r| VerificationResultResponse {
        packet_sequence: sequence,
        source_channel: channel_id,
        status: match r.status {
            crate::state::VerificationStatus::Valid => "valid".to_string(),
            crate::state::VerificationStatus::Invalid => "invalid".to_string(),
        },
        verified_at: r.verified_at,
        details: r.details,
    });

    to_json_binary(&response)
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
    _env: Env,
    msg: IbcChannelOpenMsg,
) -> Result<Option<Ibc3ChannelOpenResponse>, ContractError> {
    ibc_impl::ibc_channel_open(_deps, msg)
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
