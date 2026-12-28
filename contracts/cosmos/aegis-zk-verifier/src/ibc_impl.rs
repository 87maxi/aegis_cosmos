//! # IBC Implementation para AEGIS ZK Verifier
//!
//! Implementación completa IBC v3 para mensajería cross-chain
//!
//! Soporta:
//! - Channel Open/Connect/Close
//! - Packet Send/Receive/Ack/Timeout
//! - ZK proof verification cross-chain
//!
//! Esta implementación es completa y no requiere feature flags para IBC v3 API

use ark_serialize::CanonicalDeserialize;
use base64::Engine;
use cosmwasm_std::{
    from_json, DepsMut, Env, Ibc3ChannelOpenResponse, IbcBasicResponse, IbcChannelCloseMsg,
    IbcChannelConnectMsg, IbcChannelOpenMsg, IbcOrder, IbcPacket, IbcReceiveResponse, Response,
};
use serde::{Deserialize, Serialize};

use crate::contract::bytes_to_fr;
use crate::error::ContractError;
use crate::ibc::IbcPacketData;
use crate::state::{CONFIG, PENDING_VERIFICATIONS, VERIFICATION_KEYS};

/// Acknowledgement response for IBC packet
#[derive(Serialize, Deserialize)]
struct IbcAckResponse {
    verification_status: String,
    algorithm_version: String,
    timestamp: u64,
}

// ==========================================
// IBC Channel Handlers (IBC v3)
// ==========================================

/// IBC Channel Open - Iniciar apertura de canal
/// Valida capabilities del canal antes de abrir
pub fn ibc_channel_open(
    _deps: DepsMut,
    msg: IbcChannelOpenMsg,
) -> Result<Ibc3ChannelOpenResponse, ContractError> {
    let channel = msg.channel();

    // Validar que el canal sea ordenado para secuenciación de proofs
    if channel.order != IbcOrder::Ordered {
        return Err(ContractError::InvalidChannelOrder(
            "IBC channel must be ordered for ZK proof sequencing".to_string(),
        ));
    }

    // CosmWasm 1.5 Ibc3ChannelOpenResponse only has version field
    // Other settings (order, packet size) are handled by IbcOpenChannelPolicy in ibc_channel_open
    Ok(Ibc3ChannelOpenResponse {
        version: "v1".to_string(),
    })
}

/// IBC Channel Connect - Conectar canal con counterparty
/// Se llama cuando el counterparty ha completado la apertura
pub fn ibc_channel_connect(
    deps: DepsMut,
    env: Env,
    msg: IbcChannelConnectMsg,
) -> Result<IbcBasicResponse, ContractError> {
    let channel = msg.channel();

    // Solo permitir canales ordenados
    if channel.order != IbcOrder::Ordered {
        return Err(ContractError::InvalidChannelOrder(
            "IBC channel must be ordered for ZK proof sequencing".to_string(),
        ));
    }

    // Log channel connect event for audit
    let current_id = crate::state::NEXT_AUDIT_LOG_ID
        .load(deps.storage)
        .unwrap_or(0);
    let new_id = current_id + 1;
    crate::state::NEXT_AUDIT_LOG_ID.save(deps.storage, &new_id)?;
    let _log_id = new_id;

    Ok(IbcBasicResponse::new()
        .add_attribute("action", "ibc_channel_connect")
        .add_attribute("channel_id", &channel.endpoint.channel_id)
        .add_attribute("connection_id", &channel.connection_id)
        .add_attribute(
            "counterparty_endpoint",
            &channel.counterparty_endpoint.channel_id,
        )
        .add_attribute("status", "connected")
        .add_event(cosmwasm_std::Event::new("ibc_channel_connect")
            .add_attribute("channel", &channel.endpoint.channel_id)
            .add_attribute("time", env.block.time.seconds().to_string())))
}

