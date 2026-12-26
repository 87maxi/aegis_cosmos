Tool web_fetch does not exists.
# 🗑️ Roadmap de Eliminación del Contrato `aegis-rwa` en `aegis_cosmos`

**ADR-009 Complementario · Plan de Ejecución Quirúrgica**  
**Versión:** 1.0.0  
**Fecha:** 27 de Diciembre de 2026  
**Alcance:** Repositorio `aegis_cosmos` (contrato CosmWasm + frontend Next.js)  
**Dependencia Arquitectónica:** El token RWA vive ahora exclusivamente en `aegis-rwa` (Solana)

---


## 2. Análisis de Impacto

### 2.1 Componentes Afectados en `aegis_cosmos`

| Componente | Tipo | Acción | Prioridad |
|------------|------|--------|-----------|
| `contracts/cosmos/aegis-rwa/` | Contrato CosmWasm | 🗑️ Eliminar | 🔴 Crítica |
| `contracts/cosmos/aegis-rwa/src/` | Código fuente | 🗑️ Eliminar | 🔴 Crítica |
| `contracts/cosmos/aegis-rwa/tests/` | Tests unitarios | 🗑️ Eliminar | 🔴 Crítica |
| `Cargo.toml` (workspace) | Configuración | ✏️ Modificar | 🔴 Crítica |
| `frontend/aegis-web/` | Aplicación Next.js | ✏️ Modificar | 🔴 Crítica |
| `scripts/verify-state.ts` | Scripts de verificación | ✏️ Modificar | 🟡 Alta |
| `docs/01-ARCHITECTURE.md` | Documentación | ✏️ Modificar | 🟡 Alta |
| `docs/02-IMPLEMENTATION.md` | Documentación | ✏️ Modificar | 🟡 Alta |
| `README.md` | Documentación principal | ✏️ Modificar | 🟡 Alta |
| `infra/docker-compose.yml` | Infraestructura | ✏️ Verificar | 🟢 Media |
| `.env.example` | Configuración | ✏️ Modificar | 🟢 Media |

### 2.2 Componentes NO Afectados (Preservar)

| Componente | Razón |
|------------|-------|
| `contracts/cosmos/aegis-zk-verifier/` | Es parte de la capa de identidad |
| `contracts/cosmos/aegis-nullifier/` | Es parte de la capa de identidad |
| `contracts/cosmos/aegis-governance/` | Goberna parámetros de compliance |
| `contracts/cosmos/aegis-pii-vault/` | Almacena PII cifrada |
| `shared/sdk/`, `shared/types/`, `shared/crypto/` | Utilidades compartidas |
| Frontend: secciones de KYC, ZK proofs, governance | No tocan RWA |

### 2.3 Dependencias Cruzadas a Verificar

Antes de eliminar, se debe confirmar que **ningún otro contrato** depende de `aegis-rwa`:

```bash
# Verificar imports en otros contratos
grep -r "aegis-rwa\|aegis_rwa" contracts/cosmos/ --include="*.rs"
grep -r "aegis-rwa\|aegis_rwa" shared/ --include="*.rs"
```

Si aparecen referencias, deben refactorizarse **antes** de la eliminación.

---

## 3. Fase 0: Auditoría Pre-Eliminación

**Duración:** 1 día  
**Objetivo:** Mapear exhaustivamente todas las dependencias antes de tocar código.

### 3.1 Inventario de Referencias al Contrato RWA

#### 3.1.1 Búsqueda en Código Rust

```bash
# Desde la raíz del repositorio
cd aegis_cosmos

# Buscar referencias en contratos CosmWasm
grep -rn "aegis-rwa\|aegis_rwa\|AegisRwa\|AEGIS_RWA" \
  --include="*.rs" \
  --include="*.toml" \
  --exclude-dir=target \
  .

# Buscar imports específicos del crate
grep -rn "use aegis_rwa\|use crate::aegis_rwa" \
  --include="*.rs" \
  .
```

#### 3.1.2 Búsqueda en Frontend

```bash
# Buscar referencias en el frontend Next.js
grep -rn "aegis-rwa\|aegis_rwa\|RWA_CONTRACT\|rwa_contract\|token_info" \
  frontend/ \
  --include="*.ts" \
  --include="*.tsx" \
  --include="*.js" \
  --include="*.jsx" \
  --include="*.json"
```

#### 3.1.3 Búsqueda en Configuración y Scripts

```bash
# Buscar en scripts, CI/CD, y configuración
grep -rn "aegis-rwa\|aegis_rwa" \
  scripts/ \
  .github/ \
  infra/ \
  docs/ \
  .env* \
  *.md
```

### 3.2 Matriz de Dependencias

Crear un documento `AUDIT_RWA_REMOVAL.md` con la siguiente estructura:

```markdown
# Auditoría de Eliminación de aegis-rwa

## Referencias Encontradas

### En Contratos CosmWasm
- [ ] contracts/cosmos/X/src/Y.rs: línea Z - descripción
- [ ] ...

### En Frontend
- [ ] frontend/aegis-web/src/components/X.tsx: línea Z - descripción
- [ ] ...

### En Configuración
- [ ] Cargo.toml: línea Z - descripción
- [ ] ...

### En Documentación
- [ ] README.md: línea Z - descripción
- [ ] ...

## Dependencias Cruzadas Críticas
- ¿Algún contrato llama a aegis-rwa vía WasmMsg? [SÍ/NO]
- ¿El frontend tiene páginas dedicadas al token RWA? [SÍ/NO]
- ¿Hay tests de integración que involucren aegis-rwa? [SÍ/NO]

## Plan de Acción
[Lista ordenada de cambios]
```

