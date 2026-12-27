# AEGIS Cosmos - Architecture Decision Records (ADRs)

## Overview

This document consolidates all Architecture Decision Records (ADRs) for the AEGIS Cosmos Identity and Compliance Network.

---

## ADR-001: CosmWasm over Native Cosmos SDK

**Status:** Accepted  
**Date:** 2026-12-27  
**Authors:** AEGIS Architecture Team

### Context

The Cosmos ecosystem provides two main approaches for building business logic:

1. **Native Cosmos SDK (Go)**: Contracts written in Go, compiled as part of the daemon
2. **CosmWasm (Rust)**: WebAssembly contracts compiled and executed in a sandbox

### Alternatives Considered

- Native Cosmos SDK with modules in Go
- Inter-blockchain Communication (IBC) with logic in chain-specific modules
- Other multi-VM blockchains like Polkadot/Substrate

### Decision

**Adopt CosmWasm (Rust/Wasm) as the primary execution layer for all AEGIS contracts.**

### Justification

1. **Security by Sandboxing**
   - Wasm executes code in isolated sandbox, prevents node crashes
   - Precise gas metering to prevent DoS operations
   - No risk of memory leaks or panics affecting consensus

2. **Native Upgradability**
   - CosmWasm includes `migrate` entry point in spec
   - Migrations without downtime, preserving state
   - Security updates without hard forks

3. **Portability**
   - Same codebase for different chains in Cosmos ecosystem
   - Native IBC interoperability
   - Established tools: `cosmwasm-std`, `cw-multi-test`, `cosmwasm-schema`

4. **Mature Ecosystem**
   - `cw-plus` with proven standards (CW20, CW721, CW4, etc.)
   - Robust testing tools
   - Active community and security audits

5. **Adequate Performance**
   - Optimized Wasm compilation
   - Execution ~10-20x slower than native Go, but sufficient for compliance/identity logic
   - Gas limits prevent expensive operations

### Consequences

#### Positives

- **Developer Experience**: Excellent Rust tooling (cargo, clippy, rustfmt)
- **Security**: Wasm sandbox + gas metering
- **Upgradability**: Native migrate entry point
- **Interoperability**: IBC, cross-chain queries
- **Ecosystem**: cw-utils, cw-storage-plus, cw-multi-test

#### Negatives

- **Learning Curve**: Rust not as accessible as Go for some developers
- **Performance**: Wasm is slower than native Go (~10-20x)
- **Debugging**: Less clear stack traces in Wasm errors
- **Tooling Overhead**: Need for wasm32-unknown-unknown target

### Future Considerations

- If performance becomes critical, consider **precompiles** (Wasm calls native Go modules)
- For computationally intensive modules, use **off-chain computation + ZK proofs**
- Monitor evolution of **CosmWasm 2.0** and performance improvements

---

## ADR-002: Merkle Trees over ZK for Cross-Chain Sync

**Status:** Accepted  
**Date:** 2026-12-27  
**Authors:** AEGIS Architecture Team

### Context

To synchronize identity state between Cosmos and other chains (Solana, EVM), we need a mechanism that allows:

1. **Verifiable inclusion proofs**: Any chain can verify that an identity is in Cosmos state
2. **Trustless verification**: Cryptographically secure without trusted oracles
3. **Efficiency**: Proofs should be small and quickly verifiable
4. **Privacy**: Reveal only what's necessary (yes/no verification)

### Alternatives Considered

#### Option A: Centralized Oracles
- Trusted relayer reads Cosmos state and publishes to another chain
- **Problem**: Introduces single point of trust

#### Option B: Direct IBC
- Use IBC to synchronize complete state
- **Problem**: Expensive, complex, requires permanent relayer

#### Option C: ZK Proofs (Zero-Knowledge)
- Generate Groth16 proof of inclusion in Merkle Tree
- **Advantage**: Trustless, small proof (~288 bytes), verifies in < 5ms
- **Disadvantage**: Complex implementation

#### Option D: Simple Merkle Proofs
- Publish Merkle path (siblings) to another chain
- **Advantage**: Simple, no ZK overhead
- **Disadvantage**: Larger proof (O(log n)), verifies in O(log n) operations

