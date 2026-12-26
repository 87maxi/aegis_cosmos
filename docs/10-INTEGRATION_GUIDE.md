# 🧩 AEGIS System Integration Guide

> Complete guide for integrating and verifying the AEGIS system components

---

## 📋 Overview

This guide provides detailed instructions for:
1. **System Integration** - How components work together
2. **Verification Methods** - Testing and validation approaches
3. **Transaction Analysis** - Understanding and debugging transactions
4. **State Verification** - Checking contract states
5. **Cross-System Communication** - Interactions between chains

---

## 🔌 System Integration Points

### 1. AEGIS RWA Token Integration

#### Contract Address
```bash
RWA_CONTRACT=<CONTRACT_ADDRESS>
```

#### Core Functions
```rust
// Mint tokens (admin only)
{
  "mint": {
    "recipient": "address",
    "amount": "1000"
  }
}

// Transfer tokens (requires compliance)
{
  "transfer": {
    "recipient": "address",
    "amount": "500"
  }
}

// Set allowance
{
  "approve": {
    "spender": "address",
    "amount": "1000",
    "expires": null
  }
}
```

#### Required Queries
```bash
# Token info
cosmd query contract $RWA_CONTRACT '{"token_info":{}}'

# Balance
cosmd query contract $RWA_CONTRACT '{"balance":{"address":"<ADDR>"}}'

# Metadata
cosmd query contract $RWA_CONTRACT '{"metadata":{}}'

# Compliance status
cosmd query contract $RWA_CONTRACT '{"compliance_status":{"address":"<ADDR>"}}'
```

### 2. ZK Verifier Integration

#### Contract Address
```bash
ZK_VERIFIER=<CONTRACT_ADDRESS>
```

#### Verify Proof
```bash
# Submit ZK proof for verification
{
  "verify_proof": {
    "proof": "<BASE64_ENCODED_PROOF>",
    "inputs": ["<INPUT_1>", "<INPUT_2>"],
    "algorithm_version": "v1.0.0"
  }
}
```

#### Algorithm Management
```bash
# Register new algorithm
{
  "register_verification_key": {
    "algorithm_version": "v1.1.0",
    "verification_key": "<BASE64_KEY>",
    "algorithm_name": "ecdsa-secp256k1"
  }
}

# Get registered algorithms
cosmd query contract $ZK_VERIFIER '{"registered_algorithms":{}}'
```

### 3. Governance Integration

#### Contract Address
```bash
GOVERNANCE=<CONTRACT_ADDRESS>
```

#### Create Proposal
```bash
{
  "submit_proposal": {
    "title": "Update RWA Token Cap",
    "description": "Increase mint cap from 1M to 10M tokens",
    "actions": [
      {
        "custom": "<BASE64_PROPOSAL_ACTION>"
      }
    ]
  }
}
```

#### Cast Vote
```bash
{
  "vote": {
    "proposal_id": 1,
    "vote": "yes"
  }
}
```

#### Check Proposal Status
```bash
cosmd query gov proposal 1 --indent=true
cosmd query gov proposal 1 votes --indent=true
```

### 4. PII Vault Integration

#### Contract Address
```bash
PII_VAULT=<CONTRACT_ADDRESS>
```

#### Store Encrypted PII
```bash
{
  "store_pii": {
    "user_id": "user123",
    "pii_type": "passport",
    "encrypted_data": "<BASE64_ENCRYPTED_DATA>"
  }
}
```

#### Request Decryption (via TEE)
```bash
{
  "enclave_decrypt": {
    "user_id": "user123",
    "pii_type": "passport",
    "enclave_proof": "<ATTESTATION_PROOF>"
  }
}
```

---

## 🔍 Transaction Analysis

### A. Reading Transactions

```bash
# Get full transaction details
cosmd query tx <TX_HASH> --indent=true > tx_details.json

# Extract key information
cat tx_details.json | jq '{
  height: .height,
  txhash: .txhash,
  gas_used: .gas_used,
  events: .logs[0].events
}'

# Get events for contract interaction
cosmd query tx <TX_HASH> | grep -A 20 "contract_"
```

### B. Transaction Events

Common event types:
```json
{
  "type": "wasm",
  "attributes": [
    {"key": "action", "value": "mint"},
    {"key": "recipient", "value": "cosmos1..."},
    {"key": "amount", "value": "1000"}
  ]
}
```

### C. Trace Transaction Flow

```bash
# Full event trace
cosmd query tx <TX_HASH> --indent=true | \
  jq '.events[] | select(.type == "wasm") | .attributes[]'

# Contract invocation trace
cosmd query tx <TX_HASH> --indent=true | \
  jq '.tx.body.messages[] | select(.type == "/cosmwasm.wasm.v1.MsgExecuteContract")'
```