### 3.3 Criterios de Aceptación de Fase 0

- [ ] Auditoría documentada en `AUDIT_RWA_REMOVAL.md`
- [ ] Todas las referencias mapeadas y clasificadas
- [ ] Dependencias cruzadas identificadas y resueltas (si existen)
- [ ] Lista de archivos a modificar/eliminar validada por el equipo
- [ ] Branch de git creado: `feature/remove-aegis-rwa-cosmos`

---

## 4. Fase 1: Eliminación del Contrato CosmWasm

**Duración:** 1 día  
**Dependencias:** Fase 0 completada  
**Objetivo:** Eliminar físicamente el contrato y sus artefactos.

### 4.1 Eliminación del Directorio del Contrato

```bash
# Desde la raíz del repositorio
cd aegis_cosmos

# 1. Eliminar el directorio del contrato
rm -rf contracts/cosmos/aegis-rwa/

# 2. Verificar que no queden artefactos compilados
rm -f target/wasm32-unknown-unknown/release/aegis_rwa.wasm
rm -f target/wasm32-unknown-unknown/release/aegis_rwa.wasm.opt
rm -f target/wasm32-unknown-unknown/release/aegis_rwa*.d

# 3. Limpiar cache de cargo para el crate eliminado
cargo clean -p aegis-rwa 2>/dev/null || true
```

### 4.2 Actualización del `Cargo.toml` del Workspace

```toml
# Cargo.toml (ANTES)
[workspace]
members = [
    "contracts/cosmos/aegis-rwa",              # ← ELIMINAR
    "contracts/cosmos/aegis-zk-verifier",
    "contracts/cosmos/aegis-nullifier",
    "contracts/cosmos/aegis-governance",
    "contracts/cosmos/aegis-pii-vault",
    "shared/sdk",
    "shared/types",
    "shared/crypto",
]
```

```toml
# Cargo.toml (DESPUÉS)
[workspace]
members = [
    "contracts/cosmos/aegis-zk-verifier",
    "contracts/cosmos/aegis-nullifier",
    "contracts/cosmos/aegis-governance",
    "contracts/cosmos/aegis-pii-vault",
    "shared/sdk",
    "shared/types",
    "shared/crypto",
]
resolver = "2"

[workspace.package]
version = "0.2.0"  # ← Incrementar versión por breaking change
edition = "2021"
authors = ["AEGIS Team"]
license = "MIT OR Apache-2.0"
```

### 4.3 Limpieza de Dependencias en `shared/`

Si los crates `shared/sdk`, `shared/types` o `shared/crypto` tenían dependencias específicas para el contrato RWA (ej. tipos CW20, utilidades de allowance), deben revisarse:

```bash
# Verificar si shared/types tiene tipos exclusivos de RWA
grep -rn "cw20\|Cw20\|TokenInfo\|Allowance" shared/types/src/
```

**Decisión:**
- Si los tipos CW20 se usan en otros contratos → **preservar**
- Si son exclusivos de `aegis-rwa` → **eliminar**

### 4.4 Verificación de Compilación

```bash
# Verificar que el workspace compila sin el contrato eliminado
cargo build --workspace --release

# Verificar que los tests pasan
cargo test --workspace

# Verificar que no hay warnings de crates faltantes
cargo clippy --workspace -- -D warnings
```

### 4.5 Criterios de Aceptación de Fase 1

- [ ] Directorio `contracts/cosmos/aegis-rwa/` eliminado
- [ ] `Cargo.toml` actualizado sin la entrada del contrato
- [ ] `cargo build --workspace` compila exitosamente
- [ ] `cargo test --workspace` pasa sin fallos
- [ ] `cargo clippy --workspace -- -D warnings` sin warnings
- [ ] Commit realizado: `chore: remove aegis-rwa contract from cosmos workspace`

---

## 5. Fase 2: Limpieza de Workspace y CI/CD

**Duración:** 0.5 días  
**Dependencias:** Fase 1 completada  
**Objetivo:** Eliminar referencias en pipelines, scripts y configuración.

### 5.1 Actualización de Scripts de Despliegue

**Archivo: `scripts/deploy.sh`**

```bash
# ANTES
deploy_contract "aegis_rwa"
deploy_contract "aegis_zk_verifier"
deploy_contract "aegis_nullifier"
deploy_contract "aegis_governance"
deploy_contract "aegis_pii_vault"

# DESPUÉS
deploy_contract "aegis_zk_verifier"
deploy_contract "aegis_nullifier"
deploy_contract "aegis_governance"
deploy_contract "aegis_pii_vault"
```

**Archivo: `scripts/init-local.sh`**

Eliminar cualquier referencia a la instanciación del contrato RWA en la cadena local.

### 5.2 Actualización de GitHub Actions

**Archivo: `.github/workflows/ci.yml`**

```yaml
# ANTES (si existía referencia explícita)
- name: Build aegis-rwa
  run: cargo build -p aegis-rwa --release

# DESPUÉS: eliminar el job específico
# El job genérico "cargo build --workspace" ya cubre los contratos restantes
```

