#!/bin/bash

# AEGIS Development Scripts

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Check if command exists
command_exists() {
    command -v "$1" >/dev/null 2>&1
}

# Print status
print_status() {
    echo -e "${GREEN}✓${NC} $1"
}

print_warning() {
    echo -e "${YELLOW}⚠${NC} $1"
}

print_error() {
    echo -e "${RED}✗${NC} $1"
}

# Check dependencies
check_dependencies() {
    echo "Checking dependencies..."
    
    local missing=0
    
    if ! command_exists cargo; then
        print_error "Cargo not found. Please install Rust via rustup."
        missing=1
    else
        print_status "Rust installed: $(cargo --version)"
    fi
    
    if ! command_exists node; then
        print_error "Node.js not found."
        missing=1
    else
        print_status "Node.js installed: $(node --version)"
    fi
    
    if ! command_exists pnpm; then
        print_warning "pnpm not found. Install with: npm install -g pnpm"
    else
        print_status "pnpm installed: $(pnpm --version)"
    fi
    
    if ! command_exists docker; then
        print_warning "Docker not found. Some features may not work."
    fi
    
    if [ $missing -eq 1 ]; then
        exit 1
    fi
}

# Build all contracts
build_all() {
    echo "Building all contracts..."
    
    echo "Building Cosmos contracts..."
    cargo build --release -p aegis-rwa -p aegis-zk-verifier -p aegis-nullifier -p aegis-governance
    
    echo "Building Solana modules..."
    cargo build --release -p aegis-credential-issuer -p aegis-aml-screening -p aegis-credential-store -p aegis-revocation-registry
    
    echo "Building shared libraries..."
    cargo build --release -p aegis-sdk -p aegis-types -p aegis-crypto
    
    print_status "Build completed successfully!"
}

# Run tests
run_tests() {
    echo "Running tests..."
    
    echo "Running Rust tests..."
    cargo test --workspace --all-targets --all-features
    
    if [ -d "frontend/aegis-web" ]; then
        echo "Running frontend tests..."
        cd frontend/aegis-web
        pnpm test
        cd ../..
    fi
    
    print_status "Tests completed successfully!"
}

# Clean build artifacts
clean_all() {
    echo "Cleaning build artifacts..."
    
    cargo clean
    rm -rf target
    
    if [ -d "frontend/aegis-web" ]; then
        cd frontend/aegis-web
        pnpm clean
        cd ../..
    fi
    
    print_status "Clean completed!"
}

# Format code
format_all() {
    echo "Formatting code..."
    
    cargo fmt --all
    
    if [ -d "frontend/aegis-web" ]; then
        cd frontend/aegis-web
        pnpm format
        cd ../..
    fi
    
    print_status "Formatting completed!"
}

# Lint code
lint_all() {
    echo "Linting code..."
    
    cargo clippy --workspace --all-targets --all-features -- -D warnings
    
    if [ -d "frontend/aegis-web" ]; then
        cd frontend/aegis-web
        pnpm lint
        cd ../..
    fi
    
    print_status "Linting completed!"
}

# Security audit
security_audit() {
    echo "Running security audit..."
    
    cargo audit || print_warning "cargo-audit not installed or failed"
    
    print_status "Security audit completed!"
}

# Start dev environment
start_dev() {
    echo "Starting development environment..."
    
    docker-compose up -d cosmos-testnet solana-validator
    
    print_status "Development environment started!"
    print_warning "Use 'make stop' to stop the services"
}

# Stop dev environment
stop_dev() {
    echo "Stopping development environment..."
    
    docker-compose down
    
    print_status "Development environment stopped!"
}

# Show status
show_status() {
    docker-compose ps
}

# Help
show_help() {
    echo "AEGIS Development Scripts"
    echo ""
    echo "Usage: make <command>"
    echo ""
    echo "Commands:"
    echo "  deps           Check dependencies"
    echo "  build          Build all contracts"
    echo "  test           Run all tests"
    echo "  clean          Clean build artifacts"
    echo "  format         Format all code"
    echo "  lint           Lint all code"
    echo "  audit          Run security audit"
    echo "  start          Start dev environment"
    echo "  stop           Stop dev environment"
    echo "  status         Show service status"
    echo "  help           Show this help"
}

# Main
case "$1" in
    deps)
        check_dependencies
        ;;
    build)
        build_all
        ;;
    test)
        run_tests
        ;;
    clean)
        clean_all
        ;;
    format)
        format_all
        ;;
    lint)
        lint_all
        ;;
    audit)
        security_audit
        ;;
    start)
        start_dev
        ;;
    stop)
        stop_dev
        ;;
    status)
        show_status
        ;;
    help|*)
        show_help
        ;;
esac