---

## 📊 State Verification

### Contract State Dump Script

```typescript
// scripts/dump-state.ts
import { AegisSDK } from '../shared/sdk';

interface StateDump {
  timestamp: string;
  rwa: {
    tokenInfo: any;
    config: any;
    metadata: any;
    mintCap: string;
    totalSupply: string;
  };
  zkVerifier: {
    algorithms: string[];
    defaultAlgorithm: string;
  };
  governance: {
    totalProposals: number;
    activeProposals: number[];
    nextProposalId: number;
  };
  piiVault: {
    totalRecords: number;
    decryptionPolicies: string[];
  };
}

async function dumpState(): Promise<StateDump> {
  const rwa = new AegisSDK(process.env.RWA_CONTRACT!);
  const zkVerifier = new AegisSDK(process.env.ZK_VERIFIER_CONTRACT!);
  const governance = new AegisSDK(process.env.GOVERNANCE_CONTRACT!);
  
  return {
    timestamp: new Date().toISOString(),
    rwa: {
      tokenInfo: await rwa.queryTokenInfo(),
      config: await rwa.queryConfig(),
      metadata: await rwa.queryMetadata(),
      mintCap: await rwa.queryMintCap(),
      totalSupply: await rwa.queryTotalSupply(),
    },
    zkVerifier: {
      algorithms: await zkVerifier.queryRegisteredAlgorithms(),
      defaultAlgorithm: await zkVerifier.queryDefaultAlgorithm(),
    },
    governance: {
      totalProposals: await governance.queryProposalCount(),
      activeProposals: await governance.queryActiveProposalIds(),
      nextProposalId: await governance.queryNextProposalId(),
    },
    piiVault: {
      totalRecords: await piiVault.queryTotalRecords(),
      decryptionPolicies: await piiVault.queryAllPolicies(),
    },
  };
}

// Save to file
dumpState().then(state => {
  console.log(JSON.stringify(state, null, 2));
  require('fs').writeFileSync('state_dump.json', JSON.stringify(state, null, 2));
});
```

### State Verification Checklist

```bash
# RWA Contract State
cosmd query contract $RWA_CONTRACT '{"token_info":{}}'
cosmd query contract $RWA_CONTRACT '{"config":{}}'
cosmd query contract $RWA_CONTRACT '{"metadata":{}}'
cosmd query contract $RWA_CONTRACT '{"minter":{}}'

# ZK Verifier State
cosmd query contract $ZK_VERIFIER '{"registered_algorithms":{}}'
cosmd query contract $ZK_VERIFIER '{"info":{}}'

# Governance State
cosmd query gov params
cosmd query gov proposals --limit=1

# PII Vault State
curl -X POST $SECRET_RPC \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","method":"wasm/contract-state","params":{"contract_addr":"<ADDR>","query":{"info":{}}},"id":1}'
```

---

## 🧪 Testing Scenarios

### Scenario 1: Full Compliance Flow

```bash
# 1. User submits KYC/AML data (Solana)
solana program invoke \
  --program-id $AML_PROGRAM \
  --account $USER_ACCOUNT \
  verify-compliance

# 2. Verify ZK proof (Cosmos)
cosmd tx contract execute $ZK_VERIFIER '{
  "verify_proof": {
    "proof": "<PROOF>",
    "inputs": [],
    "algorithm_version": "v1.0.0"
  }
}' --from admin

# 3. Mint tokens (Cosmos - RWA contract)
cosmd tx contract execute $RWA_CONTRACT '{
  "mint": {
    "recipient": "$USER_ADDRESS",
    "amount": "1000"
  }
}' --from admin

# 4. Verify compliance status
cosmd query contract $RWA_CONTRACT '{"compliance_status":{"address":"$USER_ADDRESS"}}'

# 5. Transfer tokens
cosmd tx contract execute $RWA_CONTRACT '{
  "transfer": {
    "recipient": "$OTHER_ADDRESS",
    "amount": "500"
  }
}' --from $USER_ADDRESS
```

### Scenario 2: Governance Proposal

```bash
# 1. Submit proposal
cosmd tx gov submit-proposal $GOVERNANCE '{
  "submit_proposal": {
    "title": "Update Threshold",
    "description": "Increase voting threshold to 60%",
    "actions": []
  }
}' --from admin

# 2. Vote on proposal
cosmd tx gov vote $GOVERNANCE 1 "yes" --from voter1

# 3. Check proposal status
cosmd query gov proposal 1

# 4. Wait for timelock to expire
sleep 3600  # 1 hour

# 5. Execute proposal
cosmd tx gov execute $GOVERNANCE 1 --from admin
```

