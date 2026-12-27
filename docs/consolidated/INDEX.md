# AEGIS Cosmos - Documentation Index

## Overview

This index provides a complete map of all documentation for the AEGIS Cosmos Identity and Compliance Network. All documentation is consolidated in the `docs/consolidated/` directory for easy reference and maintenance.

---

## Core Documentation

### Architecture & Design

| Document | Description |
|----------|-------------|
| [ARCHITECTURE.md](ARCHITECTURE.md) | Master architecture documentation with system design, contracts, and technology stack |
| [ADRS.md](ADRS.md) | All 8 Architecture Decision Records (ADRs) consolidated |
| [IMPLEMENTATION.md](IMPLEMENTATION.md) | Complete implementation status of all roadmap phases |

### Security

| Document | Description |
|----------|-------------|
| [SECURITY.md](SECURITY.md) | Complete threat model, attack vectors, and security controls |

### Operations

| Document | Description |
|----------|-------------|
| [OPERATIONS.md](OPERATIONS.md) | Observability stack, Prometheus metrics, Grafana dashboards, alerting rules |

### Integration

| Document | Description |
|----------|-------------|
| [INTEGRATION.md](INTEGRATION.md) | Cross-chain integration patterns (IBC, Solana, EVM) |

---

## Additional Documentation (Preserved)

These documents are preserved in their original locations for reference:

### Architecture (Original Location)

| Document | Path |
|----------|------|
| ADR-001: CosmWasm vs Native | `docs/architecture/ADR-001-cosmwasm-vs-native.md` |
| ADR-002: Merkle Trees | `docs/architecture/ADR-002-merkle-trees.md` |
| ADR-003: Secret Network | `docs/architecture/ADR-003-secret-network.md` |
| ADR-004: Groth16 | `docs/architecture/ADR-004-groth16.md` |
| ADR-005: IBC | `docs/architecture/ADR-005-ibc.md` |
| ADR-006: Native Dev | `docs/architecture/ADR-006-native-dev.md` |
| ADR-007: VC Format | `docs/architecture/ADR-007-vc-format.md` |
| ADR-008: Migration | `docs/architecture/ADR-008-migration-strategy.md` |
| ADR Index | `docs/architecture/INDEX.md` |

### Security (Original Location)

| Document | Path |
|----------|------|
| Threat Model | `docs/security/threat-model.md` |

### Observability (Original Location)

| Document | Path |
|----------|------|
| Prometheus Metrics | `docs/observability/prometheus-metrics.md` |
| Infrastructure | `docs/observability/INFRASTRUCTURE.md` |

### Audit (Original Location)

| Document | Path |
|----------|------|
| Audit Preparation | `docs/audit/AUDIT_PREPARATION.md` |

### Integration (Original Location)

| Document | Path |
|----------|------|
| Solana RWA Integration | `docs/integration/SOLANA_RWA_INTEGRATION.md` |

### Runbooks (Original Location)

| Document | Path |
|----------|------|
| Operational Runbook | `docs/runbooks/OPERATIONAL_RUNBOOK.md` |

### Governance (Original Location)

| Document | Path |
|----------|------|
| Multi-Sig Configuration | `docs/governance/MULTISIG_CONFIGURATION.md` |

---

## Documentation Structure

```
docs/
├── consolidated/           # Master documentation (NEW)
│   ├── INDEX.md           # This file
│   ├── ARCHITECTURE.md    # Architecture overview
│   ├── ADRS.md            # All ADRs consolidated
│   ├── IMPLEMENTATION.md  # Implementation status
│   ├── SECURITY.md        # Threat model
│   ├── OPERATIONS.md      # Monitoring & observability
│   ├── INTEGRATION.md     # Cross-chain integration
│   └── [Future docs]
│
├── architecture/          # Individual ADRs (PRESERVED)
│   ├── ADR-001-*.md
│   ├── ADR-002-*.md
│   ├── ADR-003-*.md
│   ├── ADR-004-*.md
│   ├── ADR-005-*.md
│   ├── ADR-006-*.md
│   ├── ADR-007-*.md
│   ├── ADR-008-*.md
│   └── INDEX.md
│
├── security/              # Threat model (PRESERVED)
│   └── threat-model.md
│
├── observability/         # Monitoring docs (PRESERVED)
│   ├── prometheus-metrics.md
│   ├── INFRASTRUCTURE.md
│   └── grafana/
│       └── overview-dashboard.json
│
├── audit/                 # Audit prep (PRESERVED)
│   └── AUDIT_PREPARATION.md
│
├── integration/           # Solana integration (PRESERVED)
│   └── SOLANA_RWA_INTEGRATION.md
│
├── runbooks/              # Operational procedures (PRESERVED)
│   └── OPERATIONAL_RUNBOOK.md
│
└── governance/            # Multi-sig config (PRESERVED)
    └── MULTISIG_CONFIGURATION.md
```

---

## Quick Reference

### For Developers

1. **Start Here**: [ARCHITECTURE.md](ARCHITECTURE.md)
2. **Development Setup**: Check individual docs in their preserved locations
3. **Code Standards**: See `.rustfmt.toml`, `.clippy.toml`
4. **Testing**: See [IMPLEMENTATION.md](IMPLEMENTATION.md)

### For Security Auditors

1. **Threat Model**: [SECURITY.md](SECURITY.md)
2. **Security Controls**: See [SECURITY.md](SECURITY.md) section 6
3. **Audit Prep**: `docs/audit/AUDIT_PREPARATION.md`

### For Operations Team

1. **Monitoring**: [OPERATIONS.md](OPERATIONS.md)
2. **Alerting Rules**: See [OPERATIONS.md](OPERATIONS.md) section 4
3. **Runbooks**: `docs/runbooks/OPERATIONAL_RUNBOOK.md`

### For Integrators

1. **Cross-Chain**: [INTEGRATION.md](INTEGRATION.md)
2. **IBC Setup**: See `docs/architecture/ADR-005-ibc.md`
3. **Solana Integration**: `docs/integration/SOLANA_RWA_INTEGRATION.md`

---

## Document Version

- **Version**: 1.0.0
- **Last Updated**: January 2025
- **Status**: Active
- **Maintained by**: AEGIS Documentation Team

---

*This index consolidates all AEGIS Cosmos documentation for easy reference. Individual ADRs and original docs are preserved in their respective directories for detailed reference.*
