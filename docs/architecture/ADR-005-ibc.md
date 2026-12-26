# ADR-005: IBC sobre Puentes Terceros para Cross-Chain

## State

**Status:** Accepted  
**Date:** 2026-12-27  
**Authors:** AEGIS Architecture Team

---

## Context

Para lograr interoperabilidad cross-chain entre Cosmos y otras blockchains (Solana, EVM), necesitamos un mecanismo de comunicación que sea:

1. **Trust-minimized**: Sin depender de un oráculo centralizado
2. **Reliable**: Manejar timeouts, retransmissions, y state consistency
3. **Cost-effective**: Minimizar costos de operación
4. **Auditable**: Todo el state transfer visible y verificable

### Alternativas de Cross-Chain Consideradas

#### Opción A: IBC (Inter-Blockchain Communication)
- Protocolo nativo del ecosistema Cosmos
- **Ventajas**: Trust-minimized, state verified, timeout handling
- **Desventajas**: Solo chains compatibles con IBC (Cosmos, Osmosis, etc.)
- **Maturity**: Production (100+ chains)

#### Opción B: Puente de Confianza (Trusted Bridge)
- Multi-sig o federated relayer
- **Ventajas**: Funciona con cualquier chain
- **Desventajas**: Introduce trust assumption centralizado
- **Maturity**: Common pero risk (many bridge hacks)

#### Opción C: Liquidity Bridge
- Liquidity pools en ambas chains
- **Ventajas**: Simple, fast
- **Desventajas**: Liquidity fragmentation, impermanent loss
- **Maturity**: Production (Wormhole, Axelar)

#### Opción D: Merkle Proof Bridge
- State sync via Merkle proofs
- **Ventajas**: Trust-minimized, verificable
- **Desventajas**: Relayer necesario para entregar proofs
- **Maturity**: Growing (LayerZero, Hyperlane)

---

## Decision

**Se adopta IBC como protocolo principal de cross-chain communication, complementado con Merkle Proof Bridge para chains no-IBC.**

### Justificación

1. **Native to Cosmos Ecosystem**
   - IBC es parte del spec de Cosmos SDK
   - `ibc-go` library disponible para toda chain Cosmos
   - Relayers existents (ICS-004 compliant)

2. **Trust-Minimized Design**
   - State verificable vía light clients
   - No trusted parties (verificado criptográficamente)
   - Timeout handling nativo para failed transfers

3. **Production Ready**
   - 100+ chains conectadas
   - Billions de USD transferidos
   - Time-tested (operating since 2020)

4. **Complemento con Merkle Proofs**
   - Para chains sin IBC (Solana, EVM)
   - Relayer entrega Merkle proofs
   - Verificado on-chain por consumer contract

### Arquitectura de Integración

```
┌─────────────────────────────────────────────────────────────────┐
│                      AEGIS Cosmos Hub                           │
│                    (Identity & Compliance)                      │
└───────────────┬─────────────────────────────────────────────────┘
                │
                │ IBC Packet (ZK Proof or Merkle Proof)
                │
                ▼
┌───────────────┴─────────────────────────────────────────────────┐
│                      IBC Relayer                                │
│              (Open-source relayer, e.g. dRelayer)               │
└───────────────┬─────────────────────────────────────────────────┘
                │
        ┌───────┴────────┬──────────────────┬─────────────────┐
        │                │                  │                 │
        ▼                ▼                  ▼                 ▼
┌───────────────┐ ┌───────────────┐ ┌───────────────┐ ┌──────────────┐
│  Solana RWA   │ │  Ethereum     │ │  Polygon      │ │  Future      │
│  (Merkle      │ │  (Merkle      │ │  (IBC or      │ │  Chains      │
│   Proof)      │ │   Proof)      │ │  IBC)         │ │              │
└───────────────┘ └───────────────┘ └───────────────┘ └──────────────┘
```

### Contract Integration

