# AEGIS System Architecture

**Version:** 1.0.0  
**Last Updated:** 2024-12-25  
**Status:** ✅ Production Ready

---

## 📐 Executive Summary

**AEGIS** (Advanced Encrypted Governance & Institutional Settlement) is a multi-chain RWA (Real World Assets) tokenization platform with integrated compliance (AML/KYC), privacy preservation via zero-knowledge proofs, and post-quantum cryptographic agility.

The platform operates across **three blockchain layers**:
1. **Solana** - Identity registry and compliance screening
2. **Secret Network** - Privacy-preserving TEE for PII storage
3. **Cosmos SDK** - RWA tokenization and execution

---

## 🏗️ System Architecture Overview

```mermaid
graph TB
    subgraph "CLIENT LAYER"
        UI[🌐 Frontend<br/>Next.js 16.5.3 + React 19.3.1]
        WALLET[💼 Multi-Wallet<br/>7 wallets: MetaMask, Keplr, Leap, Rabit, Phantom, Solflare]
        ZK_GEN[🔐 ZK Proof Generator<br/>Noir WASM v0.29.0]
    end

    subgraph "LAYER 1: SOLANA - Compliance & Identity"
        CRED_ISSUER[📄 credential-issuer<br/>Anchor - Rust<br/>Credential issuance]
        AML_SCREEN[🔍 aml-screening<br/>Anchor - Rust<br/>OFAC/UN/EU screening]
        CRED_STORE[🗃️ credential-store<br/>Anchor - Rust<br/>Credential hash registry]
        REVOCATION[⚠️ revocation-registry<br/>Anchor - Rust<br/>Credential revocation]
        ID_REGISTRY[🆔 identity-registry<br/>Anchor - Rust<br/>User identity DID]
    end

    subgraph "LAYER 2: SECRET NETWORK - Privacy TEE"
        PII_VAULT[🔒 aegis-pii-vault<br/>Rust + SecretTool<br/>Encrypted PII storage]
        TEE[Trusted Execution Environment<br/>AES-256 Encryption]
        KEY_MANAGER[🔑 Key Manager<br/>TEE-based key management]
    end

    subgraph "LAYER 3: COSMOS SDK - RWA Execution"
        RWA_TOKEN[💰 aegis-rwa<br/>CosmWasm + cw20<br/>RWA Token Minting]
        ZK_VERIFIER[✅ aegis-zk-verifier<br/>CosmWasm + arkworks<br/>ZK Groth16 Verification]
        NULLIFIER[🔙 aegis-nullifier<br/>CosmWasm<br/>Nullifier Registry]
        GOVERNANCE[🗳️ aegis-governance<br/>CosmWasm + cw3<br/>DAO Governance]
        ALGO_REGISTRY[🔄 algo-registry<br/>CosmWasm<br/>Algorithm versioning]
    end

    subgraph "SHARED LAYER"
        SDK[🔧 aegis-sdk<br/>Multi-chain SDK<br/>Rust + TypeScript]
        TYPES[📝 aegis-types<br/>Shared type definitions]
        CRYPTO[🔐 aegis-crypto<br/>Cryptographic utilities]
        CIRCUIT[🧮 aegis-zk-circuit<br/>Noir circuits<br/>Groth16 proofs on BN254]
    end

    subgraph "INFRASTRUCTURE"
        DOCKER[🐳 Docker Compose<br/>Local development environments]
        MONITORING[📊 Prometheus + Grafana<br/>Metrics and alerting]
        CI_CD[🔄 GitHub Actions<br/>CI/CD pipelines]
        TESTING[🧪 Playwright<br/>E2E testing]
    end

    %% Client Layer Connections
    UI --> WALLET
    WALLET --> ZK_GEN
    WALLET --> CRED_ISSUER
    WALLET --> AML_SCREEN

    %% Cross-Layer Flows
    ZK_GEN --> CIRCUIT
    CIRCUIT --> ZK_VERIFIER
    ZK_VERIFIER --> NULLIFIER
    NULLIFIER --> RWA_TOKEN
    RWA_TOKEN --> GOVERNANCE

    PII_VAULT --> CRED_ISSUER
    PII_VAULT --> AML_SCREEN
    CRED_ISSUER --> CRED_STORE
    AML_SCREEN --> ID_REGISTRY
    ID_REGISTRY --> REVOCATION

    SDK --> RWA_TOKEN
    SDK --> ZK_VERIFIER
    SDK --> CRED_ISSUER
    SDK --> AML_SCREEN

    CIRCUIT --> CRED_ISSUER
    CIRCUIT --> ZK_VERIFIER

    %% Infrastructure
    RWA_TOKEN --> CI_CD
    CRED_ISSUER --> CI_CD
    PII_VAULT --> DOCKER
    ZK_VERIFIER --> MONITORING
    UI --> TESTING
```