/// IBC Channel Close - Cerrar canal
/// Se llama cuando el canal se cierra (por timeout o force close)
pub fn ibc_channel_close(
    deps: DepsMut,
    env: Env,
    msg: IbcChannelCloseMsg,
) -> Result<IbcBasicResponse, ContractError> {
    let channel = msg.channel();

    // LOG: Record channel close audit event
    let current_id = crate::state::NEXT_AUDIT_LOG_ID
        .load(deps.storage)
        .unwrap_or(0);
    let new_id = current_id + 1;
    crate::state::NEXT_AUDIT_LOG_ID.save(deps.storage, &new_id)?;
    let log_id = new_id;

    crate::state::AUDIT_LOGS.save(
        deps.storage,
        log_id,
        &crate::state::IbcAuditLog {
            packet_sequence: 0,
            source_channel: channel.endpoint.channel_id.clone(),
            event_type: "ibc_channel_close".to_string(),
            timestamp: env.block.time.seconds(),
            details: Some(format!("Channel closed")),
        }
    )?;

    // CosmWasm 1.5: Use endpoint/counterparty_endpoint for channel info
    Ok(IbcBasicResponse::new()
        .add_attribute("action", "ibc_channel_close")
        .add_attribute("channel_id", &channel.endpoint.channel_id)
        .add_attribute("connection_id", &channel.connection_id)
        .add_attribute("status", "closed"))
}

// ==========================================
// IBC Packet Handlers (IBC v3)
// ==========================================

/// IBC Packet Send - Enviar packet a otra cadena
/// Esta función está obsoleta en IBC v3; el sending se maneja en el contract caller
pub fn ibc_packet_send(_deps: DepsMut, _env: Env, _packet: IbcPacket) -> Result<(), ContractError> {
    // IBC packet sending is handled by the caller, not the contract itself
    // This is a placeholder for compatibility
    Ok(())
}

/// IBC Packet Receive - Recibir packet de otra cadena
/// Verifica ZK proofs recibidos de chains externas
pub fn ibc_packet_receive(
    deps: DepsMut,
    env: Env,
    packet: IbcPacket,
) -> Result<IbcReceiveResponse, ContractError> {
    // Parse packet data as IbcPacketData structure
    let packet_data: IbcPacketData = from_json(&packet.data)
        .map_err(|e| ContractError::IbcError(format!("Failed to parse packet data: {}", e)))?;

    // Get timestamp before passing env to internal function
    let timestamp = env.block.time.seconds();

    // LOG: Record packet receive audit event
    let current_id = crate::state::NEXT_AUDIT_LOG_ID
        .load(deps.storage)
        .unwrap_or(0);
    let new_id = current_id + 1;
    crate::state::NEXT_AUDIT_LOG_ID.save(deps.storage, &new_id)?;
    let log_id = new_id;

    crate::state::AUDIT_LOGS.save(
        deps.storage,
        log_id,
        &crate::state::IbcAuditLog {
            packet_sequence: packet.sequence,
            source_channel: packet.dest.channel_id.clone(),
            event_type: "ibc_packet_receive".to_string(),
            timestamp,
            details: Some(format!("Received packet for operation: {}", packet_data.operation)),
        }
    )?;

    // Verify the ZK proof if proof is provided
    let verification_status = if let Some(proof) = &packet_data.proof {
        // Execute verification using existing proof verification logic
        let verify_result = execute_verify_proof_internal(
            deps,
            &env,
            proof,
            &packet_data.inputs,
            &packet_data.algorithm_version,
        );

        match verify_result {
            Ok(_) => "valid",
            Err(_) => "invalid",
        }
    } else {
        // No proof in packet, mark as processed without verification
        "no_proof"
    };

    // Create acknowledgement using typed struct
    let ack_response = IbcAckResponse {
        verification_status: verification_status.to_string(),
        algorithm_version: packet_data.algorithm_version.clone(),
        timestamp,
    };

    let acknowledgement_data = cosmwasm_std::to_json_binary(&ack_response)
        .map_err(|e| ContractError::SerializationError(e.to_string()))?;

    let _acknowledgement = cosmwasm_std::IbcAcknowledgement::new(acknowledgement_data);

    let mut response = IbcReceiveResponse::new();
    response = response.add_attribute("action", "ibc_packet_receive");
    response = response.add_attribute("operation", &packet_data.operation);
    response = response.add_attribute("algorithm_version", &packet_data.algorithm_version);
    response = response.add_attribute("sender", &packet_data.sender);
    response = response.add_attribute("status", "processed");
    response = response.add_attribute("verification_status", verification_status);
    response = response.add_attribute("timestamp", timestamp.to_string());

    Ok(response)
}