#### AEGIS ZK Verifier (IBC Source)
```rust
// contracts/cosmos/aegis-zk-verifier/src/ibc_impl.rs

fn ibc_packet_receive(
    deps: DepsMut,
    env: Env,
    packet: IbcPacket,
) -> Result<IbcReceiveResponse, ContractError> {
    // 1. Parse packet data
    let packet_data: ZKProofPacket = ensure_json(&packet.data)?;
    
    // 2. Verify the ZK proof or Merkle proof
    let verification_result = match packet_data.proof_type {
        ProofType::Groth16 => {
            // Verify Groth16 proof with zk-verifier contract
            verify_groth16_proof(deps, &packet_data.proof, &packet_data.public_inputs)?
        }
        ProofType::Merkle => {
            // Verify Merkle proof against current root
            verify_merkle_proof(deps, &packet_data.proof, &packet_data.root)?
        }
    };
    
    // 3. Update pending state
    if verification_result.is_valid {
        PENDING_VERIFICATIONS.save(
            deps.storage,
            packet.sequence,
            &PendingVerification {
                source_chain: packet.source_chain.clone(),
                verifier_address: packet.verifier_address.clone(),
                verified_at: env.block.time.seconds(),
                status: VerificationStatus::Verified,
            }
        )?;
    }
    
    // 4. Send acknowledgement
    let ack = IbcAcknowledgement {
        data: to_json_binary(&VerificationAck {
            success: verification_result.is_valid,
            verification_id: packet.sequence,
        })?,
    };
    
    Ok(IbcReceiveResponse::new(ack))
}

fn ibc_packet_timeout(
    deps: DepsMut,
    env: Env,
    packet: IbcPacket,
) -> Result<Response, ContractError> {
    // ✅ ROLLBACK: Clean up pending verification
    PENDING_VERIFICATIONS.remove(deps.storage, packet.sequence)?;
    
    Ok(Response::new()
        .add_attribute("action", "ibc_packet_timeout")
        .add_attribute("sequence", packet.sequence.to_string())
        .add_attribute("reason", "timeout"))
}
```

#### Consumer Contract (Solana/EVM)
```rust
// contracts/merkle-consumer/src/contract.sol (pseudo-Solidity)

function verifyAndExecute(
    bytes32[] memory proof,
    bytes32 leaf,
    bytes32 root,
    bytes calldata verificationData
) external {
    // 1. Verify Merkle proof
    require(verifyMerkleProof(leaf, proof, root), "Invalid proof");
    
    // 2. Verify root is current/valid
    require(
        merkleRootManager.currentRoot() == root,
        "Invalid root"
    );
    
    // 3. Execute action
    identityRegistry.enroll(leaf, verificationData);
    
    // 4. Emit event
    emit IdentityEnrolled(leaf, msg.sender, block.timestamp);
}
```

---

## Consequences

### Positives

- **Trust-Minimized**: IBC light clients verifican state criptográficamente
- **Timeout Handling**: Nativo en IBC, limpia pending states
- **Interoperability**: 100+ chains con IBC + Merkle para resto
- **Reliability**: Multiple relayers, redundant paths
- **Security**: No single point of failure

### Negatives

- **Relayer Dependency**: Necesidad de relayers operando
- **Latency**: IBC timeout ~30-60 minutos (conservative)
- **Cost**: Gas fees en ambas chains
- **Complexity**: State synchronization requiere coordinación

### Mitigation Strategies

1. **Multiple Relayers**: Deploy multiple relayers para redundancy
2. **Timeout Tuning**: Balance entre latency y reliability
3. **Monitoring**: Alertas para relayers down o stuck packets
4. **Emergency Pause**: Admin function para暂停 IBC en caso de security issue

---

## References

- [IBC Specification (ICS)](https://github.com/cosmos/ibc)
- [IBC Go Implementation](https://github.com/cosmos/ibc-go)
- [dRelayer (Open Source)](https://github.com/informalsystems/hermes)
- [IBC Security Considerations](https://docs.cosmos.network/v0.45/ibc/overview)

---

## Appendix: IBC Packet Flow

```
Chain A (Sender)                          Chain B (Receiver)
     │                                          │
     │ 1. Send ZK Proof                           │
     │ ──────────────────────────────────────►    │
     │                                          │ 2. Packet received
     │                                          │
     │                                          │ 3. Verify proof
     │                                          │
     │                                          │ 4. Send Ack (success)
     │ ◄──────────────────────────────────────    │
     │                                          │
     │ 5. Receive Ack                            │
     │                                          │
```

**Time Estimates**:
- Packet creation: ~10-30 seconds
- Relayer propagation: ~1-5 minutes (typical)
- Verification + ack: ~10-30 seconds
- Total: ~2-10 minutes (optimal conditions)

**Timeout Setting**: Default 30-60 minutes (allows for network congestion)