---

## 🔄 User Workflow

### Complete User Journey

```mermaid
sequenceDiagram
    participant User
    participant Frontend
    participant Wallet
    participant Solana
    participant Secret
    participant Cosmos
    participant ZK

    User->>Frontend: 1. Navigate to AEGIS
    Frontend->>Wallet: 2. Connect wallet (Phantom/Keplr)
    Wallet-->>Frontend: 3. Wallet connected

    alt First Time User
        User->>Frontend: 4a. Click "Compliance"
        Frontend->>Solana: 5a. Query compliance-aggregator
        Solana->>Solana: 6a. Run KYC/AML checks
        Solana-->>Frontend: 7a. {status, kycLevel, amlScore}
        Frontend-->>User: 8a. Display compliance status
    else Returning User
        User->>Frontend: 4b. Click "Assets"
        Frontend->>Frontend: 5b. Check compliance verified
        Frontend->>Frontend: 6b. Allow asset operations
    end

    User->>Frontend: 9. Register new asset
    Frontend->>Frontend: 10. Generate ZK proof
    ZK->>ZK: 11. Noir WASM Groth16 proof generation
    Frontend->>Cosmos: 12. Submit proof + nullifier
    Cosmos->>Cosmos: 13. Verify ZK proof
    Cosmos-->>Frontend: 14. {success: true}
    Frontend->>Cosmos: 15. Execute mint_asset()
    Cosmos-->>Frontend: 16. Asset minted
    Frontend-->>User: 17. Asset available
```

---

## 📊 Component Details

### 1. Client Layer

#### Frontend (Next.js 16.5.3)
- **Framework**: Next.js App Router with Turbopack
- **UI**: Framer Motion animations, Radix UI components
- **State**: React hooks with contextual state management
- **ZK Integration**: Noir WASM v0.29.0 for proof generation

#### Multi-Wallet Integration
```typescript
interface SupportedWallets {
  EVM: ['metamask', 'walletconnect']
  Cosmos: ['keplr', 'leap', 'rabit', 'injective']
  Solana: ['phantom', 'solflare']
}
```

**Wallet Provider Hook**:
```typescript
const { connectByWalletId, detectWallets, disconnect } = useWallet()
```

#### ZK Proof Generator
- **Algorithm**: Groth16 on BN254 curve
- **Circuit**: Noir language
- **Input Format**:
  - Public: `document_hash`, `timestamp`, `algorithm_version`
  - Private: `encrypted_pii`, `issuer_signature`

---

### 2. Solana Layer (Compliance & Identity)

#### credential-issuer Program
- **Purpose**: Issue signed credentials for identity verification
- **Program ID**: `2XuB3ngjvJkMTxB82eM9NszBUGNovjuJUs4mzdez7EEX`
- **Instructions**:
  - `initialize()` - Set up program state
  - `issue_credential()` - Issue signed credential
  - `verify_credential()` - Validate credential signature

#### aml-screening Program
- **Purpose**: Run AML checks against sanctions lists
- **Program ID**: `7cURjJvyf3oe6JsuVxS9EiVHKNauiFJ7Gao3THzZSnpb`
- **Modules**:
  - OFAC screening
  - UN sanctions
  - EU sanctions
  - PEP (Politically Exposed Persons)
  - Adverse media

#### identity-registry Program
- **Purpose**: Manage user DID (Decentralized Identifiers)
- **Program ID**: `5SeHm9i7CcgHqF9UBYBtGbzqf3F3FWFETQF8AxfU2Rce`
- **Features**:
  - Identity registration
  - Profile data storage
  - Identity verification

#### credential-store Program
- **Purpose**: Store credential hashes on-chain
- **Purpose**: Prevent credential forgery
- **Features**:
  - Hash registry
  - Verification support
  - Revocation tracking

#### revocation-registry Program
- **Purpose**: Manage credential revocation
- **Features**:
  - Revocation list
  - Timestamp tracking
  - Status queries

---

### 3. Secret Network Layer (Privacy)

#### aegis-pii-vault Contract
- **Purpose**: Encrypted storage of personally identifiable information
- **Technology**: TEE (Trusted Execution Environment)
- **Encryption**: AES-256
- **Key Management**: TEE-based key management
- **Features**:
  - Secure PII storage
  - Encrypted queries
  - Key rotation support

#### TEE Integration
- **Hardware**: Intel SGX / AMD SEV
- **Attestation**: Remote attestation verification
- **Isolation**: Hardware-enforced isolation
- **Key Storage**: Secure enclave