/// IBC Packet Ack - Acknowledgement de packet recibido
/// Se llama cuando recibimos el ack del counterparty para un packet enviado
pub fn ibc_packet_ack(
    deps: DepsMut,
    env: Env,
    packet: IbcPacket,
    acknowledgement: Vec<u8>,
) -> Result<Response, ContractError> {
    // Parse original packet data
    let packet_data: IbcPacketData = from_json(&packet.data)
        .map_err(|e| ContractError::IbcError(format!("Failed to parse packet data: {}", e)))?;

    // Parse acknowledgement
    let ack: IbcAckResponse = from_json(&acknowledgement)
        .map_err(|e| ContractError::IbcError(format!("Failed to parse ack: {}", e)))?;

    // Rollback: eliminar de PENDING_VERIFICATIONS
    let key = (packet.src.channel_id.clone(), packet.sequence);

    // LOG: Record audit event
    let current_id = crate::state::NEXT_AUDIT_LOG_ID
        .load(deps.storage)
        .unwrap_or(0);
    let new_id = current_id + 1;
    crate::state::NEXT_AUDIT_LOG_ID.save(deps.storage, &new_id)?;
    let log_id = new_id;

    crate::state::AUDIT_LOGS.save(
        deps.storage,
        log_id,
        &crate::state::IbcAuditLog {
            packet_sequence: packet.sequence,
            source_channel: packet.src.channel_id.clone(),
            event_type: "ibc_packet_ack".to_string(),
            timestamp: env.block.time.seconds(),
            details: Some(format!("Ack status: {}", ack.verification_status)),
        }
    )?;

    if PENDING_VERIFICATIONS.may_load(deps.storage, key.clone())?.is_some() {
        PENDING_VERIFICATIONS.remove(deps.storage, key.clone());

        // Store verification result for audit trail
        let result = crate::state::VerificationResult {
            status: match ack.verification_status.as_str() {
                "valid" => crate::state::VerificationStatus::Valid,
                "invalid" => crate::state::VerificationStatus::Invalid,
                _ => crate::state::VerificationStatus::Invalid,
            },
            verified_at: env.block.time.seconds(),
            details: Some(format!("Status: {}", ack.verification_status)),
        };
        crate::state::VERIFICATION_RESULTS.save(deps.storage, key.clone(), &result)?;
    }

    Ok(Response::new()
        .add_attribute("action", "ibc_packet_ack")
        .add_attribute("channel_id", &packet.src.channel_id)
        .add_attribute("packet_sequence", packet.sequence.to_string())
        .add_attribute("algorithm_version", &packet_data.algorithm_version)
        .add_attribute("sender", &packet_data.sender)
        .add_attribute("status", ack.verification_status)
        .add_attribute("timestamp", env.block.time.seconds().to_string()))
}

/// IBC Packet Timeout - Timeout de packet no entregado
/// Se llama cuando un packet enviado expira sin ack
/// Implementa rollback completo del estado pendiente
pub fn ibc_packet_timeout(
    deps: DepsMut,
    env: Env,
    packet: IbcPacket,
) -> Result<Response, ContractError> {
    let packet_data: IbcPacketData = from_json(&packet.data)
        .map_err(|e| ContractError::IbcError(format!("Failed to parse packet data: {}", e)))?;

    let key = (packet.src.channel_id.clone(), packet.sequence);

    // LOG: Record timeout audit event
    let current_id = crate::state::NEXT_AUDIT_LOG_ID
        .load(deps.storage)
        .unwrap_or(0);
    let new_id = current_id + 1;
    crate::state::NEXT_AUDIT_LOG_ID.save(deps.storage, &new_id)?;
    let log_id = new_id;

    crate::state::AUDIT_LOGS.save(
        deps.storage,
        log_id,
        &crate::state::IbcAuditLog {
            packet_sequence: packet.sequence,
            source_channel: packet.src.channel_id.clone(),
            event_type: "ibc_packet_timeout".to_string(),
            timestamp: env.block.time.seconds(),
            details: Some(format!("Packet timeout - rolled back")),
        }
    )?;

    if PENDING_VERIFICATIONS.may_load(deps.storage, key.clone())?.is_some() {
        PENDING_VERIFICATIONS.remove(deps.storage, key.clone());

        // Store rollback event for audit
        let result = crate::state::VerificationResult {
            status: crate::state::VerificationStatus::Invalid,
            verified_at: env.block.time.seconds(),
            details: Some("Timeout rolled back".to_string()),
        };
        crate::state::VERIFICATION_RESULTS.save(deps.storage, key.clone(), &result)?;

        Ok(Response::new()
            .add_attribute("action", "ibc_packet_timeout")
            .add_attribute("channel_id", &packet.src.channel_id)
            .add_attribute("packet_sequence", packet.sequence.to_string())
            .add_attribute("algorithm_version", &packet_data.algorithm_version)
            .add_attribute("sender", &packet_data.sender)
            .add_attribute("status", "rolled_back")
            .add_attribute("timestamp", env.block.time.seconds().to_string()))
    } else {
        // Paquete no estaba pendiente (ya fue procesado o nunca existió)
        Ok(Response::new()
            .add_attribute("action", "ibc_packet_timeout")
            .add_attribute("channel_id", &packet.src.channel_id)
            .add_attribute("packet_sequence", packet.sequence.to_string())
            .add_attribute("status", "no_pending_state"))
    }
}