### Decision

**Adopt Merkle Trees with verification via simple Merkle Proofs for cross-chain synchronization.**

### Justification

1. **Optimal Complexity-Efficiency Balance**
   - For N = 10,000 identities: proof size ≈ 4KB (128 siblings × 32 bytes)
   - Verification: 128 hash operations (SHA256)
   - Total gas on EVM: ~50,000 gas (acceptable)
   - Total gas on Solana: ~10,000 units (acceptable)

2. **Implementation Simplicity**
   - No complex ZK circuits required
   - Verifiable on any chain (cosmwasm_std, Solana program, EVM smart contract)
   - Easy to audit

3. **Efficient Off-Chain Generation**
   - Merkle root generated on-chain every N blocks
   - Off-chain relayer generates proofs and delivers to consumers
   - Low marginal cost per proof generated

4. **Compatible with Future ZK**
   - Merkle Tree structure base for future ZK circuits
   - If performance becomes critical, migrate to Groth16 proofs
   - Backward compatible

### Future Considerations

1. **Migration to ZK**: If proof size becomes critical:
   - Use `ark-groth16` to generate inclusion proofs
   - Contract `aegis-zk-verifier` already supports Groth16
   - Backward compatible with Merkle proofs

2. **Batch Proofs**: If many consumers query:
   - Generate batch proofs once and distribute
   - Optimize tree height for depth vs width balance

3. **On-Chain Verification**: For high-security scenarios:
   - Contract relayer generates proofs automatically every N blocks
   - Publish proofs on-chain for direct queries

---

## ADR-003: Secret Network for PII Vault

**Status:** Accepted  
**Date:** 2026-12-27  
**Authors:** AEGIS Architecture Team

### Context

The AEGIS system needs to store PII (Personally Identifiable Information) securely:

- Sensitive data: Full names, addresses, official documents
- Requirements: Encryption, controlled access, GDPR/CCPA compliance
- Constraint: No PII in plaintext on-chain

### Problem with Current `aegis-pii-vault`

The current contract claims to use TEE (Trusted Execution Environment) but:
- Does not make real calls to an enclave
- Data stored in Wasm state (visible on blockchain)
- Creates "false sense of security"

### Alternatives Considered

#### Option A: Native Secret Network
- Use Secret Network as specialized privacy chain
- Data encrypted with enclave keys (SECR)
- **Advantage**: Proven TEE in production, mature, integrated with CosmWasm
- **Disadvantage**: Additional chain, operational costs

#### Option B: Own Enclave (Intel SGX)
- Implement own enclave with Intel SGX
- Keys managed by hardware
- **Advantage**: Full control, no third-party dependency
- **Disadvantage**: Hardware cost, complexity, supply chain risk

#### Option C: Homomorphic Encryption
- Process encrypted data without decrypting
- **Advantage**: Maximum privacy, data always encrypted
- **Disadvantage**: Extremely slow performance, immature

#### Option D: Multi-Party Computation (MPC)
- Keys shared among multiple parties
- Requires collaboration to access data
- **Advantage**: No single point of failure
- **Disadvantage**: Complex, requires distributed infrastructure

### Decision

**Adopt Secret Network for PII Vault with native CosmWasm integration.**

### Justification

1. **Maturity and Production**
   - Secret Network operating on mainnet since 2019
   - Thousands of contracts deployed successfully
   - Intel SGX-based TEE proven in production

2. **Native CosmWasm Integration**
   - Same API as standard CosmWasm
   - `secret256` for enclave cryptography
   - Existing tools: `cosmwasm-std`, `cw-multi-test` (with mock)

3. **Verifiable Privacy**
   - Verifiable enclave attestations
   - Keys never leave enclave
   - Only decrypted results returned

4. **Compliance**
   - Data never exposed on-chain in plaintext
   - End-to-end encryption
   - Regular security audits

---

## ADR-004: Groth16 over BN254 for Zero-Knowledge Proofs

**Status:** Accepted  
**Date:** 2026-12-27  
**Authors:** AEGIS Architecture Team

