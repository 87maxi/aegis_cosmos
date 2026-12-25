# AEGIS Frontend

RWA Tokenization Platform with ZK proofs, privacy-preserving KYC/AML, and cross-chain support.

## Features

- **Multi-chain Wallet Support**: MetaMask, Keplr, Juno Wallet
- **ZK Proof Generation**: Browser-based Noir WASM integration
- **Asset Registry**: Manage tokenized real-world assets
- **Compliance Checker**: KYC/AML verification with AEGIS_SOLANA integration
- **Cross-chain Messaging**: IBC protocol support for Cosmos SDK

## Tech Stack

- **Framework**: Next.js 14 (App Router)
- **Language**: TypeScript
- **Styling**: Tailwind CSS
- **Blockchain**: Ethers.js, CosmWasm Client
- **ZK Proofs**: Noir WASM (browser-based)
- **Wallets**: MetaMask, Keplr, Juno

## Architecture

```
frontend/
├── app/                 # Next.js App Router pages
│   ├── layout.tsx       # Root layout with WalletProvider
│   └── page.tsx         # Main dashboard
├── components/          # React components
│   ├── Navigation.tsx
│   ├── WalletProvider.tsx
│   ├── ZKProofGenerator.tsx
│   ├── AssetRegistry.tsx
│   └── ComplianceChecker.tsx
├── hooks/               # Custom React hooks
│   └── useWallet.ts
└── lib/                 # Utility libraries
    └── aegis-sdk.ts     # CosmWasm client wrapper
```

## Setup

```bash
cd frontend
npm install
npm run dev
```

## Smart Contract Integration

### CosmWasm Contracts
- `aegis-zk-verifier`: ZK proof verification
- `aegis-rwa`: RWA token management
- `aegis-pii-vault`: Privacy-preserving identity storage
- `aegis-nullifier`: Nullifier registry

### EVM Integration
- AEGIS_SOLANA credential-store (via bridge)
- NFT metadata contracts

## ZK Proof Generation

The frontend uses Noir WASM for browser-based proof generation:

```typescript
import { compile, prove, verify } from 'noir-wasm'

// Compile Noir circuit
const program = await compile('path/to/circuit.nr')

// Generate proof
const proof = await prove(program, publicInputs)

// Submit to contract
await contract.execute({ verify_proof: { proof, inputs } })
```

## Security Considerations

- All PII stored encrypted in Secret Network vault
- ZK proofs never reveal underlying data
- Cross-chain verification via IBC with timeout handling
- Admin-based access control for sensitive operations

## Development

### Running Tests

```bash
npm run test
```

### Building for Production

```bash
npm run build
npm start
```

## License

MIT License - See LICENSE file for details