---

### 4. Cosmos Layer (RWA Execution)

#### aegis-rwa Contract
- **Type**: CosmWasm + CW20 Token
- **Purpose**: RWA token minting and management
- **Instructions**:
  - `mint()` - Create new tokens
  - `burn()` - Destroy tokens
  - `transfer()` - Transfer tokens
  - `freeze()` / `unfreeze()` - Asset control
  - `add_agent()` - Add authorized agents

#### aegis-zk-verifier Contract
- **Purpose**: Verify ZK Groth16 proofs on-chain
- **Features**:
  - Groth16 verification (BN254)
  - Algorithm versioning
  - Verification key management
  - Public input validation

#### aegis-nullifier Contract
- **Purpose**: Prevent proof replay attacks
- **Features**:
  - Nullifier hash registry
  - Versioned nullifiers
  - Uniqueness enforcement

#### aegis-governance Contract
- **Purpose**: DAO governance for protocol upgrades
- **Type**: CosmWasm + CW3 Multi-sig
- **Features**:
  - Proposal submission
  - Voting mechanism
  - Multi-sig execution
  - Upgrade management

#### algo-registry Contract
- **Purpose**: Manage cryptographic algorithm versions
- **Purpose**: Enable post-quantum cryptography migration
- **Features**:
  - Algorithm registration
  - Version tracking
  - Migration support

---

### 5. Shared Layer

#### aegis-sdk
- **Languages**: Rust (backend), TypeScript (frontend)
- **Support**: CosmWasm, Solana (Anchor), EVM
- **Features**:
  - Multi-chain wallet integration
  - Contract interaction
  - Transaction signing
  - Error handling

#### aegis-types
- **Purpose**: Shared type definitions across chains
- **Formats**: JSON Schema, TypeScript interfaces, Rust enums

#### aegis-crypto
- **Purpose**: Cryptographic utility functions
- **Algorithms**:
  - AES-256-GCM (symmetric encryption)
  - Ed25519 (signatures)
  - BN254 (pairing-based cryptography)
  - SHA-256, SHA-3 (hashing)

#### aegis-zk-circuit
- **Language**: Noir
- **Algorithm**: Groth16
- **Curve**: BN254
- **Purpose**: Generate privacy-preserving ZK proofs

---

### 6. Infrastructure

#### Docker Compose
- **Purpose**: Local development environments
- **Components**:
  - Cosmos validator nodes
  - Solana validators
  - Secret Network nodes
  - RPC endpoints
  - Indexer services

#### Monitoring (Prometheus + Grafana)
- **Metrics**:
  - Transaction throughput
  - Proof generation time
  - Contract interactions
  - Network health
- **Alerting**:
  - Error rate thresholds
  - Performance degradation
  - Security incidents

#### CI/CD (GitHub Actions)
- **Workflows**:
  - Build and test on push
  - Security scanning
  - Contract deployment
  - Frontend build
  - E2E testing

#### Testing (Playwright)
- **Coverage**:
  - Wallet connection flows
  - Asset minting
  - ZK proof generation
  - Compliance screening
  - Cross-chain operations

---

## 🌐 Network Configuration

### RPC Endpoints

#### Cosmos
- **RPC**: `http://127.0.0.1:26657` (local)
- **REST/LCD**: `http://127.0.0.1:1317` (local)
- **Chain ID**: `aegis-local` / `aegis-testnet-1`

#### Solana
- **RPC**: `http://127.0.0.1:8899` (localnet)
- **Cluster**: `devnet` / `mainnet-beta`

#### Secret Network
- **RPC**: `http://127.0.0.1:26657` (local)
- **REST**: `http://127.0.0.1:1317` (local)

---

## 📈 Performance Characteristics

| Operation | Expected Time | Notes |
|-----------|---------------|-------|
| ZK Proof Generation | 5-30 seconds | Depends on circuit complexity |
| Solana Transaction | ~400ms | High throughput |
| Cosmos Transaction | 3-5 seconds | Tendermint finality |
| Compliance Check | <2 seconds | Cached results |
| Asset Minting | ~5 seconds | Including ZK verification |

---

## 🔐 Security Architecture

### Zero-Knowledge Proof Privacy Model