### Context

The AEGIS system needs Zero-Knowledge proofs for:

1. **Verify compliance without revealing PII**: Prove a user is verified without exposing their data
2. **Verify Merkle Tree inclusion**: Prove an identity is in state without revealing entire tree
3. **Verify revocation**: Prove a credential has not been revoked

### ZK Alternatives Considered

#### Option A: Groth16
- Schnorr circuit for signature verification
- **Proof size**: ~288 bytes (3 curve points)
- **Verification time**: O(1) pairings
- **Setup**: Trusted setup required
- **Maturity**: Production (Zcash, Loopring)

#### Option B: PLONK
- General circuits without trusted setup
- **Proof size**: ~30-50KB
- **Verification time**: O(n) operations
- **Setup**: Universal trusted setup
- **Maturity**: Production (Aztec, Polygon)

#### Option C: STARK
- No trusted setup (post-crypto)
- **Proof size**: ~50-100KB
- **Verification time**: O(log n) hash operations
- **Setup**: No trusted setup (FRI proof)
- **Maturity**: Growing (StarkNet)

#### Option D: Bulletproofs
- No trusted setup
- **Proof size**: O(log n) KB
- **Verification time**: O(n)
- **Setup**: No trusted setup
- **Maturity**: Mature (Monero)

### Decision

**Adopt Groth16 with BN254 curve for ZK proofs in AEGIS.**

### Justification

1. **Optimal Proof Size**
   - ~288 bytes vs 30-100KB of alternatives
   - Lower gas cost for on-chain verification
   - Ideal for cross-chain communication

2. **Verification Performance**
   - O(1) pair operations (~10-50ms)
   - Compared to O(n) of STARK or PLONK
   - Critical for high-throughput scenarios

3. **Ecosystem Integration**
   - `arkworks` (Rust) has excellent Groth16 support
   - `ark-groth16`, `ark-bn254` already in dependencies
   - Compatible with CosmWasm (aegis-zk-verifier exists)

4. **Production Proven**
   - Groth16 used in Zcash, Loopring, dYdX
   - Trusted setup once, infinite proofs
   - Well-established security certificates

### Implemented ZK Circuits

1. **KycInclusionProof** - Membership in approved identities
2. **AgeVerification** - Age >= 18 without revealing DOB
3. **JurisdictionProof** - Approved jurisdiction membership
4. **SanctionsCheckProof** - Not in OFAC/AML lists
5. **CredentialValidityProof** - Valid credential without PII
6. **BalanceThresholdProof** - Minimum balance for RWA tokens

---

## ADR-005: IBC over Third-Party Bridges for Cross-Chain

**Status:** Accepted  
**Date:** 2026-12-27  
**Authors:** AEGIS Architecture Team

### Context

To achieve cross-chain interoperability between Cosmos and other blockchains (Solana, EVM), we need a communication mechanism that is:

1. **Trust-minimized**: No depending on centralized oracle
2. **Reliable**: Handle timeouts, retransmissions, and state consistency
3. **Cost-effective**: Minimize operational costs
4. **Auditable**: All state transfer visible and verifiable

### Cross-Chain Alternatives Considered

#### Option A: IBC (Inter-Blockchain Communication)
- Native protocol of Cosmos ecosystem
- **Advantages**: Trust-minimized, state verified, timeout handling
- **Disadvantages**: Only IBC-compatible chains (Cosmos, Osmosis, etc.)
- **Maturity**: Production (100+ chains)

#### Option B: Trusted Bridge
- Multi-sig or federated relayer
- **Advantages**: Works with any chain
- **Disadvantages**: Introduces centralized trust assumption
- **Maturity**: Common but risky (many bridge hacks)

#### Option C: Liquidity Bridge
- Liquidity pools on both chains
- **Advantages**: Simple, fast
- **Disadvantages**: Liquidity fragmentation, impermanent loss
- **Maturity**: Production (Wormhole, Axelar)

#### Option D: Merkle Proof Bridge
- State sync via Merkle proofs
- **Advantages**: Trust-minimized, verifiable
- **Disadvantages**: Relayer needed to deliver proofs
- **Maturity**: Growing (LayerZero, Hyperlane)

