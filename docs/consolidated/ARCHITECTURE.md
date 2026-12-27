# AEGIS Cosmos - Architecture Documentation

## Executive Summary

AEGIS Cosmos is a production-ready decentralized identity and compliance verification network built on the Cosmos SDK. It implements a "Web3 OAuth2" pattern that enables institutions to verify identities and compliance status through Zero-Knowledge Proofs while protecting sensitive user data.

## System Architecture

### Multi-Layer Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                    CLIENT LAYER                                  │
│  Next.js 15 + React 19 | Multi-Wallet Support                   │
├─────────────────────────────────────────────────────────────────┤
│  IDENTITY LAYER                                                  │
│  • identity-registry    - Decentralized DID registry            │
│  • credential-issuer    - W3C Verifiable Credential issuance    │
│  • revocation-registry  - Credential revocation tracking        │
│  • merkle-anchor        - Merkle tree generation & proofs       │
├─────────────────────────────────────────────────────────────────┤
│  PRIVACY LAYER                                                   │
│  • aegis-zk-verifier    - Groth16 proof verification (6 circuits)│
│  • aegis-nullifier      - Replay attack prevention              │
│  • aegis-pii-vault      - TEE-encrypted PII storage             │
├─────────────────────────────────────────────────────────────────┤
│  GOVERNANCE LAYER                                                │
│  • aegis-governance     - DAO with snapshot voting & timelock   │
├─────────────────────────────────────────────────────────────────┤
│  INTEROPERABILITY LAYER                                          │
│  • IBC v3 handlers        - Cross-chain with rollback           │
│  • PENDING_VERIFICATIONS  - Transaction tracking                │
│  • VERIFICATION_RESULTS   - Audit trail storage                 │
└─────────────────────────────────────────────────────────────────┘
```

## Core Contracts

### Identity Layer Contracts

#### 1. Identity Registry
- **Path:** `contracts/cosmos/identity-registry/`
- **Purpose:** Decentralized DID registry for institutional wallets
- **Tests:** 6 passing
- **Key Features:**
  - Register identities with DID, role, verification level, status
  - Query identities by wallet or DID
  - Update identity profiles
  - Migrate entry point for upgrades

#### 2. Credential Issuer
- **Path:** `contracts/cosmos/credential-issuer/`
- **Purpose:** Issue W3C Verifiable Credentials
- **Tests:** 4 passing
- **Key Features:**
  - Issue credentials with schema_id, subject, expiration
  - Revoke credentials with reason tracking
  - Query by subject
  - Status counts

#### 3. Revocation Registry
- **Path:** `contracts/cosmos/revocation-registry/`
- **Purpose:** Track credential revocations
- **Tests:** 1 passing
- **Key Features:**
  - Record revocations
  - Query revocation status
  - Count revocations

#### 4. Merkle Anchor
- **Path:** `contracts/cosmos/merkle-anchor/`
- **Purpose:** Merkle tree generation and proof verification
- **Tests:** 5 passing
- **Key Features:**
  - Add 32-byte leaves
  - Generate Merkle roots
  - Verify inclusion proofs
  - Query root history

### Privacy Layer Contracts

#### 5. ZK Verifier
- **Path:** `contracts/cosmos/aegis-zk-verifier/`
- **Purpose:** Verify Groth16 proofs for privacy-preserving compliance
- **Tests:** 1 passing
- **6 ZK Circuits:**
  1. KycInclusionProof - Identity membership
  2. AgeVerification - Age >= 18 without DOB
  3. JurisdictionProof - Approved jurisdiction
  4. SanctionsCheckProof - OFAC/AML verification
  5. CredentialValidityProof - Valid credential
  6. BalanceThresholdProof - RWA balance check
- **IBC Integration:** Full v3 with rollback

#### 6. Nullifier
- **Path:** `contracts/cosmos/aegis-nullifier/`
- **Purpose:** Prevent replay attacks on ZK proofs
- **Tests:** 1 passing

#### 7. PII Vault
- **Path:** `contracts/cosmos/aegis-pii-vault/`
- **Purpose:** TEE-encrypted PII storage
- **Tests:** 3 passing
- **Features:**
  - Enclave attestation
  - Decryption policies
  - Key registration

### Governance Layer

#### 8. Governance
- **Path:** `contracts/cosmos/aegis-governance/`
- **Purpose:** DAO governance with weighted voting
- **Tests:** 1 passing
- **Features:**
  - Snapshot-based voting power
  - Quorum requirements
  - Timelock execution
  - Veto mechanism

## Technology Stack

### Backend
- **CosmWasm 1.5:** Smart contract platform
- **Rust 2021 Edition:** Contract implementation
- **Arkworks 0.5:** Zero-Knowledge cryptography
- **Groth16 on BN254:** Proof verification

### Frontend (Optional)
- **Next.js 15:** React framework
- **React 19:** UI library
- **WAGMI:** Wallet integration

### Infrastructure
- **Cosmos SDK:** Blockchain framework
- **IBC v3:** Cross-chain messaging
- **Prometheus:** Metrics collection
- **Grafana:** Visualization

## Design Principles

### 1. Privacy by Design
- No PII stored on-chain in plaintext
- Zero-Knowledge proofs verify compliance without revealing data
- TEE encryption for sensitive operations

### 2. Trust Minimization
- Cross-chain verification via IBC without trusted operators
- Merkle proofs verifiable on any chain
- IBC rollback on timeouts

### 3. Secure Upgradability
- All contracts implement `migrate` entry point
- Governance-controlled upgrades
- State preservation during migrations

### 4. Compliance Enforcement
- Token transfers require valid compliance proof
- Revocation tracking for all credentials
- Integration with AML/KYC screening

## State Machine

```
Identity Flow:
┌────────────┐    ┌──────────────┐    ┌──────────────┐
│  User      │───>│ KYC Provider │───>│ AEGIS Cosmos │
│  Wallet    │    │  (Off-chain) │    │  (Identity)  │
└────────────┘    └──────────────┘    └──────────────┘
                              │
                              ▼
                    1. KYC Documents Submitted
                    2. Validation & Verification
                    3. VC Issuance + Merkle Update
                              │
                              ▼
                    4. ZK Proof Generation
                    5. Compliance Verification
                    6. Token Transfer Allowed
