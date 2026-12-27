# AEGIS Cosmos - Operational Runbook

## Emergency Procedures

### 1. Contrato Comprometido

**Indicadores:**
- Movimientos no autorizados de tokens
- Credenciales emitidas sin KYC
- Merkle roots modificados sin autorización

**Acciones Inmediatas:**
```bash
# 1. Detener todos los contratos affected
cosmovisor tx wasm execute <contract_address> \
  --msg '{"toggle_pause":{"paused":true}}' \
  --from admin --gas auto

# 2. Notificar al equipo de seguridad
# 3. Investigar logs y eventos
cosmovisor query wasm events <contract_address>

# 4. Preparar migración si es necesario
```

**Timeline:**
- 0-5min: Detectar y confirmar incidente
- 5-15min: Pausar contratos afectados
- 15-60min: Investigar y preparar respuesta
- 60min+: Ejecutar migración o rollback

### 2. Brute Force Attack en Governance

**Indicadores:**
- Múltiples propuestas spam
- Votos anómalos de wallets nuevas
- Quorum manipulation attempts

**Acciones:**
```bash
# 1. Verificar logs de governance
cosmovisor query wasm contract <governance_addr> \
  --msg '{"proposal_list":{}}'

# 2. Si confirmada, actualizar governance config
cosmovisor tx wasm execute <governance_addr> \
  --msg '{
    "update_config": {
      "quorum_percent": 30,
      "voting_period_seconds": 86400
    }
  }' \
  --from admin
```

### 3. IBC Packet Storm

**Indicadores:**
- Múltiples packets IBC simultáneos
- High timeout rate
- Pending verifications backlog > 100

**Acciones:**
```bash
# 1. Verificar pending verifications
cosmovisor query wasm contract <zk_verifier_addr> \
  --msg '{"pending_verifications":{}}'

# 2. Si backlog crítico, pauser temporalmente
cosmovisor tx wasm execute <zk_verifier_addr> \
  --msg '{"toggle_pause":{"paused":true}}' \
  --from admin

# 3. Permitir procesamiento normalizado
```

## Routine Operations

### Daily Checks Script

```bash
#!/bin/bash
# scripts/daily-check.sh

echo "=== Daily Health Check ==="

# 1. Check node sync
BLOCK_HEIGHT=$(cosmovisor query status | grep -oP '"height":\K\d+')
echo "Chain height: $BLOCK_HEIGHT"

# 2. Check pending IBC verifications
PENDING=$(cosmovisor query wasm contract <zk_verifier> \
  --msg '{"pending_count":{}}' | grep -oP '\d+')
echo "Pending IBC: $PENDING"

# 3. Check Merkle roots
ROOT_HEIGHT=$(cosmovisor query wasm contract <merkle_anchor> \
  --msg '{"current_root":{}}' | grep -oP '"height":\K\d+')
echo "Merkle height: $ROOT_HEIGHT"

# 4. Check active proposals
PROPOSALS=$(cosmovisor query wasm contract <governance> \
  --msg '{"active_proposals":{}}' | grep -oP '\d+')
echo "Active proposals: $PROPOSALS"

# 5. Alert conditions
if [ "$PENDING" -gt 100 ]; then
  echo "⚠️ WARNING: High IBC pending count"
fi

if [ "$PROPOSALS" -gt 10 ]; then
  echo "⚠️ WARNING: High proposal volume"
fi
```

## Backup & Recovery

### Contract State Backup Script

```bash
#!/bin/bash
# scripts/backup-state.sh

BACKUP_DIR="/backup/aegis-$(date +%Y%m%d)"
mkdir -p "$BACKUP_DIR"

# Backup contract data
cosmovisor export > "$BACKUP_DIR/state_export.json"

# Backup keys
cp ~/.cosmovisor/keyring/* "$BACKUP_DIR/keys/" 2>/dev/null

# Verify backup
sha256sum "$BACKUP_DIR/state_export.json" > "$BACKUP_DIR/checksum.txt"

echo "Backup complete: $BACKUP_DIR"
```

### Recovery Procedure

```bash
#!/bin/bash
# scripts/restore-state.sh

BACKUP_FILE="$1"  # Path to backup
cosmovisor restore --restore-dir "$BACKUP_FILE"
```

## Contact Escalation

| Level | Role | Contact |
|-------|------|---------|
| L1 | On-call Engineer | ops-oncall@aegis.network |
| L2 | Security Team | security@aegis.network |
| L3 | Engineering Lead | lead@aegis.network |
| L4 | Executive | cto@aegis.network |

---

*Documento operacional para AEGIS Cosmos*
*Version: 1.0.0*
*Last Updated: Enero 2025*