### Decision

**Adopt IBC as primary cross-chain communication protocol, complemented with Merkle Proof Bridge for non-IBC chains.**

### Justification

1. **Native to Cosmos Ecosystem**
   - IBC is part of Cosmos SDK spec
   - `ibc-go` library available for any Cosmos chain
   - Existing relayers (ICS-004 compliant)

2. **Trust-Minimized Design**
   - State verifiable via light clients
   - No trusted parties (cryptographically verified)
   - Native timeout handling for failed transfers

3. **Production Ready**
   - 100+ chains connected
   - Billions of USD transferred
   - Time-tested (operating since 2020)

4. **Complement with Merkle Proofs**
   - For non-IBC chains (Solana, EVM)
   - Relayer delivers Merkle proofs
   - Verified on-chain by consumer contract

### IBC Integration

The ZK Verifier implements full IBC v3:
- `ibc_channel_open` - Channel validation
- `ibc_channel_connect` - Connection establishment
- `ibc_packet_receive` - Cross-chain proof verification
- `ibc_packet_ack` - Acknowledgment with rollback
- `ibc_packet_timeout` - Complete state rollback

---

## ADR-006: Native Development without Docker for Tooling

**Status:** Accepted  
**Date:** 2026-12-27  
**Authors:** AEGIS Architecture Team

### Context

The AEGIS development team needs a way to test and deploy CosmWasm contracts efficiently. Two main approaches exist:

### Alternatives Considered

#### Option A: Docker/Containerized Development
- Use official `cosmwasm-node`, `wasmd` containers
- Script `docker-compose.yml` to launch complete environment
- **Advantages**: Complete isolation, reproduces production
- **Disadvantages**: Inferior performance, complex debugging, setup overhead

#### Option B: Native Development
- Install binaries directly on host machine
- `wasmd`, `cosmd`, `wasmvm` compiled locally
- **Advantages**: Optimal performance, direct debugging, less complexity
- **Disadvantages**: Requires manual setup, more dependencies on host

#### Option C: Cloud Development
- Use cloud VMs for development
- SSH + remote debugging
- **Advantages**: Consistent among developers, unlimited resources
- **Disadvantages**: Network latency, cloud costs, less control

### Decision

**Adopt native development without Docker for tooling and local development environments.**

### Justification

1. **Superior Performance**
   - Direct compilation without VM overhead
   - More precise gas metering
   - Lower latency for local transactions
   - Faster debugging (breakpoints, logs)

2. **Superior Debugging**
   - Native stack traces in console
   - Direct storage access via CLI
   - Real-time logs without container logs
   - Profiling tools (perf, pprofdirect)