```

## Architecture Decision Records (ADRs)

| ADR | Topic | Decision |
|-----|-------|----------|
| 001 | Runtime | CosmWasm over native Cosmos SDK |
| 002 | Sync Method | Merkle Trees over ZK for sync |
| 003 | PII Storage | Secret Network TEE integration |
| 004 | ZK Algorithm | Groth16 over PLONK |
| 005 | Cross-chain | IBC over third-party bridges |
| 006 | Development | Native without Docker |
| 007 | Credential Format | W3C Verifiable Credentials |
| 008 | Migration Strategy | Versioned migrate entry points |

See `docs/architecture/` for full ADRs.

## Security Model

### Trust Assumptions
1. SHA-256 collision resistance
2. BN254 elliptic curve hardness
3. Groth16 proof soundness
4. IBC protocol correctness
5. No 51% attacks on Cosmos chains

### Attack Mitigations
- Reentrancy: CosmWasm atomic execution
- Overflow: Checked arithmetic
- Access control: Role-based permissions
- Front-running: Block-sequenced operations
- Replay: Nullifier tracking
- Flash loans: Snapshot voting power

## Performance Characteristics

| Operation | Avg Gas | Complexity |
|-----------|---------|------------|
| Identity Register | ~85k | O(1) |
| Credential Issue | ~120k | O(1) |
| ZK Verify (KYC) | ~450k | O(n) where n=inputs |
| Merkle Proof | ~150k | O(log n) |
| IBC Packet | ~200k | O(1) |
| Governance Vote | ~60k | O(1) |

## Future Enhancements

### Phase 8+ (Planned)
- Solana RWA integration
- Enhanced ZK circuits
- Multi-signature governance
- Cross-chain identity bridging

---

*Document Version: 1.0.0 | Last Updated: January 2025*
*Authors: AEGIS Architecture Team*
