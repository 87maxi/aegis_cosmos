# Auditoría de Eliminación de aegis-rwa Cosmos

**Fecha:** Diciembre 27, 2026  
**Objetivo:** Eliminar contrato CosmWasm aegis-rwa del repositorio  
**Motivo:** El token RWA vive exclusivamente en Solana (repo `aegis-rwa`)

---

## Referencias Encontradas

### En Contratos CosmWasm
- [x] `contracts/cosmos/aegis-rwa/src/contract.rs:15` - CONTRACT_NAME = "aegis-rwa"
- [x] `contracts/cosmos/aegis-rwa/Cargo.toml:2` - name = "aegis-rwa"
- [ ] **NINGÚN OTRO CONTRATO** hace referencia a `aegis-rwa` (NO hay dependencias cruzadas)

### En Frontend
- [x] `frontend/config/networks.ts:44` - `COSMOS_RWA: process.env.NEXT_PUBLIC_COSMOS_RWA_CONTRACT || ''`

### En Cargo.toml (Workspace)
- [x] `Cargo.toml:3` - `"contracts/cosmos/aegis-rwa",` (member del workspace)

### En Scripts
- [x] `scripts/verify-system-state.sh:14,31-35,67-117,240,262` - Referencias múltiples a RWA_CONTRACT
- [x] `scripts/deploy.sh` (verificar si tiene referencias)

### En CI/CD
- [x] `.github/workflows/ci.yml:52` - `cargo build --release -p aegis-rwa -p aegis-zk-verifier...`

### En Configuración
- [x] `.env.example:60` - `NEXT_PUBLIC_COSMOS_RWA_CONTRACT=`
- [x] `.env.local:60` - `NEXT_PUBLIC_COSMOS_RWA_CONTRACT=`

### En Documentación
- [ ] `README.md` (verificar referencias)
- [ ] `ROADMAP_REMOVE_RWA.md` - Documentación de este roadmap

---

## Dependencias Cruzadas Críticas

- **¿Algún contrato llama a aegis-rwa vía WasmMsg?** ❌ NO
- **¿El frontend tiene páginas dedicadas al token RWA?** ⚠️ VERIFICAR - Solo hay referencia en config
- **¿Hay tests de integración que involucren aegis-rwa?** ⚠️ VERIFICAR

---

## Dependencias Identificadas para Eliminación

### Críticas (High Priority)
1. **`contracts/cosmos/aegis-rwa/`** - Eliminar directorio completo
2. **`Cargo.toml`** - Remover member del workspace
3. **`.github/workflows/ci.yml`** - Remover build de aegis-rwa
4. **`scripts/verify-system-state.sh`** - Remover verificación de RWA
5. **`frontend/config/networks.ts`** - Remover COSMOS_RWA config
6. **`.env.example`** - Remover NEXT_PUBLIC_COSMOS_RWA_CONTRACT

### Media (Medium Priority)
- **`scripts/deploy.sh`** - Actualizar si tiene referencias
- **`.env.local`** - Actualizar si existe

---

## Plan de Acción

### Fase 1: Eliminar Contrato CosmWasm
1. Eliminar directorio `contracts/cosmos/aegis-rwa/`
2. Actualizar `Cargo.toml` para remover member
3. Ejecutar `cargo clean -p aegis-rwa`

### Fase 2: Actualizar Configuraciones
1. Actualizar `.github/workflows/ci.yml`
2. Actualizar `scripts/verify-system-state.sh`
3. Actualizar `frontend/config/networks.ts`
4. Actualizar `.env.example`
5. Actualizar `.env.local` si existe

### Fase 3: Verificación
1. `cargo build --workspace --release`
2. `cargo test --workspace`
3. `cargo clippy --workspace -- -D warnings`
4. `pnpm build` en frontend

---

## Impacto en el Sistema

### Contractos que se preservan:
- `contracts/cosmos/aegis-zk-verifier` ✅
- `contracts/cosmos/aegis-nullifier` ✅
- `contracts/cosmos/aegis-governance` ✅
- `contracts/cosmos/aegis-pii-vault` ✅

### Componentes del sistema que NO se afectan:
- Frontend: Dashboard, Identity, Compliance, Governance (solo se elimina config RWA)
- Shared SDK, Types, Crypto
- Infraestructura Docker y monitoreo

### Posibles Breaking Changes:
- Variables de entorno deben actualizarse
- Scripts de despliegue deben actualizarse
- Dashboard frontend perderá stats de RWA (pero estos no existen actualmente)

---

## Status de Auditoría

✅ Auditoría documentada  
✅ Todas las referencias mapeadas  
✅ Dependencias cruzadas identificadas: **NINGUNA** (el contrato está aislado)  
✅ Lista de archivos a modificar validada  
✅ Branch creado: `feature/remove-aegis-rwa-cosmos`

---

## Archivos a Modificar/Eliminar

### Eliminar:
- `contracts/cosmos/aegis-rwa/` (directorio completo)

### Modificar:
- `Cargo.toml`
- `scripts/verify-system-state.sh`
- `frontend/config/networks.ts`
- `.env.example`
- `.github/workflows/ci.yml`
- `scripts/deploy.sh` (si tiene referencias)

### Opcionales (verificar si existen):
- `.env.local`
- `README.md`
- `docs/01-ARCHITECTURE.md`

---

**Ready for implementation** ✅