3. **Simple Setup**
   - No Docker Desktop installation
   - Simple bash scripts for node startup
   - More transparent (what's running)
   - Less abstractions that fail silently

4. **Production Parity**
   - Same binary used in production
   - No behavior differences due to containerization
   - Easier to debug production issues

---

## ADR-007: W3C Verifiable Credentials (VC) Format

**Status:** Accepted  
**Date:** 2026-12-27  
**Authors:** AEGIS Architecture Team

### Context

The AEGIS system issues credentials that certify the compliance status of institutional users. We need a standardized format that:

1. **Is recognizable** by external systems (banks, exchanges, regulators)
2. **Is verifiable** cryptographically without depending on AEGIS
3. **Is privacy-preserving** (reveal only what's necessary)
4. **Is interoperable** with other decentralized identity systems

### Alternatives Considered

#### Option A: W3C Verifiable Credentials (VC)
- W3C standard for decentralized identities
- **Advantages**: International standard, multi-platform support
- **Disadvantages**: Complex, requires DID infrastructure

#### Option B: JWT (JSON Web Tokens)
- Simple format widely adopted
- **Advantages**: Simple, universal support
- **Disadvantages**: Not designed for decentralized identity, complex expiration handling

#### Option C: SSI (Self-Sovereign Identity) DIF
- Standard from Decentralized Identity Foundation
- **Advantages**: Focused on decentralized identity
- **Disadvantages**: Less adoption than W3C VC

#### Option D: Custom Binary Format
- Own binary format for efficiency
- **Advantages**: Compact, efficient
- **Disadvantages**: Proprietary, difficult to integrate

### Decision

**Adopt W3C Verifiable Credentials as the primary format for AEGIS credentials.**

### Justification

1. **International Standard**
   - W3C VC Data Model v1.1 standardized
   - Adopted by W3C, EU eIDAS, NIST
   - Widespread industry adoption (Mattr, Sovrin, etc.)

2. **Ecosystem Support**
   - Libraries in multiple languages (JS, Python, Rust)
   - Established validators and parsers
   - Testing and verification tools

3. **Privacy-Preserving**
   - Support for VC Selective Disclosure
   - Compatible with ZK proofs (VC + ZK = ZK-VC)
   - Verifiable Presentations to reveal only what's necessary

4. **Interoperability**
   - Compatible with DID (Decentralized Identifiers)
   - Support for multiple proof mechanisms
   - Integration with legacy systems via JWT wrapping

---

## ADR-008: Contract Migration Strategy

**Status:** Accepted  
**Date:** 2026-12-27  
**Authors:** AEGIS Architecture Team

### Context

CosmWasm contracts need upgrade capability without losing existing state. CosmWasm provides the `migrate` entry point, but its implementation requires careful design considerations for:

1. **Preserve critical state**: Balances, permissions, important configurations
2. **Migrate data safely**: Transform data structures between versions
3. **Validate upgrade path**: Ensure migrations are backward compatible
4. **Control who can migrate**: Admin vs governance vs anyone

### Identified Problems

#### Problem 1: `migrate` entry point without `#[entry_point]`
- **Issue**: Migrate function not marked as entry point
- **Impact**: cosmwasm-check fail, contract not migratable
- **Severity**: Critical

#### Problem 2: No migration logic between versions
- **Issue**: Migrate only updates contract version, not state
- **Impact**: Breaking state changes cannot be applied
- **Severity**: High

#### Problem 3: No permission control on migrate
- **Issue**: Any address can call migrate
- **Impact**: Security risk, unauthorized upgrades
- **Severity**: Critical

### Decision

**Adopt migration strategy with semantic versioning, admin/governance permissions, and staged migrations by version.**

### Versioning Strategy

All contracts implement:
```rust
const CONTRACT_NAME: &str = "aegis-contract-name";
const CONTRACT_VERSION: &str = "0.1.0";

// Version tracking via cw2
set_contract_version(deps.storage, CONTRACT_NAME, CONTRACT_VERSION)?;
```

### Entry Point Migrate Correct Implementation

All contracts have:
1. **Entry point marked**: `#[entry_point]` on migrate function
2. **Version validation**: Current version checked before migration
3. **Upgrade path validation**: New version must be greater than current
4. **State migration**: Version-specific migration functions
5. **Version update**: Contract version updated after migration

### Permissions and Control

Migration permissions controlled by:
- **Admin-only**: Only admin address can initiate migration
- **Governance-approved**: Migration requires governance proposal approval
- **Timelock**: 24-48 hour delay between proposal approval and execution

### Migration Testing Template

Each migration includes:
- Version validation tests
- State preservation tests
- State transformation tests
- Permission tests

---

## Summary Table

| ADR | Topic | Decision | Status |
|-----|-------|----------|--------|
| 001 | Runtime | CosmWasm over native Cosmos SDK | Accepted |
| 002 | Sync Method | Merkle Trees over ZK for sync | Accepted |
| 003 | PII Storage | Secret Network TEE integration | Accepted |
| 004 | ZK Algorithm | Groth16 over PLONK | Accepted |
| 005 | Cross-chain | IBC over third-party bridges | Accepted |
| 006 | Development | Native without Docker | Accepted |
| 007 | Credential Format | W3C Verifiable Credentials | Accepted |
| 008 | Migration Strategy | Versioned migrate entry points | Accepted |

---

*Last Updated: January 2025*
*Version: 1.0*
*Authors: AEGIS Architecture Team*