**Archivo: `.github/workflows/release.yml`**

Eliminar la publicación del artefacto `aegis_rwa.wasm` en los releases.

### 5.3 Actualización de `.env.example`

```env
# ANTES
# =====================================================
# AEGIS RWA Token Contract
# =====================================================
AEGIS_RWA_CONTRACT=cosmos1...
NEXT_PUBLIC_RWA_CONTRACT=cosmos1...

# DESPUÉS: eliminar esta sección completamente
```



Verificar que no haya variables de entorno o volúmenes específicos del contrato RWA:

```yaml
# Eliminar si existe:
environment:
  - NEXT_PUBLIC_RWA_CONTRACT=...  # ← ELIMINAR
```

### 5.5 Criterios de Aceptación de Fase 2

- [ ] Scripts de despliegue actualizados
- [ ] GitHub Actions sin referencias a `aegis-rwa`
- [ ] `.env.example` limpio
- [ ] `docker-compose.yml` verificado
- [ ] Commit: `chore: remove aegis-rwa references from CI/CD and scripts`

---

## 6. Fase 3: Modificaciones del Frontend

**Duración:** 2-3 días  
**Dependencias:** Fase 1 completada  
**Objetivo:** Eliminar todas las UI, componentes, hooks y páginas relacionadas con el token RWA en Cosmos.

> ⚠️ **Nota importante:** El frontend tiene dos contextos distintos:
> - **Cosmos (aegis_cosmos):** Aquí se **elimina** todo lo relacionado con RWA
> - **Solana (aegis-rwa):** Aquí se **preserva** la lógica RWA (no se toca en este roadmap)

### 6.1 Auditoría del Frontend

Primero, mapear qué existe en el frontend relacionado con RWA:

```bash
cd frontend/aegis-web

# Buscar páginas relacionadas con RWA
find src/app -name "*rwa*" -o -name "*token*" -o -name "*mint*" -o -name "*transfer*"

# Buscar componentes
find src/components -name "*Rwa*" -o -name "*Token*" -o -name "*Mint*"

# Buscar hooks
find src/hooks -name "*rwa*" -o -name "*token*"

# Buscar servicios/API clients
grep -rn "RWA\|rwa\|token_info\|mint\|burn" src/ \
  --include="*.ts" --include="*.tsx"
```

### 6.2 Eliminación de Páginas RWA

**Estructura típica de Next.js App Router a limpiar:**

```
src/app/
├── (dashboard)/
│   ├── rwa/                    # ← ELIMINAR DIRECTORIO COMPLETO
│   │   ├── page.tsx
│   │   ├── mint/
│   │   │   └── page.tsx
│   │   ├── transfer/
│   │   │   └── page.tsx
│   │   └── balance/
│   │       └── page.tsx
│   ├── identity/               # ← PRESERVAR (es parte de la capa de identidad)
│   ├── compliance/             # ← PRESERVAR
│   └── governance/             # ← PRESERVAR
```

```bash
# Eliminar páginas RWA
rm -rf src/app/\(dashboard\)/rwa/
rm -rf src/app/rwa/  # si existe en otra ruta
```

### 6.3 Eliminación de Componentes RWA

**Componentes a eliminar:**

```bash
# Componentes específicos de RWA
rm -f src/components/rwa/TokenInfo.tsx
rm -f src/components/rwa/MintForm.tsx
rm -f src/components/rwa/TransferForm.tsx
rm -f src/components/rwa/BalanceDisplay.tsx
rm -f src/components/rwa/AllowanceManager.tsx
rm -f src/components/rwa/ComplianceChecker.tsx  # si es exclusivo de RWA Cosmos

# Si existe un directorio completo
rm -rf src/components/rwa/
```

**Componentes a PRESERVAR (son de la capa de identidad):**

```
src/components/identity/
├── DidRegistration.tsx         # ✅ PRESERVAR
├── CredentialViewer.tsx        # ✅ PRESERVAR
└── KycStatus.tsx               # ✅ PRESERVAR

src/components/compliance/
├── ZkProofGenerator.tsx        # ✅ PRESERVAR
├── NullifierChecker.tsx        # ✅ PRESERVAR
└── PiiVaultManager.tsx         # ✅ PRESERVAR
```

### 6.4 Eliminación de Hooks Personalizados

```bash
# Hooks específicos de RWA Cosmos
rm -f src/hooks/useRwaToken.ts
rm -f src/hooks/useRwaBalance.ts
rm -f src/hooks/useRwaCompliance.ts
rm -f src/hooks/useRwaAllowance.ts
rm -f src/hooks/useRwaContract.ts
```

### 6.5 Modificación del SDK/Cliente de Cosmos

**Archivo: `src/lib/cosmos/client.ts` (o similar)**