### Scenario 3: PII Vault Operations

```bash
# 1. Store encrypted PII
curl -X POST $SECRET_RPC \
  -H "Content-Type: application/json" \
  -d '{
    "jsonrpc":"2.0",
    "method":"wasm/execute",
    "params":{
      "contract_addr":"<PII_VAULT_ADDRESS>",
      "msg":{
        "store_pii":{
          "user_id":"user123",
          "pii_type":"passport",
          "encrypted_data":"<BASE64_DATA>"
        }
      }
    },
    "id":1
  }'

# 2. Register enclave key
cosmd tx contract execute $PII_VAULT '{
  "enclave_register_key": {
    "algorithm": "aes-256-gcm",
    "version": "1.0.0",
    "verification_key": "<BASE64_KEY>",
    "metadata": "primary-key"
  }
}' --from admin

# 3. Set decryption policy
cosmd tx contract execute $PII_VAULT '{
  "set_decryption_policy": {
    "pii_type": "passport",
    "policy": "admin_only",
    "authorization": null
  }
}' --from admin

# 4. Request decryption (via enclave)
cosmd tx contract execute $PII_VAULT '{
  "enclave_decrypt": {
    "user_id": "user123",
    "pii_type": "passport",
    "enclave_proof": "<ATTESTATION>"
  }
}' --from admin
```

---

## 🔧 Debug Tools

### Contract Debug Mode

```bash
# Enable verbose logging
export RUST_LOG=debug
export RUST_BACKTRACE=1

# Run with logging
cosmd query contract $RWA_CONTRACT '{"compliance_status":{"address":"addr"}}'
```

### Gas Analysis

```bash
# Estimate gas before sending
cosmd tx contract execute $RWA_CONTRACT '{...}' \
  --gas 200000 \
  --gas-flags=estimate \
  --dry-run

# Get actual gas used
cosmd query tx <TX_HASH> | grep gas_used

# Compare estimates vs actual
echo "Estimated: 200000, Actual: $(cosmd query tx <TX_HASH> | grep gas_used)"
```

### State Inspection

```bash
# List all balances
cosmd query state $RWA_CONTRACT --flat | grep balance

# Check allowances
cosmd query state $RWA_CONTRACT --flat | grep allowance

# View proposal storage
cosmd query state $GOVERNANCE --flat | grep proposal
```

---

## 📈 Performance Metrics

### Network Performance

```bash
# Block height
cosmd query block | jq '.block.header.height'

# Block time
cosmd query block | jq '.block.header.time'

# Transaction count
cosmd query block | jq '.data.tx_results | length'

# Validator count
cosmd query validators | jq '.validators | length'
```

### Contract Performance

```typescript
// scripts/metrics.ts
async function measureContractPerformance() {
  const rwa = new AegisSDK(process.env.RWA_CONTRACT!);
  
  const start = Date.now();
  await rwa.queryTokenInfo();
  const queryTime = Date.now() - start;
  
  console.log(`Query took ${queryTime}ms`);
  
  // Compare with expected performance
  if (queryTime > 500) {
    console.warn('Performance warning: Query took longer than expected');
  }
}
```

---

## 🚨 Troubleshooting

### Common Issues

#### Issue: Compliance Check Fails
```bash
# Check if user has verified compliance
cosmd query contract $RWA_CONTRACT '{"compliance_status":{"address":"<ADDR>"}}'

# Verify ZK proof was submitted
cosmd query contract $ZK_VERIFIER '{"verification_records":{}}'

# Check nullifier registry
cosmd query contract $NULLIFIER '{"nullifiers":{}}'
```

#### Issue: Governance Vote Rejected
```bash
# Check if quorum is met
cosmd query gov proposal 1 | jq '.total_voting_power'

# Check if threshold is reached
cosmd query gov proposal 1 votes | jq '.yes_votes / total * 100'

# Verify voting period hasn't ended
cosmd query gov proposal 1 | jq '.voting_end_time'
```

#### Issue: TEE Decryption Fails
```bash
# Check enclave attestation status
cosmd query contract $PII_VAULT '{"enclave_status":{"enclave_id":"id"}}'

# Verify decryption policy
cosmd query contract $PII_VAULT '{"decryption_policy":{"pii_type":"passport"}}'

# Check if user is authorized
cosmd query contract $PII_VAULT '{"authorized_users":{}}'
```

---

## 📞 Support

- **Documentation**: [docs/](./docs/)
- **Testnet Faucet**: https://faucet.testnet.aegis.network
- **Explorer**: https://testnet.explorer.aegis.network
- **Issues**: https://github.com/aegis-network/aegis/issues

---

**For more details, see the main [README.md](../README.md)**
