# AEGIS Docker Configuration

# Build arguments
ARG RUST_VERSION=1.75.0
ARG NODE_VERSION=20

# Base image
FROM rust:${RUST_VERSION}-slim as builder

# Install dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    llvm-dev \
    clang \
    && rm -rf /var/lib/apt/lists/*

# Set working directory
WORKDIR /app

# Copy Cargo.toml and Cargo.lock
COPY Cargo.toml Cargo.toml
COPY Cargo.lock Cargo.lock

# Copy source files
COPY contracts/ contracts/
COPY shared/ shared/

# Build contracts
RUN cargo build --release --target wasm32-unknown-unknown -p aegis-zk-verifier
RUN cargo build --release --target wasm32-unknown-unknown -p aegis-rwa
RUN cargo build --release --target wasm32-unknown-unknown -p aegis-nullifier
RUN cargo build --release --target wasm32-unknown-unknown -p aegis-governance
RUN cargo build --release --target wasm32-unknown-unknown -p aegis-pii-vault

# Frontend builder
FROM node:${NODE_VERSION}-alpine as frontend-builder

WORKDIR /app

COPY frontend/package.json frontend/package-lock.json* ./
RUN npm install

COPY frontend/ .

RUN npm run build

# Final image
FROM scratch

COPY --from=builder /app/target/wasm32-unknown-unknown/release/aegis-zk-verifier.wasm ./contracts/
COPY --from=builder /app/target/wasm32-unknown-unknown/release/aegis-rwa.wasm ./contracts/
COPY --from=builder /app/target/wasm32-unknown-unknown/release/aegis-nullifier.wasm ./contracts/
COPY --from=builder /app/target/wasm32-unknown-unknown/release/aegis-governance.wasm ./contracts/
COPY --from=builder /app/target/wasm32-unknown-unknown/release/aegis-pii-vault.wasm ./contracts/

COPY --from=frontend-builder /app/out ./frontend

EXPOSE 3000

CMD ["./aegis-server"]