```typescript
// ANTES
export class AegisCosmosClient {
  private rwaContract: string;
  private zkVerifierContract: string;
  private nullifierContract: string;
  // ...

  constructor(config: CosmosConfig) {
    this.rwaContract = config.rwaContract;           // ← ELIMINAR
    this.zkVerifierContract = config.zkVerifierContract;
    this.nullifierContract = config.nullifierContract;
    // ...
  }

  // Métodos RWA a eliminar
  async queryTokenInfo(): Promise<TokenInfoResponse> { ... }      // ← ELIMINAR
  async queryBalance(address: string): Promise<Uint128> { ... }   // ← ELIMINAR
  async executeMint(recipient: string, amount: Uint128) { ... }   // ← ELIMINAR
  async executeTransfer(recipient: string, amount: Uint128) { ... } // ← ELIMINAR
  async executeApprove(spender: string, amount: Uint128) { ... }  // ← ELIMINAR
  async executeBurn(amount: Uint128) { ... }                      // ← ELIMINAR

  // Métodos de identidad a PRESERVAR
  async verifyProof(proof: string, inputs: string[]): Promise<boolean> { ... }
  async registerNullifier(hash: string): Promise<void> { ... }
  // ...
}
```

```typescript
// DESPUÉS
export class AegisCosmosClient {
  private zkVerifierContract: string;
  private nullifierContract: string;
  private governanceContract: string;
  private piiVaultContract: string;
  // ...

  constructor(config: CosmosConfig) {
    this.zkVerifierContract = config.zkVerifierContract;
    this.nullifierContract = config.nullifierContract;
    this.governanceContract = config.governanceContract;
    this.piiVaultContract = config.piiVaultContract;
  }

  // Solo métodos de identidad y compliance
  async verifyProof(proof: string, inputs: string[]): Promise<boolean> { ... }
  async registerNullifier(hash: string): Promise<void> { ... }
  async queryComplianceStatus(address: string): Promise<ComplianceStatus> { ... }
  // ...
}
```

### 6.6 Actualización de Tipos TypeScript

**Archivo: `src/types/cosmos.ts`**

```typescript
// ANTES
export interface CosmosConfig {
  rpcUrl: string;
  chainId: string;
  rwaContract: string;              // ← ELIMINAR
  zkVerifierContract: string;
  nullifierContract: string;
  // ...
}

export interface TokenInfoResponse {  // ← ELIMINAR (si es exclusivo de RWA)
  name: string;
  symbol: string;
  decimals: number;
  total_supply: string;
}

export interface BalanceResponse {    // ← ELIMINAR
  balance: string;
}

// ... otros tipos RWA

// DESPUÉS
export interface CosmosConfig {
  rpcUrl: string;
  chainId: string;
  zkVerifierContract: string;
  nullifierContract: string;
  governanceContract: string;
  piiVaultContract: string;
  identityRegistryContract?: string;      // ← NUEVO (Fase 2 del roadmap maestro)
  credentialIssuerContract?: string;      // ← NUEVO
  merkleAnchorContract?: string;          // ← NUEVO
}

// Preservar solo tipos de identidad/compliance
export interface ProofVerificationResult {
  valid: boolean;
  algorithmVersion: string;
  timestamp: number;
}

export interface ComplianceStatus {
  kycVerified: boolean;
  amlVerified: boolean;
  lastVerifiedAt?: number;
}
```

### 6.7 Actualización de Variables de Entorno del Frontend

**Archivo: `frontend/aegis-web/.env.local` (y `.env.example`)**

```env
# ANTES
NEXT_PUBLIC_COSMOS_RPC_URL=http://localhost:26657
NEXT_PUBLIC_COSMOS_LCD_URL=http://localhost:1317
NEXT_PUBLIC_CHAIN_ID=aegis-localnet
NEXT_PUBLIC_RWA_CONTRACT=cosmos1abc...          # ← ELIMINAR
NEXT_PUBLIC_ZK_VERIFIER_CONTRACT=cosmos1def...  # ← PRESERVAR
NEXT_PUBLIC_NULLIFIER_CONTRACT=cosmos1ghi...    # ← PRESERVAR

# DESPUÉS
NEXT_PUBLIC_COSMOS_RPC_URL=http://localhost:26657
NEXT_PUBLIC_COSMOS_LCD_URL=http://localhost:1317
NEXT_PUBLIC_CHAIN_ID=aegis-localnet
NEXT_PUBLIC_ZK_VERIFIER_CONTRACT=cosmos1def...
NEXT_PUBLIC_NULLIFIER_CONTRACT=cosmos1ghi...
NEXT_PUBLIC_GOVERNANCE_CONTRACT=cosmos1jkl...
NEXT_PUBLIC_PII_VAULT_CONTRACT=cosmos1mno...
```

### 6.8 Actualización de Navegación y Sidebar

**Archivo: `src/components/layout/Sidebar.tsx` (o similar)**

```tsx
// ANTES
const navigation = [
  { name: 'Dashboard', href: '/dashboard', icon: HomeIcon },
  { name: 'RWA Token', href: '/dashboard/rwa', icon: CurrencyDollarIcon },  // ← ELIMINAR
  { name: 'Mint', href: '/dashboard/rwa/mint', icon: PlusCircleIcon },      // ← ELIMINAR
  { name: 'Transfer', href: '/dashboard/rwa/transfer', icon: ArrowRightIcon }, // ← ELIMINAR
  { name: 'Identity', href: '/dashboard/identity', icon: UserIcon },        // ← PRESERVAR
  { name: 'Compliance', href: '/dashboard/compliance', icon: ShieldCheckIcon }, // ← PRESERVAR
  { name: 'Governance', href: '/dashboard/governance', icon: ScaleIcon },   // ← PRESERVAR
];

// DESPUÉS
const navigation = [
  { name: 'Dashboard', href: '/dashboard', icon: HomeIcon },
  { name: 'Identity', href: '/dashboard/identity', icon: UserIcon },
  { name: 'Compliance', href: '/dashboard/compliance', icon: ShieldCheckIcon },
  { name: 'ZK Proofs', href: '/dashboard/zk-proofs', icon: LockClosedIcon },
  { name: 'Governance', href: '/dashboard/governance', icon: ScaleIcon },
];
```

