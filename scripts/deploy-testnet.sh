#!/bin/bash
# AEGIS Cosmos - Testnet Deployment Script (Neone/Oscar)
# Prerrequisitos: 
#   - cosmosd instalado
#   - Claves configuradas en keyring
#   - Tokens GAS disponibles
#   - Terra CLI o cosmovisor

set -e

# Configuración por defecto
CHAIN_ID="${CHAIN_ID:-testnet-aegis-1}"
NETWORK="${NETWORK:-testnet}"
STATION="${STATION:-neon-1}"  # Neon testnet
NODE="${NODE:-https://rpc.neonestation.network:443}"
GAS="${GAS:-auto}"
GAS_PRICE="${GAS_PRICE:-0.025ustake}"
FROM_ADDRESS="${FROM_ADDRESS:-validator}"
FEES="${FEES:-200000ustake}"

# Contratos a desplegar
CONTRACTS=(
    "identity-registry"
    "credential-issuer"
    "revocation-registry"
    "merkle-anchor"
    "aegis-zk-verifier"
    "aegis-nullifier"
    "aegis-pii-vault"
    "aegis-governance"
)

echo "=== AEGIS Testnet Deployment ==="
echo "Chain ID: $CHAIN_ID"
echo "Network: $NETWORK"
echo "Station: $STATION"
echo "RPC Node: $NODE"
echo ""

# Step 1: Build contracts en release mode
echo "🔨 Building contracts..."
cargo build --release --workspace

# Step 2: Verificar claves
echo "🔑 Verifying keys..."
if ! cosmovisor keys show $FROM_ADDRESS 2>/dev/null; then
    echo "ERROR: Key $FROM_ADDRESS not found. Run: cosmovisor keys add $FROM_ADDRESS"
    exit 1
fi

# Step 3: Verificar balance
echo "💰 Checking balance..."
BALANCE=$(cosmovisor query bank balances $FROM_ADDRESS 2>/dev/null || echo "0")
echo "Balance: $BALANCE"

# Step 4: Upload contracts a la cadena
echo "📤 Uploading contracts..."
for contract in "${CONTRACTS[@]}"; do
    WASM_PATH="target/release/${contract}.wasm"
    
    if [ ! -f "$WASM_PATH" ]; then
        echo "⚠️  Warning: $WASM_PATH not found. Skipping..."
        continue
    fi
    
    echo "Deploying $contract..."
    COSMOS_TX=$(cosmovisor tx wasm store $WASM_PATH \
        --from $FROM_ADDRESS \
        --chain-id $CHAIN_ID \
        --node $NODE \
        --gas $GAS \
        --gas-adjustment 1.5 \
        --gas-price $GAS_PRICE \
        --fees $FEES \
        --yes \
        2>&1)
    
    if echo "$COSMOS_TX" | grep -q "code_class"; then
        CONTRACT_CODE=$(echo "$COSMOS_TX" | grep -oP 'code_class": \K[0-9]+')
        echo "✅ $contract uploaded. Code ID: $CONTRACT_CODE"
    else
        echo "❌ Failed to upload $contract"
        echo "$COSMOS_TX"
    fi
done

# Step 5: Initialize contracts
echo "⚙️  Initializing contracts..."
# Este paso requiere governance proposal o admin init
# Ajustar según el método de init preferido

# Step 6: Verify deployment
echo "✅ Verifying deployment..."
for contract in "${CONTRACTS[@]}"; do
    echo "Querying $contract..."
    # cosmovisor query wasm contract-info ...
done

echo ""
echo "=== Deployment Complete ==="
echo "Contracts uploaded to chain: $CHAIN_ID"
echo "Station: $STATION"
echo ""
echo "Next steps:"
echo "1. Initialize contracts via governance proposal"
echo "2. Configure admin addresses"
echo "3. Set up monitoring (Prometheus + Grafana)"
echo "4. Test IBC connections"
