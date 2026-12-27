# AEGIS Cosmos - Multi-sig Governance Configuration

## Production Multi-sig Setup

### Configuration Requirements

Para producción, se recomienda configurar governance con multi-sig para:
- Actualizaciones de contratos
- Modificaciones de configuración crítica
- Pauses emergencia
- Migraciones

### Multi-sig Wallet Setup

#### Opción 1: Cosmostation Multi-sig

```bash
# 1. Crear multi-sig wallet
cosmovisor tx authn multi-sig create aegis-multisig \
  --multisig-addresses=signer1,signer2,signer3 \
  --threshold=2 \
  --from=deployer
```

#### Opción 2: Safe (Gnosis) para Admin Keys

```javascript
// Configuration for 2-of-3 multi-sig
const safeConfig = {
  threshold: 2,
  signers: [
    { address: "0x...", role: "Security Lead" },
    { address: "0x...", role: "Engineering Lead" },
    { address: "0x...", role: "CTO" }
  ],
  emergency_threshold: 3,
  timelock_seconds: 86400
};
```

### Critical Actions Requiring Multi-sig

| Action | Threshold | Timelock |
|--------|-----------|----------|
| Contract Upgrade | 2-of-3 | 24h |
| Pause All Contracts | 2-of-3 | 0h |
| Admin Address Change | 3-of-3 | 48h |
| Merkle Root Reset | 3-of-3 | 72h |
| ZK Key Rotation | 2-of-3 | 24h |

### Security Best Practices

1. **Cold Storage:** Admin keys en cold storage (Ledger/Trezor)
2. **Multi-sig:** 2-of-3 mínimo para acciones críticas
3. **Rotation:** Rotar keys cada 6 meses
4. **Backup:** Múltiples backups en locations diferentes

---

*Documento de configuración multi-sig*
*Version: 1.0.0*
*Last Updated: Enero 2025*