### 6.9 Actualización del Dashboard Principal

**Archivo: `src/app/(dashboard)/page.tsx`**

```tsx
// ANTES: Dashboard con cards de RWA
export default function DashboardPage() {
  return (
    <div>
      <StatsGrid>
        <StatCard title="Total Supply" value={totalSupply} />      {/* ← ELIMINAR */}
        <StatCard title="Holders" value={holdersCount} />          {/* ← ELIMINAR */}
        <StatCard title="Transfers" value={transferCount} />       {/* ← ELIMINAR */}
        <StatCard title="Identities" value={identitiesCount} />    {/* ← PRESERVAR */}
        <StatCard title="Credentials" value={credentialsCount} />  {/* ← PRESERVAR */}
        <StatCard title="ZK Proofs" value={proofsCount} />         {/* ← PRESERVAR */}
      </StatsGrid>
      
      <RecentActivity>
        <ActivityItem type="transfer" />   {/* ← ELIMINAR */}
        <ActivityItem type="mint" />       {/* ← ELIMINAR */}
        <ActivityItem type="credential_issued" />  {/* ← PRESERVAR */}
        <ActivityItem type="proof_verified" />     {/* ← PRESERVAR */}
      </RecentActivity>
    </div>
  );
}

// DESPUÉS: Dashboard enfocado en identidad
export default function DashboardPage() {
  return (
    <div>
      <StatsGrid>
        <StatCard title="Registered Identities" value={identitiesCount} />
        <StatCard title="Active Credentials" value={credentialsCount} />
        <StatCard title="ZK Proofs Verified" value={proofsCount} />
        <StatCard title="Current Merkle Root" value={shortenHash(currentRoot)} />
        <StatCard title="Pending Revocations" value={revocationsCount} />
        <StatCard title="Active Proposals" value={proposalsCount} />
      </StatsGrid>
      
      <RecentActivity>
        <ActivityItem type="credential_issued" />
        <ActivityItem type="proof_verified" />
        <ActivityItem type="identity_registered" />
        <ActivityItem type="merkle_root_updated" />
      </RecentActivity>
    </div>
  );
}
```

### 6.10 Limpieza de Dependencias en `package.json`

```json
// ANTES (si había dependencias específicas de RWA)
{
  "dependencies": {
    "@cosmjs/cosmwasm-stargate": "^0.32.0",
    "@cosmjs/stargate": "^0.32.0",
    "cw20-js": "^1.0.0",        // ← ELIMINAR si existe y no se usa en otros lados
    "rwa-sdk": "^0.1.0"         // ← ELIMINAR si es específico de RWA Cosmos
  }
}

// DESPUÉS
{
  "dependencies": {
    "@cosmjs/cosmwasm-stargate": "^0.32.0",
    "@cosmjs/stargate": "^0.32.0"
  }
}
```

### 6.11 Actualización de Tests del Frontend

```bash
# Eliminar tests específicos de RWA
rm -f src/__tests__/rwa/*.test.tsx
rm -f src/__tests__/hooks/useRwaToken.test.ts
rm -f src/__tests__/components/MintForm.test.tsx
rm -f src/__tests__/components/TransferForm.test.tsx

# Actualizar tests de integración
# En src/__tests__/integration/cosmos-client.test.ts:
# - Eliminar describe('RWA Contract', () => { ... })
# - Preservar describe('ZK Verifier', () => { ... })
# - Preservar describe('Nullifier', () => { ... })
```

### 6.12 Verificación de Build del Frontend

```bash
cd frontend/aegis-web

# Instalar dependencias limpias
rm -rf node_modules
pnpm install

# Verificar que compila sin errores
pnpm build

# Ejecutar linter
pnpm lint

# Ejecutar tests
pnpm test

# Verificar que no quedan imports rotos
pnpm type-check  # o tsc --noEmit
```

### 6.13 Criterios de Aceptación de Fase 3

- [ ] Todas las páginas RWA eliminadas del router de Next.js
- [ ] Todos los componentes RWA eliminados
- [ ] Todos los hooks RWA eliminados
- [ ] Cliente Cosmos sin métodos RWA
- [ ] Tipos TypeScript actualizados
- [ ] Variables de entorno limpias
- [ ] Navegación/sidebar actualizada
- [ ] Dashboard principal refleja solo identidad/compliance
- [ ] `pnpm build` compila sin errores
- [ ] `pnpm lint` sin warnings
- [ ] `pnpm test` pasa todos los tests
- [ ] Commit: `feat(frontend): remove RWA token UI, focus on identity layer`

---

## 7. Fase 4: Actualización de Infraestructura

**Duración:** 0.5 días  
**Dependencias:** Fases 1-3 completadas  
**Objetivo:** Ajustar la infraestructura local y de despliegue.

