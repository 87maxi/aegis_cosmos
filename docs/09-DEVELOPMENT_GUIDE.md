# 🧪 AEGIS Development & Testing Guide

> Complete guide for developing, testing, and analyzing the AEGIS system locally

---

## 📋 Table of Contents

1. [Development Environment Setup](#development-environment-setup)
2. [Contract Building & Deployment](#contract-building--deployment)
3. [Testing Infrastructure](#testing-infrastructure)
4. [State Verification](#state-verification)
5. [Debug & Analysis](#debug--analysis)
6. [System Architecture Diagrams](#system-architecture-diagrams)
7. [Cross-System Communication](#cross-system-communication)
8. [Running Both Systems Simultaneously](#running-both-systems-simultaneously)
9. [Performance Monitoring](#performance-monitoring)

---

## 🛠️ Development Environment Setup

### Minimum Requirements

```bash
# Rust Toolchain
rustup update stable
rustup component add rustfmt clippy

# Node.js
node --version  # >= v20
pnpm --version  # >= v8

# Docker
docker --version
docker-compose --version
```

### AEGIS-Specific Setup

```bash
# Clone repository
git clone https://github.com/aegis-network/aegis
cd aegis

# Initialize workspace
cargo workspace activate

# Generate environment template
cp .env.example .env.development
```

### Environment Configuration

```bash
# Edit .env.development
cp .env.development .env.local

# Cosmos Configuration
export COSMOS_CHAIN_ID=aegis-localnet
export COSMOS_RPC=http://localhost:26657
export COSMOS_LCD=http://localhost:1317
export COSMOS_KEYRING=test
export COSMOS_KEY_BACKEND=os

# Solana Configuration
export SOLANA_RPC=https://api.devnet.solana.com
export SOLANA_WS=wss://api.devnet.solana.com

# Secret Network
export SECRET_CHAIN_ID=secret-testnet
export SECRET_RPC=https://rpc.testnet.enclave.ky
export SECRET_LCD=https://api.testnet.enclave.ky

# Contract Addresses (populate after deployment)
export RWA_CONTRACT_ADDRESS=""
export ZK_VERIFIER_CONTRACT_ADDRESS=""
export GOVERNANCE_CONTRACT_ADDRESS=""
export PII_VAULT_ADDRESS=""
```

---

## 🏗️ Contract Building & Deployment

### Build Workspace

```bash
# Full workspace build
cargo build --workspace --release

# Specific contracts
cargo build -p aegis-rwa --release
cargo build -p aegis-zk-verifier --release
cargo build -p aegis-governance --release
cargo build -p aegis-pii-vault --release
```

### Generate Schemas

```bash
# RWA Contract Schema
cd contracts/cosmos/aegis-rwa
cargo schema

# ZK Verifier Schema
cd ../aegis-zk-verifier
cargo schema

# Governance Schema
cd ../aegis-governance
cargo schema

# PII Vault Schema
cd ../aegis-pii-vault
cargo schema
```

### Deploy to Localnet

```bash
# Initialize local Cosmos network
cd infra
docker-compose up -d cosmos-node

# Wait for node to sync
sleep 10

# Deploy RWA contract
cd contracts/cosmos/aegis-rwa
make deploy-localnet

# Deploy ZK Verifier
cd ../aegis-zk-verifier
make deploy-localnet

# Deploy Governance
cd ../aegis-governance
make deploy-localnet

# Save addresses
cp .env.example .env.deployed
# Update with actual addresses
```

---

## 🧪 Testing Infrastructure

### Contract Unit Tests

```bash
# All tests
cargo test --workspace

# Specific package
cargo test -p aegis-rwa

# With coverage
cargo tarpaulin --workspace --out Html

# See detailed output
cargo test -p aegis-rwa -- --nocapture
```

### Integration Tests

```bash
# Run all integration tests
pnpm test:integration

# Run specific test file
pnpm test:integration -- tests/rwa.test.ts

# Debug integration test
pnpm test:integration -- --inspect --test=aegis-rwa.test.ts
```

### End-to-End Tests

```bash
# Install Playwright
pnpm exec playwright install

# Run all E2E tests
pnpm test:e2e

# Debug mode
pnpm test:e2e --debug

# Specific test
pnpm test:e2e -- --grep="governance"
```

### Test Configuration

```typescript
// tests/setup.ts
import { AegisSDK } from '../shared/sdk';

let rwa: AegisSDK;
let zkVerifier: AegisSDK;
let governance: AegisSDK;

beforeAll(async () => {
  rwa = new AegisSDK(process.env.RWA_CONTRACT!);
  zkVerifier = new AegisSDK(process.env.ZK_VERIFIER_CONTRACT!);
  governance = new AegisSDK(process.env.GOVERNANCE_CONTRACT!);
  
  // Deploy test contracts if needed
  await deployTestContracts();
});

afterAll(async () => {
  // Cleanup
  await cleanupTestState();
});
```

---

## 📊 State Verification

### Cosmos Query Commands

```bash
# Check RWA token info
cosmd query contract <RWA_ADDRESS> '{"token_info":{}}'

# Query balances
cosmd query contract <RWA_ADDRESS> '{"balance":{"address":"<USER_ADDRESS>"}}'

# Query compliance status
cosmd query contract <RWA_ADDRESS> '{"compliance_status":{"address":"<USER_ADDRESS>"}}'

# Query governance proposals
cosmd query gov proposals --page=1 --limit=20

# Query proposal details
cosmd query gov proposal <ID> --indent=true

# Query proposal votes
cosmd query gov proposal <ID> votes --indent=true

# Query governance config
cosmd query gov params --indent=true
```

### Solana Query Commands

```bash
# Get program info
solana program info <PROGRAM_ADDRESS>

# Query account data
solana account <ACCOUNT_ADDRESS> --output json

# Get transactions
solana get-signatures-for-address <ACCOUNT_ADDRESS> --limit=50

# Search transactions by signature
solana transaction <SIGNATURE> --output json
```

### Secret Network Query

```bash
# Query PII Vault
curl -X POST https://rpc.testnet.enclave.ky \
  -H "Content-Type: application/json" \
  -d '{
    "jsonrpc":"2.0",
    "id":"0",
    "method":"eth_call",
    "params":[{
      "to":"<PII_VAULT_ADDRESS>",
      "data":"<ENCODED_QUERY>"
    },"latest"]
  }'
```

### Custom Verification Script

```typescript
// scripts/verify-state.ts
import { AegisSDK } from '../shared/sdk';

interface VerificationReport {
  timestamp: Date;
  rwa: {
    tokenInfo: any;
    config: any;
    metadata: any;
  };
  governance: {
    proposals: number;
    totalVotingPower: string;
    activeProposals: number;
  };
  zkVerifier: {
    registeredAlgorithms: number;
    defaultAlgorithm: string;
  };
}

async function verifySystemState(): Promise<VerificationReport> {
  const rwa = new AegisSDK(process.env.RWA_CONTRACT!);
  const governance = new AegisSDK(process.env.GOVERNANCE_CONTRACT!);
  const zkVerifier = new AegisSDK(process.env.ZK_VERIFIER_CONTRACT!);

  return {
    timestamp: new Date(),
    rwa: {
      tokenInfo: await rwa.queryTokenInfo(),
      config: await rwa.queryConfig(),
      metadata: await rwa.queryMetadata(),
    },
    governance: {
      proposals: await governance.queryProposalCount(),
      totalVotingPower: await governance.queryTotalVotingPower(),
      activeProposals: await governance.queryActiveProposalCount(),
    },
    zkVerifier: {
      registeredAlgorithms: await zkVerifier.queryRegisteredAlgorithmsCount(),
      defaultAlgorithm: await zkVerifier.queryDefaultAlgorithm(),
    },
  };
}

verifySystemState()
  .then(report => console.log(JSON.stringify(report, null, 2)))
  .catch(console.error);
```

---

## 🔍 Debug & Analysis

### Enable Debug Logging

```bash
# Rust contracts
export RUST_LOG=debug,cosmwasm_std=trace
cargo run --release --bin your-binary

# Frontend
export NEXT_PUBLIC_DEBUG=true
export NEXT_PUBLIC_LOG_LEVEL=debug
pnpm dev
```

### Transaction Analysis

```bash
# Get full transaction details
cosmd query tx <TX_HASH> --indent=true > tx_<TX_HASH>.json

# Extract events
cosmd query tx <TX_HASH> --indent=true | jq '.logs[0].events'

# Check gas usage
cosmd query tx <TX_HASH> --indent=true | jq '.gas_used'

# Analyze message
cosmd query tx <TX_HASH> --indent=true | jq '.tx.body.messages'
```

### Contract State Dump

```rust
// In contract or test
use cosmwasm_std::to_json_binary;

pub fn dump_state(deps: Deps) -> StdResult<String> {
    let config = CONFIG.load(deps.storage)?;
    let balance_count = BALANCES.keys(deps.storage, None, None, Order::Ascending).count();
    let proposal_count = PROPOSALS.keys(deps.storage, None, None, Order::Ascending).count();
    
    Ok(format!(
        r#"
Config:
  Name: {}
  Symbol: {}
  Total Supply: {}
  
Statistics:
  Balance Count: {}
  Proposal Count: {}
  Active Proposals: {}
"#,
        config.name,
        config.symbol,
        config.total_supply,
        balance_count,
        proposal_count,
        // Add more stats as needed
    ))
}
```

### Gas Profiling

```bash
# Measure gas for specific operation
cosmd tx contract execute <ADDRESS> \
  --message '{"mint":{"recipient":"...","amount":"1000"}}' \
  --gas 1000000 \
  --dry-run 2>&1 | grep "gas_wanted"

# Record actual gas used after execution
cosmd query tx <TX_HASH> | grep "gas_used"
```

### Event Log Analysis

```bash
# All events for contract
cosmd query events \
  --events 'contract_address=<ADDRESS>' \
  --paginate > events_all.json

# Filter by event type
cosmd query events \
  --events 'transfer' \
  --paginate > events_transfer.json

# Filter multiple events
cosmd query events \
  --events 'transfer,message,cosmos_msgs' \
  --paginate > events_combined.json
```

### Storage Pattern Analysis

```rust
// Analyze storage patterns
pub fn analyze_storage(deps: Deps) -> StdResult<StorageAnalysis> {
    // Count balances by type
    let balances: Vec<_> = BALANCES
        .range(deps.storage, None, None, Order::Ascending)
        .collect();
    
    // Count allowances by spender
    let allowances: Vec<_> = ALLOWANCES
        .range(deps.storage, None, None, Order::Ascending)
        .collect();
    
    // Count proposals by status
    let proposals: Vec<_> = PROPOSALS
        .range(deps.storage, None, None, Order::Ascending)
        .collect();
    
    Ok(StorageAnalysis {
        total_balances: balances.len(),
        total_allowances: allowances.len(),
        total_proposals: proposals.len(),
        // Add more metrics
    })
}
```

---

## 📈 System Architecture Diagrams

### A. Complete System Flow

```
┌─────────────────────────────────────────────────────────────────────┐
│                         AEGIS SYSTEM OVERVIEW                       │
└─────────────────────────────────────────────────────────────────────┘

┌─────────────────┐
│   User Browser  │
│   (Next.js App) │
└────────┬────────┘
         │
         ├───► Solana Devnet
         │     └─► AML Screening
         │     └─► KYC Verification
         │     └─► Credential Issuance
         │
         ├───► Cosmos Testnet
         │     └─► RWA Token (Mint/Transfer/Burn)
         │     └─► ZK Verifier (Groth16 Proof)
         │     └─► Governance (Proposals/Voting)
         │     └─► PII Vault (Encrypted Storage)
         │
         └───► Secret Network
               └─► TEE Enclave (Secure Decryption)

┌─────────────────────────────────────────────────────────────────────┐
│                         DATA FLOW                                   │
└─────────────────────────────────────────────────────────────────────┘

User Request
    │
    ├───► Compliance Check (Solana)
    │       └─► AML Screening
    │       └─► KYC Verification
    │       └─► Generate ZK Proof
    │
    ├───► RWA Operation (Cosmos)
    │       └─► Verify ZK Proof
    │       └─► Check Compliance
    │       └─► Execute Transfer/Mint/Burn
    │
    └───► Governance Action (Cosmos)
            └─► Submit Proposal
            └─► Cast Vote
            └─► Execute (after timelock)

┌─────────────────────────────────────────────────────────────────────┐
│                    SECURITY LAYERS                                  │
└─────────────────────────────────────────────────────────────────────┘

Layer 1: Client Authentication
├─ Multi-wallet support (7 wallets)
├─ Signature verification
└─ Rate limiting

Layer 2: Protocol Validation
├─ CW20 standard compliance
├─ ZK proof verification
├─ Compliance validation
└─ Time-based expiry checking

Layer 3: TEE Protection
├─ Encrypted PII storage
├─ Enclave attestation
└─ Secure decryption
```

### B. Contract Interaction Matrix

```
┌──────────────┬─────────┬─────────┬──────────┬───────────┬──────────┐
│              │ RWA     │ ZK      │ Gov     │ PII Vault │ Solana   │
├──────────────┼─────────┼─────────┼──────────┼───────────┼──────────┤
│ Mint Tokens  │    ✓    │    ✓    │          │           │          │
│ Transfer     │    ✓    │    ✓    │          │           │          │
│ Governance   │         │         │    ✓     │           │          │
│ Compliance   │    ✓    │    ✓    │    ✓     │    ✓      │    ✓     │
│ Veto         │         │         │    ✓     │           │          │
│ PII Storage  │         │         │          │    ✓      │          │
│ ZK Proof     │         │    ✓    │          │           │          │
│ IBC Cross-   │         │    ✓    │          │           │          │
└──────────────┴─────────┴─────────┴──────────┴───────────┴──────────┘
```

---

## 🔄 Cross-System Communication

### A. Cosmos → Solana

```typescript
// Bridge from Cosmos to Solana
export async function submitComplianceToSolana(
  userAddress: string,
  complianceData: ComplianceData
): Promise<Signature> {
  const programId = new PublicKey(process.env.AML_PROGRAM_ID!);
  
  const accountInfo = await getAccountInfo(programId);
  
  const transaction = new Transaction()
    .add(
      Instruction.fromCode(
        AML_PROGRAM_LAYOUT.encode('verifyCompliance', {
          user: new PublicKey(userAddress),
          data: complianceData
        })
      )
    );
  
  return await solanaProvider.signAndSend(transaction);
}
```

### B. Cosmos ↔ Cosmos (IBC)

```typescript
// IBC Packet Setup
export async function setupIBCChannel(
  fromAddress: string,
  toAddress: string
): Promise<IBCChannel> {
  const msg = {
    ibc_channel_open: {
      channel: {
        endpoint: {
          channel_id: 'channel-0',
          port_id: 'transfer'
        },
        counterparty_endpoint: {
          channel_id: 'channel-1',
          port_id: 'transfer'
        },
        order: 'ORDER_UNORDERED',
        version: 'cosmos-sdk-v0.46'
      }
    }
  };
  
  const response = await cosmwasmClient.execute(
    fromAddress,
    'cosmos.hub',
    [msg],
    'auto'
  );
  
  return response;
}
```

### C. Secret Network → Cosmos

```typescript
// Query PII Vault via Secret Network
export async function getPiiFromSecret(
  vaultAddress: string,
  userId: string,
  piiType: string
): Promise<DecryptedPII | null> {
  const query = {
    query: {
      smart: {
        contract_addr: vaultAddress,
        msg: {
          get_pii: {
            user_id: userId,
            pii_type: piiType
          }
        }
      }
    }
  };
  
  const response = await fetch(
    `${process.env.SECRET_RPC}/wasm/smart`,
    {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(query)
    }
  );
  
  return response.json();
}
```

---

## 🚀 Running Both Systems Simultaneously

### Method 1: Docker Compose (Recommended)

```yaml
# docker-compose.yml
version: '3.8'

services:
  # Cosmos Localnet
  cosmos:
    image: confio/gaia:5.0
    ports:
      - "26657:26657"  # RPC
      - "1317:1317"    # REST
    command: ["simd", "start", "--pruning=nothing"]
    volumes:
      - ./cosmos-data:/root/.gaia
    networks:
      - aegis-network

  # Solana Devnet
  solana:
    image: solana-labs/solana:latest
    ports:
      - "8899:8899"  # RPC
      - "8900:8900"  # RPC HTTPS
    command: ["solana-test-validator"]
    networks:
      - aegis-network

  # Secret Network
  secret:
    image: secretnetwork/allnodes:1.16
    ports:
      - "26657:26657"
      - "1317:1317"
    networks:
      - aegis-network

  # Frontend
  frontend:
    build: ./frontend
    ports:
      - "3000:3000"
    depends_on:
      - cosmos
      - solana
      - secret
    environment:
      - NEXT_PUBLIC_COSMOS_RPC=http://cosmos:26657
      - NEXT_PUBLIC_SOLANA_RPC=http://solana:8899
      - NEXT_PUBLIC_SECRET_RPC=http://secret:26657
    networks:
      - aegis-network

networks:
  aegis-network:
    driver: bridge
```

```bash
# Start all services
docker-compose up -d

# View logs
docker-compose logs -f cosmos solana secret frontend

# Stop all
docker-compose down
```

### Method 2: Separate Terminals

**Terminal 1: Cosmos Localnet**
```bash
# Start localnet
cd infra
./scripts/start-localnet.sh

# Deploy contracts
cd contracts/cosmos/aegis-rwa
make deploy-localnet
```

**Terminal 2: Solana Devnet**
```bash
# Start test validator
solana-test-validator

# Deploy programs
cd contracts/solana
anchor build
anchor deploy
```

**Terminal 3: Secret Network**
```bash
# Connect to testnet
export SECRET_RPC=https://rpc.testnet.enclave.ky

# Query state
curl -X POST $SECRET_RPC \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","method":"wasm/contract-state","params":{"contract_addr":"...","query":{"info":{}}},"id":1}'
```

**Terminal 4: Frontend**
```bash
# Start frontend
cd frontend
pnpm dev
```

---

## ⚡ Performance Monitoring

### Contract Metrics

```bash
# Transaction throughput
cosmd query block | grep 'txs'

# Block time
cosmd query block | grep 'time'

# Validator count
cosmd query validators | jq '.validators | length'
```

### Frontend Metrics

```bash
# Check bundle size
pnpm build
# Analyze bundle
pnpm analyze

# Performance metrics
# Open DevTools → Performance tab
```

### Custom Monitoring Script

```typescript
// scripts/monitor.ts
import { AegisSDK } from '../shared/sdk';

async function monitorSystemHealth() {
  const rwa = new AegisSDK(process.env.RWA_CONTRACT!);
  
  const metrics = {
    timestamp: new Date().toISOString(),
    tokenSupply: await rwa.queryTokenInfo(),
    totalBalances: await rwa.queryTotalBalances(),
    activeProposals: await governance.queryActiveProposals(),
  };
  
  console.log(JSON.stringify(metrics, null, 2));
  
  return metrics;
}

// Run every 5 minutes
setInterval(monitorSystemHealth, 5 * 60 * 1000);
```

---

## 📝 Next Steps

After running the system:

1. **Verify Deployment**: Check all contract addresses in `.env.deployed`
2. **Run Tests**: Execute the full test suite
3. **Monitor State**: Use the verification scripts
4. **Debug Issues**: Follow the debugging guide
5. **Analyze Performance**: Review metrics

For more detailed information:
- [Architecture](./docs/01-ARCHITECTURE.md)
- [Deployment Guide](./docs/05-DEPLOYMENT.md)
- [API Reference](./docs/06-API_REFERENCE.md)

---

**Happy Developing! 🚀**
