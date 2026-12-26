# AEGIS Architecture Decision Records

**Index of all ADRs**  
**Last Updated:** 2026-12-27

---

## ADR List

### ADR-001: CosmWasm sobre Cosmos SDK Nativo
**Status:** Accepted  
**Date:** 2026-12-27  
**Description:** Decision to use CosmWasm (Wasm/Rust) instead of Cosmos SDK native (Go) for all AEGIS contracts.

### ADR-002: Merkle Trees sobre ZK para Sincronización Cross-Chain
**Status:** Accepted  
**Date:** 2026-12-27  
**Description:** Adoption of Merkle Trees with Merkle Proofs for cross-chain state synchronization instead of direct ZK proofs.

### ADR-003: Secret Network para PII Vault
**Status:** Accepted  
**Date:** 2026-12-27  
**Description:** Integration with Secret Network for PII vault with real TEE encryption instead of simulated privacy.

### ADR-004: Groth16 sobre BN254 para Zero-Knowledge Proofs
**Status:** Accepted  
**Date:** 2026-12-27  
**Description:** Adoption of Groth16 with BN254 curve for ZK proofs due to optimal proof size and verification performance.

### ADR-005: IBC sobre Puentes Terceros para Cross-Chain
**Status:** Accepted  
**Date:** 2026-12-27  
**Description:** Use of IBC as primary cross-chain protocol with Merkle Proof bridge for non-IBC chains.

### ADR-006: Desarrollo Nativo sin Docker para Tooling
**Status:** Accepted  
**Date:** 2026-12-27  
**Description:** Native development approach without Docker for better performance, debugging, and production parity.

### ADR-007: Formato de Credencial Verificable (VC) W3C
**Status:** Accepted  
**Date:** 2026-12-27  
**Description:** Adoption of W3C Verifiable Credentials standard for AEGIS identity credentials.

### ADR-008: Estrategia de Migración de Contratos
**Status:** Accepted  
**Date:** 2026-12-27  
**Description:** Contract migration strategy with semantic versioning, admin permissions, and version-specific migrations.

---

## Quick Reference

| ADR | Topic | Decision | Key Benefit |
|-----|-------|----------|-------------|
| 001 | Runtime | CosmWasm vs Go | Security sandbox, upgradability |
| 002 | Cross-Chain | Merkle vs ZK | Simplicity, low cost |
| 003 | Privacy | Secret Network | Real TEE encryption |
| 004 | ZK | Groth16/BN254 | Compact proofs, fast verify |
| 005 | IBC | IBC + Merkle | Trust-minimized cross-chain |
| 006 | Dev | Native vs Docker | Performance, debugging |
| 007 | Identity | W3C VC | Industry standard, verification |
| 008 | Upgrade | Migration strategy | Safe contract upgrades |

---

## How to Contribute

To add a new ADR:

1. Copy the template from `docs/architecture/adr-template.md`
2. Create a new file `ADR-NNN-<slug>.md` where NNN is the next number
3. Fill in the sections: State, Context, Decision, Consequences, References
4. Update this INDEX.md with your ADR

## ADR Status Definitions

- **Proposed**: Draft, under discussion
- **Accepted**: Agreed upon, implementation in progress
- **Deprecated**: Superseded by newer ADR
- **Superseded**: Replaced by later ADR

---

## Implementation Status

| ADR | Implementation Status | Contract/Component |
|-----|----------------------|-------------------|
| 001 | ✅ Complete | All contracts use CosmWasm |
| 002 | 🔄 In Progress | merkle-anchor contract |
| 003 | ⏸️ Deferred | pii-vault refactor |
| 004 | ✅ Complete | zk-verifier contract |
| 005 | 🔄 In Progress | ibc_impl in zk-verifier |
| 006 | ✅ Complete | All scripts are bash native |
| 007 | ⏸️ Deferred | credential-issuer contract |
| 008 | 🔄 In Progress | migrate entry points |

---

## Version History

- v1.0 (2026-12-27): Initial ADR set created
- v0.1 (2026-12-26): Draft ADRs