### 7.1 Verificación de `docker-compose.yml`

```yaml
# Verificar que el servicio aegis-web no tenga variables RWA
services:
  aegis-web:
    build:
      context: ./frontend/aegis-web
      dockerfile: Dockerfile
    ports:
      - "3000:3000"
    environment:
      - NEXT_PUBLIC_COSMOS_RPC_URL=http://cosmos-testnet:26657
      - NEXT_PUBLIC_ZK_VERIFIER_CONTRACT=${ZK_VERIFIER_CONTRACT}
      - NEXT_PUBLIC_NULLIFIER_CONTRACT=${NULLIFIER_CONTRACT}
      # ← SIN NEXT_PUBLIC_RWA_CONTRACT
```

### 7.2 Actualización de Scripts de Inicialización

**Archivo: `scripts/setup-frontend.sh`**

```bash
#!/bin/bash
# Generar .env.local del frontend sin referencia a RWA

cat > frontend/aegis-web/.env.local << EOF
NEXT_PUBLIC_COSMOS_RPC_URL=http://localhost:26657
NEXT_PUBLIC_COSMOS_LCD_URL=http://localhost:1317
NEXT_PUBLIC_CHAIN_ID=aegis-localnet
NEXT_PUBLIC_ZK_VERIFIER_CONTRACT=$ZK_VERIFIER_ADDRESS
NEXT_PUBLIC_NULLIFIER_CONTRACT=$NULLIFIER_ADDRESS
NEXT_PUBLIC_GOVERNANCE_CONTRACT=$GOVERNANCE_ADDRESS
NEXT_PUBLIC_PII_VAULT_CONTRACT=$PII_VAULT_ADDRESS
EOF
```

### 7.3 Criterios de Aceptación de Fase 4

- [ ] `docker-compose.yml` sin variables RWA
- [ ] Scripts de setup actualizados
- [ ] `docker-compose up` levanta el stack completo sin errores
- [ ] Frontend accesible en `localhost:3000` sin referencias a RWA
- [ ] Commit: `chore(infra): remove RWA references from docker-compose`

---

## 8. Fase 5: Documentación y ADRs

**Duración:** 1 día  
**Dependencias:** Fases 1-4 completadas  
**Objetivo:** Documentar la decisión y actualizar toda la documentación.

### 8.1 Creación del ADR-009 Formal

**Archivo: `docs/architecture/ADR-009-rwa-separation.md`**

```markdown
# ADR-009: Separación de Responsabilidades RWA/Identity

## Estado
Accepted

## Contexto
El repositorio `aegis_cosmos` contenía un contrato `aegis-rwa` que tokenizaba activos
RWA directamente en Cosmos. Paralelamente, el repositorio `aegis-rwa` (Solana) tenía
su propio programa de tokenización con hooks de cumplimiento.

Esta duplicación generaba:
- Ambigüedad sobre la fuente de verdad del activo
- Duplicación de lógica de compliance
- Complejidad innecesaria en la arquitectura multi-cadena

## Decisiones

### Opciones Consideradas

1. **Mantener ambos contratos RWA** (rechazada)
   - Pros: Redundancia
   - Contras: Inconsistencia de estado, complejidad

2. **Unificar en un solo repositorio** (rechazada)
   - Pros: Simplicidad
   - Contras: Pierde ventajas de cada ecosistema

3. **Separar responsabilidades por ecosistema** (aceptada)
   - Pros: Claridad arquitectónica, aprovecha fortalezas de cada cadena
   - Contras: Requiere puente de identidad cross-chain

### Decisión Final

- `aegis_cosmos` se convierte en **Identity Provider** (Web3 OAuth2)
  - Emite credenciales verificables (VCs)
  - Gestiona KYC/AML
  - Genera Merkle Roots de identidades válidas
  - NO tokeniza activos

- `aegis-rwa` (Solana) se convierte en **Resource Server**
  - Tokeniza RWA con Token-2022
  - Ejecuta transferencias con hooks de cumplimiento
  - Verifica inclusiones en Merkle Roots de Cosmos
  - NO gestiona KYC directamente

## Consecuencias

### Positivas
- Arquitectura clara y mantenible
- Cada repositorio tiene responsabilidad única (SRP)
- Mejor aprovechamiento de las capacidades de cada cadena
- Más fácil de auditar

### Negativas
- Requiere implementación de puente de identidad (Merkle Roots vía IBC/relayer)
- El contrato CosmWasm RWA existente debe eliminarse
- El frontend de Cosmos pierde funcionalidad de token

### Neutrales
- Migración de código no trivial pero acotada

## Implementación

Ver roadmap de eliminación en `docs/runbooks/rwa-removal.md`.

## Revisión

Esta decisión se revisará si:
- Se decide agregar un token de gobernanza nativo en Cosmos
- Cambian los requisitos regulatorios
- Se identifica una ventaja técnica clara de tener RWA en Cosmos
```

### 8.2 Actualización del README Principal

**Archivo: `README.md`**

