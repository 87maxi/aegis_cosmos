# AEGIS Cosmos - Integration Guide

## Overview

This guide covers cross-chain integration patterns for AEGIS Cosmos Identity Network, including Solana RWA integration and IBC connectivity.

## Cross-Chain Architecture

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

## IBC Integration

### AEGIS ZK Verifier (IBC Source)

The ZK Verifier implements full IBC v3:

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

### IBC Channel Flow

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

## Solana RWA Integration

### Integration Strategy

The AEGIS system will integrate with Solana Token-2022 for RWA (Real World Assets) compliance verification:

1. **Compliance Verification Hooks**: Solana token transfers require valid AEGIS compliance proof
2. **Merkle Root Synchronization**: Cosmos Merkle root synced to Solana for identity verification
3. **Cross-Chain Credential Verification**: Solana programs verify AEGIS credentials via Merkle proofs

### Solana Program Structure

```rust
// programs/aegis-compliance-solana/src/processor.rs

pub fn verify_compliance(
    ctx: Context<ComplianceCheck>,
    proof_data: Com proof,
) -> Result<(), ProgramError> {
    // 1. Verify Merkle proof against Cosmos root
    let root = merkle_root::get_current_root(&ctx.accounts.program_account)?;
    verify_merkle_proof(&proof_data.leaf, &proof_data.siblings, &root)?;

    // 2. Verify ZK proof if present
    if let Some(zk_proof) = &proof_data.zk_proof {
        aegis_zk_verifier::verify_proof(zk_proof)?;
    }

    // 3. Update compliance state
    compliance_state::update_state(
        &mut ctx.accounts.compliance_state,
        &ctx.accounts.user_wallet,
        ComplianceStatus::Verified,
    )?;

    Ok(())
}
```

### Deployment Steps

#### 1. Deploy Solana Program

```bash
# Build Solana program
solana-build --program aegis-compliance-solana

# Deploy to Solana devnet
solana-deploy --program-id <program_id> --url devnet

# Verify deployment
solana-verify --program-id <program_id>
```

#### 2. Configure Merkle Root Sync

```rust
// scripts/sync-merkle-root.ts

import { Connection, PublicKey } from '@solana/web3.js';
import { MerkleTree } from 'merkletreejs';

async function syncRoot() {
    const cosmosRpc = 'https://cosmos-rpc.aegis.network';
    const solanaRpc = 'https://api.devnet.solana.com';

    // 1. Fetch current Merkle root from Cosmos
    const rootData = await fetch(cosmosRpc + '/merkle-anchor/root').json();
    
    // 2. Update Solana program state
    const program = new PublicKey('<aegis_compliance_program>');
    const rootAccount = new PublicKey('<merkle_root_account>');

    const transaction = new Transaction()
        .add(
            SystemProgram.programID,
            {
                root: rootData.root,
                height: rootData.height,
            }
        );

    await sendTransaction(transaction, solanaRpc);
}
```

#### 3. Implement Compliance Hooks

```rust
// tokens/2022-compliance/hooks.rs

pub fn on_transfer_compliance(
    accounts: TransferAccounts,
    amount: u64,
) -> Result<(), ProgramError> {
    // 1. Check if user has valid compliance proof
    let compliance = compliance_state::get(&accounts.user)?;
    
    if compliance.status != ComplianceStatus::Verified {
        return Err(ProgramError::Custom(1001)); // Non-compliant user
    }

    // 2. Check if credential is revoked
    let credential_revoked = revocation_check::verify(&accounts.user)?;
    if credential_revoked {
        return Err(ProgramError::Custom(1002)); // Revoked credential
    }

    Ok(())
}
```

## EVM Integration

### Ethereum Smart Contract

```solidity
// contracts/AEGISComplianceVerifier.sol

contract AEGISComplianceVerifier {
    bytes32 public currentMerkleRoot;
    mapping(bytes32 => bool) public verifiedCredentials;

    function verifyAndEnroll(
        bytes32[] memory proof,
        bytes32 leaf,
        bytes calldata verificationData
    ) external {
        // 1. Verify Merkle proof
        require(verifyMerkleProof(leaf, proof, currentMerkleRoot), "Invalid proof");

        // 2. Check if already verified
        require(!verifiedCredentials[leaf], "Already verified");

        // 3. Verify additional ZK proof if present
        // (Parse verificationData and call ZK verifier)

        // 4. Mark as verified
        verifiedCredentials[leaf] = true;

        // 5. Emit event
        emit IdentityEnrolled(leaf, msg.sender, block.timestamp);
    }

    function updateMerkleRoot(bytes32 newRoot) external {
        require(msg.sender == admin, "Unauthorized");
        currentMerkleRoot = newRoot;
        emit MerkleRootUpdated(newRoot, block.timestamp);
    }

    function verifyMerkleProof(
        bytes32 leaf,
        bytes32[] memory proof,
        bytes32 root
    ) internal pure returns (bool) {
        return MerkleProof.verify(proof, leaf, root);
    }
}
```

## Security Considerations

### Cross-Chain Security

1. **Proof Verification**: Always verify proofs on-chain, never trust relayers
2. **Timeout Handling**: Implement proper rollback for failed IBC packets
3. **Reentrancy Protection**: Use checks-effects-interactions pattern
4. **Rate Limiting**: Prevent spam attacks on verification endpoints

### Key Security Measures

| Area | Control | Status |
|------|---------|--------|
| Cryptographic | Arkworks 0.5, BN254 | ✅ Patched |
| Smart Contract | thiserror, strict patterns | ✅ Audited |
| IBC | Ordered channels, rollback | ✅ Tested |
| Governance | Snapshot, timelock | ✅ Implemented |
| Monitoring | Prometheus alerts | ✅ Configured |

## Testing

### Integration Test Scenarios

1. **IBC Proof Verification**: Send ZK proof via IBC, verify on receiving chain
2. **Merkle Root Sync**: Sync Merkle root from Cosmos to Solana/EVM
3. **Credential Verification**: Verify credential across multiple chains
4. **Revocation Check**: Check revocation status cross-chain
5. **Timeout Handling**: Test IBC packet timeout and rollback

### Test Network Setup

```bash
# Start local Cosmos chain
./scripts/init-local.sh

# Start local Solana testnet
solana-test-validator --reset

# Deploy contracts to test networks
cargo test --workspace
solana program deploy --program-file target/deploy/aegis-compliance-solana.so
```

## Future Enhancements

### Phase 8+ (Planned)

- **Solana RWA Integration**: Full token-2022 hooks implementation
- **Enhanced ZK Circuits**: Additional privacy-preserving proofs
- **Multi-Signature Governance**: DAO with multi-sig execution
- **Cross-Chain Identity Bridging**: Universal identity standard

---

*Last Updated: January 2025*
*Version: 1.0*
*Author: AEGIS Integration Team*
