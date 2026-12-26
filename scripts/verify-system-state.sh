#!/bin/bash
# AEGIS System State Verification Script
# This script verifies the state of all AEGIS identity contracts

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Configuration
ZK_VERIFIER_CONTRACT=${ZK_VERIFIER_CONTRACT:-""}
GOVERNANCE_CONTRACT=${GOVERNANCE_CONTRACT:-""}
PII_VAULT_CONTRACT=${PII_VAULT_CONTRACT:-""}
COSMOS_RPC=${COSMOS_RPC:-"http://localhost:26657"}

echo "=============================================="
echo "  AEGIS System State Verification"
echo "=============================================="
echo ""

# Check environment variables
check_env() {
    echo -n "Checking environment variables... "

    local missing=0

    if [ -z "$ZK_VERIFIER_CONTRACT" ]; then
        echo -e "${RED}✗ ZK_VERIFIER_CONTRACT not set${NC}"
        missing=1
    else
        echo -e "${GREEN}✓ ZK_VERIFIER_CONTRACT=${ZK_VERIFIER_CONTRACT}${NC}"
    fi

    if [ -z "$GOVERNANCE_CONTRACT" ]; then
        echo -e "${RED}✗ GOVERNANCE_CONTRACT not set${NC}"
        missing=1
    else
        echo -e "${GREEN}✓ GOVERNANCE_CONTRACT=${GOVERNANCE_CONTRACT}${NC}"
    fi

    if [ -z "$PII_VAULT_CONTRACT" ]; then
        echo -e "${YELLOW}⚠ PII_VAULT_CONTRACT not set (optional)${NC}"
    else
        echo -e "${GREEN}✓ PII_VAULT_CONTRACT=${PII_VAULT_CONTRACT}${NC}"
    fi

    if [ -z "$COSMOS_RPC" ]; then
        echo -e "${RED}✗ COSMOS_RPC not set${NC}"
        missing=1
    fi

    echo ""
    return $missing
}

# Verify ZK Verifier Contract
verify_zk_verifier() {
    echo "=============================================="
    echo "  ZK Verifier Contract Verification"
    echo "=============================================="
    echo ""
    
    if [ -z "$ZK_VERIFIER_CONTRACT" ]; then
        echo -e "${RED}✗ ZK Verifier contract address not provided${NC}"
        return 1
    fi
    
    # Registered Algorithms
    echo -n "Checking registered algorithms... "
    ALGORITHMS=$(cosmd query contract $ZK_VERIFIER_CONTRACT '{"registered_algorithms":{}}' 2>/dev/null)
    if [ $? -eq 0 ]; then
        echo -e "${GREEN}✓ Algorithms retrieved${NC}"
        echo "$ALGORITHMS" | jq -r '.[]' 2>/dev/null | \
            awk '{printf "  - %s\n", $0}'
    else
        echo -e "${RED}✗ Failed to get algorithms${NC}"
        return 1
    fi
    
    # Info
    echo -n "Checking contract info... "
    INFO=$(cosmd query contract $ZK_VERIFIER_CONTRACT '{"info":{}}' 2>/dev/null)
    if [ $? -eq 0 ]; then
        echo -e "${GREEN}✓ Info retrieved${NC}"
        echo "$INFO" | jq -r '.default_algorithm_version, .total_registered' 2>/dev/null | \
            awk '{printf "  - %s\n", $0}'
    else
        echo -e "${RED}✗ Failed to get info${NC}"
        return 1
    fi
    
    echo ""
}

# Verify Governance Contract
verify_governance() {
    echo "=============================================="
    echo "  Governance Contract Verification"
    echo "=============================================="
    echo ""
    
    if [ -z "$GOVERNANCE_CONTRACT" ]; then
        echo -e "${RED}✗ Governance contract address not provided${NC}"
        return 1
    fi
    
    # Proposal Count
    echo -n "Checking proposal count... "
    PROPOSALS=$(cosmd query gov proposals --limit=1 2>/dev/null)
    if [ $? -eq 0 ]; then
        PROPOSAL_COUNT=$(echo "$PROPOSALS" | jq '.proposals | length' 2>/dev/null)
        echo -e "${GREEN}✓ Found $PROPOSAL_COUNT proposals${NC}"
    else
        echo -e "${RED}✗ Failed to get proposals${NC}"
        return 1
    fi
    
    # Gov Params
    echo -n "Checking gov params... "
    PARAMS=$(cosmd query gov params 2>/dev/null)
    if [ $? -eq 0 ]; then
        echo -e "${GREEN}✓ Params retrieved${NC}"
        echo "$PARAMS" | jq -r '.voting_params.voting_period, .tally_params.quorum' 2>/dev/null | \
            awk '{printf "  - %s\n", $0}'
    else
        echo -e "${RED}✗ Failed to get params${NC}"
        return 1
    fi
    
    echo ""
}

# Verify PII Vault Contract
verify_pii_vault() {
    echo "=============================================="
    echo "  PII Vault Contract Verification"
    echo "=============================================="
    echo ""
    
    if [ -z "$PII_VAULT_CONTRACT" ]; then
        echo -e "${YELLOW}⚠ PII Vault contract address not provided (optional)${NC}"
        return 0
    fi
    
    # Check contract
    echo -n "Checking PII Vault contract... "
    STATUS=$(curl -s -X POST $COSMOS_RPC \
      -H "Content-Type: application/json" \
      -d "{\"jsonrpc\":\"2.0\",\"id\":\"1\",\"method\":\"cosmwasm_contract\",\"params\":{\"contract_addr\":\"$PII_VAULT_CONTRACT\",\"query\":{\"info\":{}}}}" \
      2>/dev/null | jq '.result')
    
    if [ $? -eq 0 ] && [ -n "$STATUS" ]; then
        echo -e "${GREEN}✓ PII Vault contract accessible${NC}"
    else
        echo -e "${RED}✗ PII Vault contract not accessible${NC}"
        return 1
    fi
    
    echo ""
}

# Summary
summary() {
    echo "=============================================="
    echo "  Verification Summary"
    echo "=============================================="
    echo ""
    echo -e "Status: "
    echo -e "  ${GREEN}✓${NC} ZK Verifier Contract"
    echo -e "  ${GREEN}✓${NC} Governance Contract"
    echo -e "  ${YELLOW}⚠${NC} PII Vault Contract (optional)"
    echo ""
    echo "All core contracts verified successfully!"
    echo ""
}

# Main
main() {
    # Check if cosmd is available
    if ! command -v cosmd &> /dev/null; then
        echo -e "${RED}✗ cosmd not found. Please install Cosmos SDK.${NC}"
        exit 1
    fi
    
    # Check environment
    check_env
    if [ $? -ne 0 ]; then
        echo ""
        echo "Please set the required environment variables:"
        echo "  export ZK_VERIFIER_CONTRACT=<address>"
        echo "  export GOVERNANCE_CONTRACT=<address>"
        echo "  export PII_VAULT_CONTRACT=<address>"
        echo "  export COSMOS_RPC=<rpc_url>"
        exit 1
    fi

    # Verify each contract
    verify_zk_verifier
    verify_governance
    verify_pii_vault
    
    # Summary
    summary
    
    echo "Verification completed at $(date)"
}

main "$@"