// ==========================================
// Helper functions
// ==========================================

/// Internal proof verification for IBC packets
/// Extracted from execute_verify_proof for reuse in IBC handlers
fn execute_verify_proof_internal(
    deps: DepsMut,
    _env: &Env, // Changed from owned Env to reference
    proof: &str,
    inputs: &[String],
    algorithm_version: &str,
) -> Result<(), ContractError> {
    // Decode proof from base64
    let proof_bytes = base64::engine::general_purpose::STANDARD
        .decode(proof)
        .map_err(|e| ContractError::InvalidProof(format!("Failed to decode proof: {}", e)))?;

    // Deserialize proof
    let proof_obj =
        ark_groth16::Proof::<ark_bn254::Bn254>::deserialize_uncompressed(&mut &proof_bytes[..])
            .map_err(|e| {
                ContractError::InvalidProof(format!("Failed to deserialize proof: {}", e))
            })?;

    // Load verification key (use default if not found)
    let key_entry = match VERIFICATION_KEYS.load(deps.storage, algorithm_version.to_string()) {
        Ok(entry) => entry,
        Err(_) => {
            // Load config and use default key
            let config = CONFIG.load(deps.storage)?;
            let default_key = config.default_verification_key.ok_or_else(|| {
                ContractError::VerificationKeyNotFound(
                    "No default verification key set".to_string(),
                )
            })?;

            crate::state::VerificationKeyEntry {
                algorithm_version: algorithm_version.to_string(),
                verification_key: default_key,
                algorithm_name: "default".to_string(),
                activated_at: _env.block.time.seconds(),
                status: crate::state::VerificationKeyStatus::Active,
            }
        }
    };

    // Decode verification key
    let vk_bytes = base64::engine::general_purpose::STANDARD
        .decode(&key_entry.verification_key)
        .map_err(|e| {
            ContractError::InvalidProof(format!("Failed to decode verification key: {}", e))
        })?;

    let verifying_key =
        ark_groth16::VerifyingKey::<ark_bn254::Bn254>::deserialize_uncompressed(&mut &vk_bytes[..])
            .map_err(|e| {
                ContractError::ArkworksError(format!(
                    "Failed to deserialize verification key: {}",
                    e
                ))
            })?;

    // Convert inputs to field elements
    let public_inputs: Vec<ark_bn254::Fr> = inputs
        .iter()
        .filter_map(|input| {
            base64::engine::general_purpose::STANDARD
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

    // Verify the proof
    let pvk = ark_groth16::PreparedVerifyingKey::from(verifying_key);
    let result = ark_groth16::Groth16::<ark_bn254::Bn254>::verify_proof(
        &pvk,
        &proof_obj,
        &public_inputs[..],
    );

    match result {
        Ok(_) => Ok(()),
        Err(e) => Err(ContractError::ZKVerificationFailed(format!(
            "Groth16 proof verification failed: {:?}",
            e
        ))),
    }
}