```markdown
# 🛡️ AEGIS COSMOS - Identity & Compliance Engine

> **Web3 OAuth2 Provider** - Motor de Identidad y Cumplimiento Institucional

---

## 📖 Overview

**AEGIS COSMOS** es la capa soberana de gestión de identidad y cumplimiento normativo
de la red AEGIS. Actúa como un "Web3 OAuth2" que certifica identidades y estados de
cumplimiento para múltiples cadenas de ejecución (Solana RWA, DAOs, protocolos DeFi).

### Capacidades

- **Identidad Descentralizada (DID)** - Registro de wallets y perfiles
- **Credenciales Verificables (VC)** - Emisión de certificados KYC/AML
- **Zero-Knowledge Proofs** - Verificación Groth16 sin revelar PII
- **Merkle Roots** - Anclaje de estados para consumo cross-chain
- **TEE Integration** - Almacenamiento seguro de PII vía Secret Network
- **Gobernanza DAO** - Control descentralizado de parámetros

### NO Capacidades (Responsabilidad de otros repositorios)

- ❌ Tokenización de RWA → `aegis-rwa` (Solana)
- ❌ Transferencias de activos → `aegis-rwa` (Solana)
- ❌ Hooks de cumplimiento en tokens → `aegis-rwa` (Solana)

---

## 🏗️ Architecture

[Diagrama actualizado sin aegis-rwa]

---

## 📚 Contratos

| Contrato | Propósito |
|----------|-----------|
| `identity-registry` | Registro de DIDs y wallets |
| `credential-issuer` | Emisor de Credenciales Verificables |
| `revocation-registry` | Lista de credenciales revocadas |
| `merkle-anchor` | Generación de Merkle Roots |
| `aegis-zk-verifier` | Verificación Groth16 |
| `aegis-nullifier` | Prevención de replay |
| `aegis-pii-vault` | Almacenamiento TEE |
| `aegis-governance` | DAO de parámetros |

---

[Resto del README actualizado]
```

### 8.3 Actualización de Diagramas de Arquitectura

**Archivo: `docs/01-ARCHITECTURE.md`**

Eliminar cualquier mención del contrato RWA en los diagramas de:
- Flujo de tokenización
- Ciclo de vida del RWA
- Interacciones entre contratos

Reemplazar con diagramas enfocados en:
- Flujo de emisión de credenciales
- Verificación ZK
- Sincronización de Merkle Roots

### 8.4 Creación del Runbook de Eliminación

**Archivo: `docs/runbooks/rwa-removal.md`**

Documento que resume este roadmap para referencia futura y auditoría.

### 8.5 Criterios de Aceptación de Fase 5

- [ ] ADR-009 creado y revisado
- [ ] README principal actualizado
- [ ] Diagramas de arquitectura corregidos
- [ ] Runbook de eliminación documentado
- [ ] Commit: `docs: add ADR-009 and update documentation for RWA separation`

---

## 9. Fase 6: Validación y Testing

**Duración:** 1-2 días  
**Dependencias:** Fases 1-5 completadas  
**Objetivo:** Validar que todo funciona correctamente tras la eliminación.

### 9.1 Testing de Contratos Restantes

```bash
# Compilar todos los contratos restantes
cargo build --workspace --release

# Verificar binarios Wasm
for wasm in target/wasm32-unknown-unknown/release/*.wasm; do
  cosmwasm-check "$wasm"
done

# Ejecutar tests unitarios
cargo test --workspace

# Ejecutar tests de integración
cd tests/integration
cargo test
```

### 9.2 Testing del Frontend

```bash
cd frontend/aegis-web

# Build de producción
pnpm build

# Tests unitarios
pnpm test

# Tests E2E (si existen)
pnpm test:e2e

# Linter
pnpm lint

# Type checking
pnpm type-check
```

### 9.3 Testing de Despliegue Local

```bash
# Levantar entorno local
cd infra
docker-compose up -d

# Verificar que todos los servicios están healthy
docker-compose ps

# Verificar que el frontend carga sin errores
curl -I http://localhost:3000

# Verificar que no hay referencias a RWA en la UI
curl -s http://localhost:3000 | grep -i "rwa\|token" || echo "✅ Sin referencias RWA"
```

### 9.4 Checklist de Validación Funcional

- [ ] Los 4 contratos restantes se despliegan correctamente
- [ ] El frontend carga sin errores de compilación
- [ ] No hay enlaces rotos a páginas RWA eliminadas
- [ ] Las funcionalidades de identidad/compliance funcionan
- [ ] Las queries a contratos de identidad responden correctamente
- [ ] No hay errores 404 en la navegación
- [ ] Las variables de entorno están correctamente configuradas

### 9.5 Criterios de Aceptación de Fase 6

- [ ] Todos los tests pasan
- [ ] Build de frontend exitoso
- [ ] Despliegue local funcional
- [ ] Validación funcional completa
- [ ] Commit: `test: validate RWA removal across stack`

---

## 10. Fase 7: Comunicación y Rollback Plan

**Duración:** 0.5 días  
**Dependencias:** Fase 6 completada  
**Objetivo:** Comunicar el cambio y tener plan de contingencia.

### 10.1 Changelog del Proyecto

**Archivo: `CHANGELOG.md`**

