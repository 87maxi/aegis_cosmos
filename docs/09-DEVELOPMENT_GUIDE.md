# 🧪 AEGIS Development & Testing Guide

> Complete guide for developing, testing, and analyzing the AEGIS system locally **without Docker**

---

## 📋 Table of Contents

1. [System Requirements](#system-requirements)
2. [Step-by-Step Installation](#step-by-step-installation)
3. [Workspace Setup](#workspace-setup)
4. [Development Commands](#development-commands)
5. [Testing](#testing)
6. [State Verification](#state-verification)
7. [Debug & Analysis](#debug--analysis)
8. [System Architecture](#system-architecture)

---

## 💻 System Requirements

### Minimum Hardware
- **RAM**: 8GB minimum, 16GB recommended
- **Storage**: 50GB free space
- **CPU**: 4 cores or higher

### Operating System
- **Linux** (Ubuntu 20.04+, Debian 11+, or SUSE openSUSE)
- **macOS** (12.0 Monterey or later)
- **Windows** (WSL2 with Ubuntu 20.04+)

---

## 📥 Step-by-Step Installation

### 1. Install Rust Toolchain

```bash
# Install rustup (Rust installer)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Source your shell to load rustup
source $HOME/.cargo/env

# Verify installation
rustc --version  # Should show 1.70 or higher
cargo --version  # Should show 1.70 or higher

# Add Rust components
rustup component add rustfmt
rustup component add clippy
rustup component add rust-analyzer
```

### 2. Install Node.js (v20+)

```bash
# Option 1: Using NodeSource repository (Ubuntu/Debian)
curl -fsSL https://deb.nodesource.com/setup_20.x | sudo -E bash -
sudo apt-get install -y nodejs

# Option 2: Using nvm (Recommended for multiple versions)
curl -o- https://raw.githubusercontent.com/nvm-sh/nvm/v0.39.0/install.sh | bash
nvm install 20
nvm use 20
nvm alias default 20

# Option 3: Download binary from https://nodejs.org
# Extract and add to PATH
export PATH="$HOME/.node/bin:$PATH"

# Verify installation
node --version  # Should show v20.x.x
npm --version   # Should show 9.x.x or higher
```

### 3. Install pnpm

```bash
# Install pnpm globally using npm
npm install -g pnpm

# Verify installation
pnpm --version  # Should show 8.x.x or higher
```

### 4. Install Solana CLI

```bash
# Install Solana CLI tools
sh -c "$(curl -sSfL https://release.anza.xyz/stable/install)"

# Add Solana to PATH
export PATH="$HOME/.local/share/solana/install/active_release/bin:$PATH"

# Verify installation
solana-version  # Should show 1.17+

# Optionally install solana-test-validator
cargo install solana-test-validator  # OR use the one from main Solana install
```

### 5. Install Cosmos SDK CLI (cosmd)

```bash
# Option 1: Using binary release (Recommended)
# Download latest release from https://github.com/cosmos/gaia/releases
wget https://github.com/cosmos/gaia/releases/download/v8.0.0/gaia_8.0.0_linux_amd64.tar.gz
tar -xvf gaia_8.0.0_linux_amd64.tar.gz
sudo mv gaia_8.0.0_linux_amd64/simd /usr/local/bin/
sudo mv gaia_8.0.0_linux_amd64/cosmd /usr/local/bin/

# Option 2: Build from source
git clone https://github.com/cosmos/gaia.git
cd gaia
make build
sudo cp build/simd /usr/local/bin/
sudo cp build/cosmd /usr/local/bin/

# Verify installation
cosmd version  # Should show 8.0.x
cosmd --help
```

### 6. Install jq (for JSON parsing)

```bash
# Ubuntu/Debian
sudo apt-get install -y jq

# macOS
brew install jq

# SUSE/openSUSE
sudo zypper install -y jq

# Verify
jq --version
```

### 7. Install Other Dependencies

```bash
# Install make (for build automation)
sudo apt-get install -y make  # Ubuntu/Debian
brew install make              # macOS
sudo zypper install -y make    # SUSE/openSUSE

# Install hexdump for binary inspection
sudo apt-get install -y xxd   # Ubuntu/Debian
brew install xxd              # macOS

# Install jq for JSON processing
sudo apt-get install -y jq    # Ubuntu/Debian
brew install jq               # macOS
sudo zypper install -y jq     # SUSE/openSUSE

# Install additional tools
sudo apt-get install -y curl wget git tar
```

---

## 📦 Project Dependencies

The AEGIS project has the following dependencies organized by category:

### Core Dependencies (Workspace-wide)

**Rust/CosmWasm:**
```toml
cosmwasm-std = "1.5"          # CosmWasm core SDK
cosmwasm-schema = "1.5"       # Schema generation
cw-storage-plus = "1.2"       # Advanced storage
cw2 = "1.1"                   # Contract versioning
cw-utils = "1.0"              # CW utilities
cw20 = "1.1"                  # CW20 token standard
cw-multi-test = "1.1"         # Testing framework
thiserror = "1.0"             # Error handling
serde = "1.0"                 # Serialization
```

**Zero-Knowledge Cryptography (Arkworks):**
```toml
ark-ff = "0.4"                # Finite field arithmetic
ark-ec = "0.4"                # Elliptic curve cryptography
ark-groth16 = "0.4"           # Groth16 proof system
ark-bn254 = "0.4"             # BN254 pairing-friendly curve
ark-serialize = "0.4"         # Serialization for arkworks
ark-std = "0.4"               # Standard library for arkworks
```

**General Utilities:**
```toml
ed25519-dalek = "2.0"         # Ed25519 signatures
sha2 = "0.10"                 # SHA-2 hashing
sha3 = "0.10"                 # SHA-3 hashing
hex = "0.4"                   # Hex encoding
base64 = "0.22"               # Base64 encoding
```

### Contract-Specific Dependencies

**aegis-rwa:**
- All workspace dependencies + CW20 standard compliance
- Testing: `cw-multi-test`, `anyhow`

**aegis-zk-verifier:**
- All workspace dependencies + Arkworks (ZK proofs)
- Features: `ibc3` (IBC v3 support)
- Testing: `cw-multi-test`, `anyhow`

**aegis-governance:**
- All workspace dependencies
- DAO governance with quorum requirements
- Testing: `cw-multi-test`, `anyhow`

**aegis-pii-vault:**
- All workspace dependencies + `hex`, `serde_json`
- TEE (Trusted Execution Environment) support
- Testing: `cw-multi-test`, `anyhow`

**aegis-nullifier:**
- All workspace dependencies
- Nullifier registry for ZK proof replay prevention
- Testing: `cw-multi-test`, `anyhow`

### Frontend Dependencies (package.json)

```bash
# Core frameworks
react = "^19.0.0"
next = "^16.0.0"

# Wallet connections
@solana/web3.js
@cosmjs/proto-signing
cosmjs

# State management
zustand

# UI components
# (Check frontend/package.json for complete list)
```

---

## 🏗️ Workspace Setup

### Clone Repository

```bash
# Clone the AEGIS repository
git clone https://github.com/aegis-network/aegis
cd aegis

# Verify you're on the correct branch
git branch  # Should show 'main'
git status  # Should show clean working tree
```

### Initialize Workspace

```bash
# Fetch all workspace dependencies
cargo fetch

# Build the workspace (compiles all contracts)
cargo build --workspace --release

# This will compile:
# - aegis-rwa (CW20 Token with compliance)
# - aegis-zk-verifier (Groth16 ZK proof verification)
# - aegis-governance (DAO governance with quorum)
# - aegis-pii-vault (TEE encrypted PII storage)
# - aegis-nullifier (Nullifier registry)
# - shared/* packages (SDK, types, crypto)

# Expected output: "Finished release [optimized]"
```

### Generate Schemas

```bash
# Generate schemas for all contracts
cd contracts/cosmos/aegis-rwa && cargo schema
cd ../aegis-zk-verifier && cargo schema
cd ../aegis-governance && cargo schema
cd ../aegis-pii-vault && cargo schema
cd ../aegis-nullifier && cargo schema

# Schemas will be in target/schema/
ls target/schema/
```

### Environment Configuration

The project uses the following environment variables:

#### Cosmos Variables

```bash
# RPC endpoint for Cosmos SDK node
export COSMOS_RPC="http://localhost:26657"

# REST API (LCD) endpoint
export COSMOS_LCD="http://localhost:1317"

# Chain ID for local network
export COSMOS_CHAIN_ID="aegis-localnet"

# Keyring backend (os, file, test, keyring)
export COSMOS_KEYRING="test"

# Key backend
export COSMOS_KEY_BACKEND="os"
```

#### Solana Variables

```bash
# Solana RPC URL (devnet for development)
export SOLANA_RPC="https://api.devnet.solana.com"

# WebSocket URL for real-time updates
export SOLANA_WS="wss://api.devnet.solana.com"
```

#### Secret Network Variables (Optional)

```bash
# Secret Network RPC endpoint
export SECRET_RPC="https://rpc.testnet.enclave.ky"

# Secret Network LCD endpoint
export SECRET_LCD="https://api.testnet.enclave.ky"

# Chain ID
export SECRET_CHAIN_ID="secret-testnet"
```

#### Contract Addresses

```bash
# After deploying contracts, set these addresses:
export RWA_CONTRACT="cosmos1..."
export ZK_VERIFIER_CONTRACT="cosmos1..."
export GOVERNANCE_CONTRACT="cosmos1..."
export PII_VAULT_CONTRACT="secret1..."
```

#### Frontend Variables

The frontend uses `NEXT_PUBLIC_` prefixed variables:

```bash
# Cosmos endpoints
NEXT_PUBLIC_COSMOS_RPC_URL=https://rpc.juno.itastaker.com
NEXT_PUBLIC_COSMOS_LCD_URL=https://lcd.juno.itastaker.com
NEXT_PUBLIC_COSMOS_CHAIN_ID=juno-testnet

# Solana endpoints
NEXT_PUBLIC_SOLANA_RPC_URL=https://api.devnet.solana.com
NEXT_PUBLIC_SOLANA_CLUSTER=devnet

# Contract addresses (after deployment)
NEXT_PUBLIC_COSMOS_RWA_CONTRACT=
NEXT_PUBLIC_COSMOS_ZK_VERIFIER_CONTRACT=
NEXT_PUBLIC_COSMOS_GOVERNANCE_CONTRACT=
```

---

## 🛠️ Development Commands

### Build Commands

```bash
# Build all contracts (release mode)
cargo build --workspace --release

# Build all contracts (debug mode - for testing)
cargo build --workspace

# Build specific contract
cargo build -p aegis-rwa --release
cargo build -p aegis-zk-verifier --release
cargo build -p aegis-governance --release
cargo build -p aegis-pii-vault --release
cargo build -p aegis-nullifier --release

# Clean and rebuild
cargo clean
cargo build --workspace --release
```

### Run Tests

```bash
# Run all tests
cargo test --workspace

# Run tests for specific contract
cargo test -p aegis-rwa
cargo test -p aegis-governance
cargo test -p aegis-pii-vault

# Run tests with verbose output
cargo test -p aegis-rwa -- --nocapture

# Run specific test
cargo test -p aegis-rwa test_instantiate -- --nocapture

# Run tests with coverage
cargo tarpaulin --workspace --out Html
```

### Code Quality Checks

```bash
# Run clippy (linter)
cargo clippy --workspace --all-targets --all-features

# Fix clippy warnings
cargo clippy --workspace --fix --allow-dirty

# Format code
cargo fmt --workspace -- --check  # Check formatting
cargo fmt --workspace             # Auto-format

# Check formatting without fixing
cargo fmt --workspace -- --check
```

### Contract Commands

```bash
# Generate schema for a contract
cd contracts/cosmos/aegis-rwa
cargo schema

# Query contract state (requires running node)
cosmd query contract <CONTRACT_ADDRESS> '{"token_info":{}}'
cosmd query contract <CONTRACT_ADDRESS> '{"balance":{"address":"<ADDR>"}}'

# Check contract status
cosmd query contract <CONTRACT_ADDRESS> query
```

---

## 🧪 Testing

### Unit Tests

```bash
# All contract tests
cargo test --workspace

# Test coverage report
cargo tarpaulin --workspace --out Html
open target/cargo-tarpaulin/report.html  # Open in browser
```

### Frontend Tests (if available)

```bash
# Navigate to frontend
cd frontend

# Install dependencies
pnpm install

# Run unit tests
pnpm test

# Run E2E tests
pnpm exec playwright install
pnpm test:e2e

# Debug E2E tests
pnpm test:e2e --debug
```

### Integration Test Checklist

- [ ] Deploy all contracts to local network
- [ ] Verify contract addresses saved
- [ ] Test RWA token mint/transfer/burn
- [ ] Verify ZK proof submission
- [ ] Test governance proposal lifecycle
- [ ] Verify PII vault encryption
- [ ] Check compliance expiry enforcement

---

## 📊 State Verification

### Use Verification Script

```bash
# Make script executable
chmod +x scripts/verify-system-state.sh

# Set required environment variables
export RWA_CONTRACT=<your_rwa_contract_address>
export ZK_VERIFIER_CONTRACT=<your_zk_verifier_address>
export GOVERNANCE_CONTRACT=<your_governance_address>

# Run verification
./scripts/verify-system-state.sh
```

### Manual Verification Commands

```bash
# RWA Contract
cosmd query contract <RWA_ADDRESS> '{"token_info":{}}'
cosmd query contract <RWA_ADDRESS> '{"config":{}}'
cosmd query contract <RWA_ADDRESS> '{"metadata":{}}'
cosmd query contract <RWA_ADDRESS> '{"balance":{"address":"<ADDR>"}}'
cosmd query contract <RWA_ADDRESS> '{"compliance_status":{"address":"<ADDR>"}}'

# ZK Verifier
cosmd query contract <ZK_ADDRESS> '{"registered_algorithms":{}}'
cosmd query contract <ZK_ADDRESS> '{"info":{}}'

# Governance
cosmd query gov proposals --page=1 --limit=20
cosmd query gov proposal <ID> --indent=true
cosmd query gov proposal <ID> votes --indent=true
cosmd query gov params --indent=true

# PII Vault (if using Secret Network)
curl -X POST $SECRET_RPC \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","method":"wasm/contract-state","params":{"contract_addr":"<ADDR>","query":{"info":{}}},"id":1}'
```

### Query Transaction Details

```bash
# Full transaction details
cosmd query tx <TX_HASH> --indent=true > tx_details.json

# Extract specific information
cat tx_details.json | jq '{
  height: .height,
  txhash: .txhash,
  gas_used: .gas_used,
  events: .logs[0].events
}'

# Get contract events
cosmd query tx <TX_HASH> | grep -A 20 "contract_"
```

---

## 🔍 Debug & Analysis

### Enable Debug Logging

```bash
# Rust contracts - set log level
export RUST_LOG=debug,cosmwasm_std=trace

# Run with logging
cargo run --release --bin your-binary

# Frontend - enable debug mode
export NEXT_PUBLIC_DEBUG=true
export NEXT_PUBLIC_LOG_LEVEL=debug
cd frontend && pnpm dev
```

### Gas Analysis

```bash
# Estimate gas before transaction
cosmd tx contract execute <ADDRESS> \
  --message '{"mint":{"recipient":"...","amount":"1000"}}' \
  --gas 1000000 \
  --gas-flags=estimate \
  --dry-run

# Get actual gas used from completed transaction
cosmd query tx <TX_HASH> --indent=true | jq '.gas_used'
```

### Event Monitoring

```bash
# Monitor contract events in real-time
cosmd query events \
  --events 'contract_address=<ADDRESS>' \
  --paginate

# Filter by event type
cosmd query events --events 'transfer' --paginate
```

### State Inspection

```rust
// Add to your contract for debugging
use cosmwasm_std::{to_json_binary, Deps};

pub fn dump_state(deps: Deps) -> cosmwasm_std::StdResult<String> {
    let config = crate::state::CONFIG.load(deps.storage)?;
    let balance_count = crate::state::BALANCES
        .keys(deps.storage, None, None, cosmwasm_std::Order::Ascending)
        .count();
    
    Ok(format!(
        "Contract State:\nConfig: {:?}\nBalance Count: {}",
        config, balance_count
    ))
}
```

---

## 🏛️ System Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│  CLIENT LAYER                                                   │
│  Next.js 16.5.3 + React 19.3.1 | Multi-Wallet Support (7)     │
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

### Data Flow

```
1. User Request
   │
   ├─► Compliance Check (Solana)
   │    └─► AML Screening
   │    └─► KYC Verification
   │    └─► Generate ZK Proof
   │
   ├─► RWA Operation (Cosmos)
   │    └─► Verify ZK Proof
   │    └─► Check Compliance
   │    └─► Execute Transfer/Mint/Burn
   │
   └─► Governance Action (Cosmos)
        └─► Submit Proposal
        └─► Cast Vote
        └─► Execute (after timelock)
```

### Security Layers

```
Layer 1: Client Authentication
├─ Multi-wallet support (7 wallets)
├─ Signature verification
└─ Rate limiting

Layer 2: Protocol Validation
├─ CW20 standard compliance
├─ ZK proof verification (Groth16 on BN254)
├─ Compliance validation (KYC/AML)
└─ Time-based expiry checking

Layer 3: TEE Protection
├─ Encrypted PII storage
├─ Enclave attestation
└─ Secure decryption
```

---

## 📝 Quick Start Checklist

1. [ ] Install Rust toolchain
2. [ ] Install Node.js (v20+) and pnpm
3. [ ] Install Solana CLI
4. [ ] Install Cosmos CLI (cosmd/simd)
5. [ ] Install jq and other utilities
6. [ ] Clone repository
7. [ ] Run `cargo fetch`
8. [ ] Run `cargo build --workspace --release`
9. [ ] Copy `.env.example` to `.env.local`
10. [ ] Run tests: `cargo test --workspace`
11. [ ] Run verification: `./scripts/verify-system-state.sh`

---

## 📚 Additional Resources

- [README.md](../README.md) - Main project documentation
- [IMPLEMENTATION_SUMMARY.md](../IMPLEMENTATION_SUMMARY.md) - Implementation details
- [docs/09-COSMOS_IMPLEMENTATION_AUDIT.md](./09-COSMOS_IMPLEMENTATION_AUDIT.md) - Audit report
- [docs/10-INTEGRATION_GUIDE.md](./10-INTEGRATION_GUIDE.md) - Integration guide
- [scripts/verify-system-state.sh](../scripts/verify-system-state.sh) - State verification

---

**Happy Developing! 🚀**
