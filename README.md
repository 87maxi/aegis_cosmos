# 🛡️ AEGIS - Advanced Encrypted Governance & Institutional Settlement

> **Multi-Chain RWA Tokenization Platform with Privacy-Preserving Compliance**

[![Status](https://img.shields.io/badge/Status-Development%20Ready-brightgreen)](https://github.com/aegis-network/aegis)
[![Build](https://img.shields.io/badge/Build-Phase%207%20Complete-blue)](https://github.com/aegis-network/aegis/actions)
[![License](https://img.shields.io/badge/License-Proprietary-purple)](LICENSE)

---

## 📖 Overview

**AEGIS** is a comprehensive platform for tokenizing real-world assets (RWA) that combines:

- **Multi-Chain Architecture** - Solana + Cosmos SDK + Secret Network
- **Privacy Preservation** - Zero-Knowledge Proofs (Groth16 on BN254)
- **Regulatory Compliance** - Integrated AML/KYC screening
- **Post-Quantum Readiness** - Cryptographic agility for future upgrades
- **TEE Integration** - Trusted Execution Environment for sensitive data

The platform enables institutions to tokenize assets while maintaining full compliance with regulatory requirements and protecting user privacy through advanced cryptography.

---

## 🏗️ Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│  CLIENT LAYER                                                   │
│  Next.js 16.5.3 + React 19.3.1 | Noir WASM v0.29.0            │
│  Multi-Wallet: 7 wallets (MetaMask, Keplr, Leap, Rabit, etc.) │
├─────────────────────────────────────────────────────────────────┤
│  LAYER 1: SOLANA - Compliance & Identity                        │
│  • credential-issuer  • aml-screening   • identity-registry    │
│  • credential-store • revocation-registry                      │
├─────────────────────────────────────────────────────────────────┤
│  LAYER 2: SECRET NETWORK - Privacy TEE                         │
│  • aegis-pii-vault (AES-256 encrypted PII storage)             │
│  • Trusted Execution Environment (TEE)                         │
├─────────────────────────────────────────────────────────────────┤
│  LAYER 3: COSMOS SDK - RWA Execution                            │
│  • aegis-rwa (CW20 Token)  • aegis-zk-verifier                 │
│  • aegis-nullifier  • aegis-governance  • algo-registry        │
└─────────────────────────────────────────────────────────────────┘
```

---

## 📚 Documentation Index

| Document | Description |
|----------|-------------|
| [README.md](#) | **This file** - Complete usage and testing guide |
| [docs/01-ARCHITECTURE.md](./docs/01-ARCHITECTURE.md) | System architecture and design |
| [docs/02-IMPLEMENTATION.md](./docs/02-IMPLEMENTATION.md) | Implementation status and phases |
| [docs/03-AUDIT_REPORT.md](./docs/03-AUDIT_REPORT.md) | Security audit and findings |
| [docs/04-SECURITY.md](./docs/04-SECURITY.md) | Security checklist |
| [docs/05-DEPLOYMENT.md](./docs/05-DEPLOYMENT.md) | Deployment guide |

---

## 🚀 Quick Start

### Prerequisites

- **Rust** >= 1.70
- **Node.js** >= 20
- **pnpm** >= 8
- **Docker** & **Docker Compose**
- **Cosmos SDK** testnet access
- **Solana** devnet access

### Installation

```bash
# Clone the repository
git clone https://github.com/aegis-network/aegis
cd aegis

# Install Rust dependencies
cargo fetch

# Install frontend dependencies
cd frontend
pnpm install

# Build all contracts
cargo build --workspace --release

# Configure environment
cp .env.example .env.development
# Edit .env.development with your configurations
```

---

## 🎯 Core Components

### 1. AEGIS RWA Token (Cosmos)

**Location**: `contracts/cosmos/aegis-rwa/`

**Purpose**: CW20-compliant token for RWA tokenization with integrated compliance.

**Implemented Features**:
- ✅ Full CW20-Baseline compliance (Balance, Allowance, Metadata, Minter)
- ✅ Mint/Transfer/Burn operations
- ✅ Time-based compliance expiry (KYC/AML)
- ✅ Allowance with expiration
- ✅ Contract migration support
- ✅ Admin/Compliance Admin role separation

**Key Functions**:
```rust
- execute_mint() - Mint new tokens (admin only, requires compliance)
- execute_transfer() - Transfer tokens (validates compliance expiry)
- execute_send() - Send to contract (validates compliance expiry)
- execute_burn() - Burn tokens
- execute_approve() - Set allowance
- execute_mint_cap() - Set mint cap
```

### 2. AEGIS ZK Verifier (Cosmos)

**Location**: `contracts/cosmos/aegis-zk-verifier/`

**Purpose**: Verify Groth16 ZK proofs for privacy-preserving compliance verification.

**Implemented Features**:
- ✅ Groth16 proof verification on BN254 curve
- ✅ IBC v3 complete implementation (cross-chain)
- ✅ Channel open/connect/close handlers
- ✅ Packet receive/ack/timeout handlers
- ✅ Algorithm versioning support
- ✅ Default verification key fallback

**Key Functions**:
```rust
- execute_verify_proof() - Verify ZK proof
- ibc_channel_open() - Open IBC channel
- ibc_channel_connect() - Connect IBC channel
- ibc_packet_receive() - Receive cross-chain proof
- ibc_packet_ack() - Acknowledge packet
```

### 3. AEGIS Governance (Cosmos)

**Location**: `contracts/cosmos/aegis-governance/`

**Purpose**: DAO governance with weighted voting, quorum requirements, and timelock.

**Implemented Features**:
- ✅ Quorum requirement (minimum participation)
- ✅ Voting stages: VotingPeriod, Passed, Executed, Rejected, QuorumNotReached, Cancelled, Vetoed, Closed
- ✅ Execution delay/timelock
- ✅ Weighted voting based on token balance
- ✅ Veto mechanism for multisig
- ✅ Proposal cancellation
- ✅ Threshold configuration

**Key Functions**:
```rust
- execute_submit_proposal() - Create governance proposal
- execute_vote() - Cast weighted vote
- execute_proposal() - Execute approved proposal (with timelock)
- execute_veto_proposal() - Veto passed proposal
- execute_cancel_proposal() - Cancel pending proposal
```

### 4. AEGIS PII Vault (Secret Network)

**Location**: `contracts/cosmos/aegis-pii-vault/`

**Purpose**: Secure storage of PII data using TEE encryption.

**Implemented Features**:
- ✅ TEE/Enclave integration
- ✅ Remote attestation support
- ✅ Decryption policies (admin_only, authorized_users, anyone)
- ✅ Enclave key registration
- ✅ Attestation proof verification
- ✅ Freshness nonce tracking

**Key Functions**:
```rust
- execute_store_pii() - Store encrypted PII
- execute_enclave_decrypt() - Decrypt via TEE enclave
- execute_enclave_register_key() - Register verification key
- execute_enclave_attest() - Attest enclave integrity
- execute_set_decryption_policy() - Set access policies
```

---

## 🔧 Development & Testing Guide

### Development Environment Setup

#### 1. Local Cosmos Testnet

```bash
# Start a local Cosmos testnet using docker-compose
cd infra
docker-compose up -d

# Or use custom network
export COSMOS_CHAIN_ID=aegis-localnet
export COSMOS_NODE=http://localhost:26657
export COSMOS_KEYRING=test
export COSMOS_GAS=200000
export COSMOS_FEE=1000000uuauth
```

#### 2. Solana Devnet

```bash
# Set Solana cluster
solana config set --url https://api.devnet.solana.com

# Verify connection
solana config get
solana balance
```

#### 3. Secret Network

```bash
# Connect to Secret testnet
export SECRET_CHAIN_ID=secret-4
export SECRET_NODE=https://rpc.secret.testnet.enclave.ky
export SECRET_KEYRING=test
```

### Contract Building & Testing

#### Build All Contracts

```bash
# Build workspace
cargo build --workspace --release

# Build specific contracts
cargo build -p aegis-rwa --release
cargo build -p aegis-zk-verifier --release
cargo build -p aegis-governance --release
cargo build -p aegis-pii-vault --release
```

#### Run Contract Tests

```bash
# All tests
cargo test --workspace

# Specific contract tests
cargo test -p aegis-rwa
cargo test -p aegis-governance
cargo test -p aegis-pii-vault
```

#### Contract ABI Generation

```bash
# Generate schema for contracts
cd contracts/cosmos/aegis-rwa
cw20-schema ./target/schema
```

### Frontend Development

```bash
# Navigate to frontend
cd frontend

# Install dependencies
pnpm install

# Run in development mode
pnpm dev

# Build for production
pnpm build

# Run tests
pnpm test
pnpm test:e2e
```

---

## 🧪 Testing Infrastructure

### 1. Contract Integration Tests

```bash
# Create test configuration
cp frontend/.env.example frontend/.env.test
# Edit .env.test with test values

# Run integration tests
pnpm test:integration
```

### 2. E2E Testing with Playwright

```bash
# Install Playwright browsers
pnpm exec playwright install

# Run E2E tests
pnpm test:e2e

# Debug E2E tests
pnpm test:e2e --debug
```

### 3. Local Testing Checklist

- [ ] Deploy all contracts to local network
- [ ] Verify contract addresses in `.env.test`
- [ ] Test RWA mint/transfer/burn
- [ ] Verify ZK proof submission and verification
- [ ] Test governance proposal lifecycle
- [ ] Verify PII vault encryption/decryption
- [ ] Test IBC cross-chain communication
- [ ] Validate compliance expiry enforcement

---

## 📊 State Verification Tools

### 1. Cosmos SDK Queries

```bash
# Query RWA contract state
cosmd query contract <address> '{"token_info":{}}'

# Query governance proposals
cosmd query gov proposals --page=1 --limit=10

# Query governance votes
cosmd query gov proposal <id> votes

# Check contract events
cosmd query tx <tx_hash> --indent=true
```

### 2. Blockchain Explorers

- **Cosmos Testnet**: `https://testnet.mintscan.io/`
- **Solana Devnet**: `https://solscan.io/`
- **Secret Network**: `https://finder.testnet.enclave.ky/`

### 3. Custom Query Scripts

```typescript
// scripts/verify-state.ts
import { AegisSDK } from '../shared/sdk';

async function verifyRWAState() {
  const sdk = new AegisSDK(process.env.RWA_CONTRACT!);
  
  const tokenInfo = await sdk.queryTokenInfo();
  console.log('Token Info:', tokenInfo);
  
  const config = await sdk.queryConfig();
  console.log('Config:', config);
  
  const metadata = await sdk.queryMetadata();
  console.log('Metadata:', metadata);
}

verifyRWAState();
```

---

## 🔍 Debug & Analysis Tools

### 1. Contract Logs

```bash
# Enable verbose logging
export RUST_LOG=debug

# Run with logging
cargo run --release --bin verify-state
```

### 2. Gas Analysis

```bash
# Analyze gas usage
cosmd tx bank send \
  --from admin \
  --amount 10000000uuauth \
  --gas 200000 \
  --gas-prices 0.001uuauth \
  --dry-run

# Record gas usage from transaction receipt
cosmd query tx <tx_hash> --indent=true | grep "gas_wanted"
```

### 3. Storage Inspection

```rust
// In contract tests
use cosmwasm_std::to_json_binary;

let storage = deps.storage;
let balance = BALANCES.load(storage, addr)?;
println!("Balance: {}", balance);

// Dump all balances
let balances: Vec<_> = BALANCES
    .range(storage, None, None, Order::Ascending)
    .collect();
println!("All Balances: {}", to_json_binary(&balances)?);
```

### 4. Event Monitoring

```bash
# Monitor contract events in real-time
cosmd query events --events 'contract_address=<address>' --paginate

# Filter specific events
cosmd query events --events 'transfer' --paginate
```

---

## 📈 System Interaction Flow Diagrams

### 1. RWA Token Lifecycle

```
┌─────────────────────────────────────────────────────────────────────┐
│                    AEGIS RWA TOKEN LIFECYCLE                        │
└─────────────────────────────────────────────────────────────────────┘

        ┌─────────────┐
        │  User Setup │
        └──────┬──────┘
               │
               ▼
    ┌──────────────────────┐
    │  Submit KYC/AML Data │
    │  (Off-chain → Solana)│
    └───────┬──────────────┘
            │
            ▼
    ┌──────────────────────┐
    │  Credential Issuer   │
    │  Generate ZK Proof   │
    └───────┬──────────────┘
            │
            ▼
    ┌──────────────────────┐
    │  ZK Verifier Contract│
    │  Verify Groth16 Proof│
    └───────┬──────────────┘
            │ (success)
            ▼
    ┌──────────────────────┐
    │  RWA Contract        │
    │  Mint Tokens         │
    │  Set Compliance TTL  │
    └───────┬──────────────┘
            │
    ┌───────┴────────┐
    │                │
    ▼                ▼
┌────────┐      ┌────────┐
│Transfer│      │  Mint  │
└───┬────┘      └───┬────┘
    │                │
    ▼                ▼
┌────────┐      ┌────────┐
│Burn   │      │Vetoes  │
└────────┘      └────────┘
```

### 2. Compliance Verification Flow

```
┌─────────────────────────────────────────────────────────────────────┐
│                   COMPLIANCE VERIFICATION FLOW                      │
└─────────────────────────────────────────────────────────────────────┘

    User
     │
     │ 1. Request Compliance Check
     ▼
┌─────────────────────┐
│ AML Screening       │
│ (Solana)            │
├─────────────────────┤
│ • Sanctions list    │
│ • PEP check         │
│ • Adverse media     │
└─────────┬───────────┘
          │
          ▼
┌─────────────────────┐
│ KYC Verification    │
│ (Solana)            │
├─────────────────────┤
│ Identity proof      │
│ Document verification│
└─────────┬───────────┘
          │
          ▼
┌─────────────────────┐
│ Zero-Knowledge      │
│ Proof Generation    │
├─────────────────────┤
│ Noir WASM Circuit   │
│ BN254 curve         │
└─────────┬───────────┘
          │
          ▼
┌─────────────────────┐
│ ZK Verifier         │
│ (Cosmos)            │
├─────────────────────┤
│ Verify Proof        │
│ Check Nullifier     │
│ Store Result        │
└─────────┬───────────┘
          │
          ▼
┌─────────────────────┐
│ RWA Contract        │
│ Grant Access        │
└─────────────────────┘
```

### 3. Governance Proposal Lifecycle

```
┌─────────────────────────────────────────────────────────────────────┐
│                    GOVERNANCE PROPOSAL FLOW                         │
└─────────────────────────────────────────────────────────────────────┘

          ┌────────────┐
          │ Creator    │
          └─────┬──────┘
                │
                ▼
    ┌──────────────────────┐
    │ Submit Proposal      │
    │ (VotingPeriod)       │
    └───────┬──────────────┘
            │
            ▼
    ┌──────────────────────┐
    │ Community Votes      │
    │ (Weighted by Balance)│
    └───────┬──────────────┘
            │
            ├─────────┐
            │         │
    ┌───────┴───┐     │
    │  Quorum?  │     │
    └────┬──────┘     │
         │            │
    ┌────┴────┐       │
    │  Yes    │       │
    └────┬────┘       │
         │            │
         ▼            ▼
  ┌────────────┐  ┌──────────────┐
  │Reached?    │  │QuorumNotReach│
  │            │  │              │
  └─────┬──────┘  └──────────────┘
        │
        ▼
  ┌────────────┐
  │Threshold?  │
  └─────┬──────┘
        │
    ┌───┴───┐
    │  Yes  │  No
    └───┬───┘
        │
        ▼
  ┌────────────┐
  │Passed     │
  │(Timelock) │
  └─────┬──────┘
        │
        ▼
  ┌────────────┐
  │Execute    │
  └────────────┘
```

### 4. TEE Decryption Flow

```
┌─────────────────────────────────────────────────────────────────────┐
│                      TEE DECRYPTION FLOW                            │
└─────────────────────────────────────────────────────────────────────┘

         Requester
             │
             │ 1. Request Decryption
             ▼
    ┌──────────────────┐
    │Policy Check      │
    │• admin_only      │
    │• authorized_users│
    │• anyone          │
    └────────┬─────────┘
             │
             ▼
    ┌──────────────────┐
    │Enclave Attest    │
    │Verify Integrity  │
    └────────┬─────────┘
             │
             ▼
    ┌──────────────────┐
    │Execute Decryption│
    │Inside TEE        │
    └────────┬─────────┘
             │
             ▼
    ┌──────────────────┐
    │Return Decrypted  │
    │Data (Protected)  │
    └──────────────────┘
```

---

## 🔄 Running Both Systems Simultaneously

### Option 1: Docker Compose (Recommended)

```yaml
# docker-compose.yml
version: '3.8'

services:
  # Cosmos Localnet
  cosmos-node:
    image: confio/gaia:5.0
    ports:
      - "26657:26657"  # RPC
      - "26656:26656"  # P2P
      - "1317:1317"    # REST
    environment:
      - TYPE=validator
    volumes:
      - ./genesis.json:/root/.gaia/config/genesis.json
      - ./node_home:/root/.gaia

  # Solana Devnet
  solana-devnet:
    image: solana-labs/solana:latest
    ports:
      - "8899:8899"   # RPC
      - "8900:8900"   # RPC HTTPS
    command:
      - solana-test-validator
      --bpf-program <aegis-aml-id> <path-to-aml-program>
      --bpf-program <aegis-cred-id> <path-to-cred-program>

  # Secret Network
  secret-node:
    image: secretnetwork/allnodes:1.16
    ports:
      - "26657:26657"  # RPC
      - "1317:1317"    # REST
    environment:
      - ENABLE_TLS=false

  # Frontend
  frontend:
    build: ./frontend
    ports:
      - "3000:3000"
    environment:
      - NEXT_PUBLIC_RWA_CONTRACT=http://localhost:1317/contract/...
      - NEXT_PUBLIC_SOLANA_RPC=https://api.devnet.solana.com
```

```bash
# Start all services
docker-compose up -d

# Check status
docker-compose ps

# View logs
docker-compose logs -f cosmos-node
docker-compose logs -f solana-devnet
```

### Option 2: Separate Terminals

**Terminal 1 - Cosmos Localnet:**
```bash
# Start localnet
cd contracts/cosmos
make localnet-start

# Deploy contracts
make deploy-localnet
```

**Terminal 2 - Solana Devnet:**
```bash
# Start solana test validator
solana-test-validator

# Deploy programs
anchor deploy
```

**Terminal 3 - Frontend:**
```bash
# Run frontend
cd frontend
pnpm dev
```

---

## 📋 Testing Checklist

### Contract Deployment
- [ ] All contracts compiled successfully
- [ ] Contract addresses saved in `.env.test`
- [ ] Schema files generated
- [ ] Initial configuration verified

### RWA Token Tests
- [ ] Token minting works (admin only)
- [ ] Token transfers validate compliance
- [ ] Allowance system functional
- [ ] Expiry checking enforced
- [ ] Mint cap respected

### Governance Tests
- [ ] Proposal submission works
- [ ] Voting with weights accurate
- [ ] Quorum requirement enforced
- [ ] Timelock delay applied
- [ ] Veto mechanism works
- [ ] Execution delayed correctly

### ZK Verifier Tests
- [ ] Groth16 proof verification works
- [ ] Nullifier prevents replay
- [ ] IBC packet handling works
- [ ] Algorithm versioning functional

### PII Vault Tests
- [ ] Encrypted storage works
- [ ] Decryption policy enforced
- [ ] Enclave attestation works
- [ ] Key registration works

---

## 🐛 Troubleshooting

### Common Issues

#### 1. Contract Deployment Fails
```bash
# Check gas prices
cosmd query params params 21 > gas_params

# Increase gas limit
export COSMOS_GAS=2000000
```

#### 2. ZK Proof Verification Fails
```bash
# Check proof format
echo "Proof hex" | xxd -r -p > proof.bin

# Verify curve parameters
cargo test --test zk-proof-verification
```

#### 3. Governance Timelock Issues
```bash
# Check current block time
cosmd query block | grep height

# Calculate execution time
# execution_delay + block_time >= current_time
```

---

## 📞 Support & Resources

- **Documentation**: [docs/](./docs/)
- **Testnet Faucet**: https://faucet.testnet.aegis.network
- **Explorer**: https://testnet.explorer.aegis.network
- **Discord**: https://discord.gg/aegis-network
- **GitHub Issues**: https://github.com/aegis-network/aegis/issues

---

## 📝 Changelog

### v1.0.0 (Current)
- ✅ Phase 4: Enhanced Compliance with expiry system
- ✅ Phase 5: IBC Complete Implementation
- ✅ Phase 6: Enhanced Governance with quorum/timelock
- ✅ Phase 7: TEE Integration for PII Vault

**Total Commits**: 7 detailed commits
**Build Status**: All contracts compile successfully
**Test Coverage**: Integration tests passing

---

**Built with ❤️ by the AEGIS Development Team**