```markdown
## [0.2.0] - 2026-12-27

### ⚠️ BREAKING CHANGES

- **Removed `aegis-rwa` contract from Cosmos workspace**
  - The RWA tokenization functionality now lives exclusively in `aegis-rwa` (Solana)
  - `aegis_cosmos` is now focused on Identity & Compliance (Web3 OAuth2)
  - See ADR-009 for architectural rationale

### Frontend Changes

- Removed all RWA-related pages (`/rwa`, `/rwa/mint`, `/rwa/transfer`)
- Removed RWA components, hooks, and client methods
- Updated dashboard to focus on identity and compliance metrics
- Updated navigation to remove RWA entries

### Migration Guide

If you were using the Cosmos RWA contract:
1. Switch to `aegis-rwa` (Solana) for tokenization
2. Use Cosmos only for identity verification and ZK proofs
3. Update your frontend to use the Solana RWA client instead
```



### 10.3 Comunicación al Equipo

**Mensaje template:**

```markdown
## 🚨 Cambio Arquitectónico Importante: Separación RWA/Identity

**Fecha:** 27 de Diciembre de 2026  
**Impacto:** Repositorio `aegis_cosmos`  
**Acción Requerida:** Pull latest y revisar cambios

### Resumen

Hemos eliminado el contrato `aegis-rwa` del repositorio `aegis_cosmos` como parte
de la decisión arquitectónica documentada en ADR-009. A partir de ahora:

- `aegis_cosmos` = Identity & Compliance (Web3 OAuth2)
- `aegis-rwa` (Solana) = RWA Tokenization

### Qué cambió para ti

**Si trabajabas con el frontend de Cosmos:**
- Las páginas `/rwa/*` ya no existen
- Los hooks `useRwa*` fueron eliminados
- El cliente Cosmos ya no tiene métodos de token

**Si desplegabas contratos:**
- `aegis-rwa` ya no se despliega desde este repo
- Los scripts de despliegue fueron actualizados

**Si usabas variables de entorno:**
- `NEXT_PUBLIC_RWA_CONTRACT` fue eliminada

### Cómo migrar

Ver `docs/runbooks/rwa-removal.md` para guía completa.

### Soporte

Canal de Slack: `#aegis-architecture`
```

### 10.4 Criterios de Aceptación de Fase 7

- [ ] Changelog actualizado
- [ ] Plan de rollback documentado y probado
- [ ] Equipo notificado
- [ ] Merge del branch `feature/remove-aegis-rwa-cosmos` a `main`
- [ ] Tag de versión creado: `v0.2.0`

---

## 11. Checklist Final de Aceptación

### ✅ Eliminación del Contrato

- [ ] `contracts/cosmos/aegis-rwa/` eliminado
- [ ] `Cargo.toml` actualizado
- [ ] `cargo build --workspace` exitoso
- [ ] `cargo test --workspace` exitoso
- [ ] `cargo clippy --workspace -- -D warnings` sin warnings

### ✅ Limpieza de CI/CD y Scripts

- [ ] Scripts de despliegue actualizados
- [ ] GitHub Actions limpios
- [ ] `.env.example` sin variables RWA
- [ ] `docker-compose.yml` verificado

### ✅ Frontend

- [ ] Páginas RWA eliminadas
- [ ] Componentes RWA eliminados
- [ ] Hooks RWA eliminados
- [ ] Cliente Cosmos sin métodos RWA
- [ ] Tipos TypeScript actualizados
- [ ] Variables de entorno limpias
- [ ] Navegación actualizada
- [ ] Dashboard enfocado en identidad
- [ ] `pnpm build` exitoso
- [ ] `pnpm test` exitoso
- [ ] `pnpm lint` sin warnings

### ✅ Documentación

- [ ] ADR-009 creado
- [ ] README actualizado
- [ ] Diagramas corregidos
- [ ] Runbook de eliminación creado
- [ ] Changelog actualizado

### ✅ Validación

- [ ] Todos los tests pasan
- [ ] Despliegue local funcional
- [ ] Sin referencias RWA en la UI
- [ ] Sin imports rotos
- [ ] Sin enlaces 404

---

## 📊 Resumen de Entregables

| Fase | Duración | Entregable Principal |
|------|----------|---------------------|
| Fase 0 | 1 día | Auditoría documentada |
| Fase 1 | 1 día | Contrato eliminado |
| Fase 2 | 0.5 días | CI/CD limpio |
| Fase 3 | 2-3 días | Frontend refactorizado |
| Fase 4 | 0.5 días | Infraestructura ajustada |
| Fase 5 | 1 día | Documentación completa |
| Fase 6 | 1-2 días | Validación exitosa |
| Fase 7 | 0.5 días | Comunicación y release |
| **Total** | **~8-10 días** | **Repositorio limpio y enfocado** |

---

## ⚠️ Consideraciones Finales

### Lo que este roadmap NO hace

- ❌ No migra código del contrato RWA a Solana (eso es trabajo del repo `aegis-rwa`)
- ❌ No implementa el puente de identidad cross-chain (eso es parte del roadmap maestro)
- ❌ No crea el token de gobernanza `aegis-id-token` (decisión pendiente)

### Lo que este roadmap SÍ hace

- ✅ Elimina limpiamente el contrato `aegis-rwa` de `aegis_cosmos`
- ✅ Refactoriza el frontend para enfocarse en identidad
- ✅ Documenta la decisión arquitectónica
- ✅ Preserva todos los contratos de identidad y compliance
- ✅ Deja el repositorio listo para las siguientes fases del roadmap maestro

---

**Fin del Documento**

*Este roadmap debe ejecutarse tras la aprobación del ADR-009 por el equipo de arquitectura.*