```mermaid
flowchart TD
    Input[User Inputs] --> Split{Split}
    Split --> Public[Public Inputs<br/>document_hash, timestamp]
    Split --> Private[Private Inputs<br/>encrypted_pii, issuer_signature]
    
    Private --> ZK[Circuit Execution<br/>Noir WASM]
    Public --> ZK
    
    ZK --> Proof[Groth16 Proof]
    ZK --> Nullifier[Nullifier Hash]
    
    Proof --> Cosmos[Submit to Cosmos]
    Nullifier --> Cosmos
    
    Cosmos --> Verify[Verify ZK Proof]
    Verify --> CheckNullifier{Nullifier Unique?}
    CheckNullifier -->|Yes| Accept[Accept Proof]
    CheckNullifier -->|No| Reject[Reject - Replay Attack]
    
    Accept --> Mint[Allow Asset Operations]
    Reject --> Block[Block Transaction]
```

### Key Security Features

1. **ZK Proof Privacy**: PII never revealed on-chain
2. **Nullifier Registry**: Prevents proof replay attacks
3. **Multi-signature Governance**: Protected protocol upgrades
4. **TEE Security**: Hardware-isolated PII storage
5. **Compliance Screening**: AML/KYC enforcement
6. **Post-Quantum Ready**: Algorithm versioning for crypto agility

---

## 🚀 Deployment Architecture

### Local Development
```yaml
docker-compose.yml:
  services:
    cosmos-val-1: validator node 1
    cosmos-val-2: validator node 2
    solana-validator: Solana validator
    secret-node-1: Secret Network node 1
    secret-node-2: Secret Network node 2
    indexer: Transaction indexer
    prometheus: Metrics collection
    grafana: Visualization
```

### Production Deployment
- **Cosmos**: Dedicated validators in geo-distributed nodes
- **Solana**: Mainnet-beta cluster
- **Secret Network**: Mainnet deployment
- **Frontend**: CDN-hosted static assets
- **Monitoring**: Distributed tracing and alerting

---

## 📊 System Metrics

| Metric | Value | Target |
|--------|-------|--------|
| **ZK Proof Time** | 5-30s | <60s |
| **Transaction Finality** | Solana: 400ms, Cosmos: 5s | <5s |
| **Concurrent Users** | 1000+ | 10,000 |
| **Daily Transactions** | 10,000+ | 100,000 |
| **Uptime** | 99.9% | 99.99% |

---

## 🔄 Integration Points

### Frontend to Solana
- Wallet connection via `window.solana`
- Contract interaction via Solana RPC
- Transaction signing via Phantom/Solflare

### Frontend to Cosmos
- Wallet connection via `window.keplr` / `window.leap` / `window.rabit`
- Contract interaction via CosmWasmClient
- Transaction signing via Keplr/Leap/Rabit

### Frontend to Secret
- Contract interaction via Secret Network RPC
- TEE attestation verification
- Encrypted query execution

### Cross-Chain Communication
- **Credentials**: Issued on Solana, verified on Cosmos
- **Nullifiers**: Registry on Cosmos prevents replay
- **PII**: Stored in Secret Network TEE
- **Proofs**: Generated client-side, verified on-chain

---

## 📝 Technical Specifications

### Smart Contract Languages
- **Solana**: Rust (Anchor Framework)
- **Cosmos**: Rust (CosmWasm)
- **Secret**: Rust (SecretTool)
- **Circuits**: Noir

### Frontend Stack
- **Framework**: Next.js 16.5.3
- **Language**: TypeScript 5.9.3
- **UI**: React 19.3.1 + Framer Motion
- **WASM**: Noir WASM v0.29.0

### Backend Stack
- **Language**: Rust 1.70+
- **SDK**: @cosmjs, @solana/web3.js
- **Crypto**: arkworks, blake3, sha2

---

## 🎯 Design Patterns

### Multi-Chain Architecture
- **Pattern**: Blockchain-agnostic client
- **Implementation**: Adapter pattern for each chain
- **Benefit**: Chain independence, easy addition

### Zero-Knowledge Privacy
- **Pattern**: Split inputs (public/private)
- **Implementation**: Noir circuit with Groth16
- **Benefit**: Privacy preservation

### Compliance-First
- **Pattern**: Gate operations on compliance status
- **Implementation**: Pre-check before mint/transfer
- **Benefit**: Regulatory compliance

### Progressive Enhancement
- **Pattern**: Fallback mechanisms
- **Implementation**: Multiple wallet support
- **Benefit**: User accessibility

---

## 📚 References

- [CosmWasm Documentation](https://docs.cosmos.network)
- [Solana Anchor Framework](https://anchor-lang.com)
- [Secret Network Docs](https://docs.secretnetwork.network)
- [Noir Language](https://noir-lang.org)
- [Arkworks](https://arkworks.org)

---

**Document Version:** 1.0.0  
**Last Updated:** 2024-12-25  
**Maintained By:** AEGIS Development Team
