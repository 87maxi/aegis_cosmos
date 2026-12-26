# 🛡️ AEGIS COSMOS - Roadmap Maestro de Implementación
## Motor de Identidad y Cumplimiento Institucional (Web3 OAuth2)

**Versión del Documento:** 1.0.0  
**Fecha:** 27 de Diciembre de 2026  
**Autor:** Equipo de Arquitectura AEGIS  
**Estado:** Planificación Estratégica  
**Audiencia:** Engineering Leads, Security Auditors, Product Owners

---

## 📑 Tabla de Contenidos

1. [Resumen Ejecutivo](#1-resumen-ejecutivo)
2. [Análisis del Estado Actual](#2-análisis-del-estado-actual)
3. [Visión Arquitectónica Final](#3-visión-arquitectónica-final)
4. [Principios de Diseño](#4-principios-de-diseño)
5. [Roadmap por Fases](#5-roadmap-por-fases)
   - Fase 0: Preparación y Gobernanza del Código
   - Fase 1: Fundamentos, Integridad y Entorno Nativo
   - Fase 2: Motor de Identidad Institucional
   - Fase 3: Privacidad Avanzada y Criptografía ZK
   - Fase 4: Interoperabilidad Cross-Chain (IBC)
   - Fase 5: Gobernanza Descentralizada
   - Fase 6: Hardening, Auditoría y Producción
   - Fase 7: Observabilidad y Operaciones
6. [Plan de Testing Integral](#6-plan-de-testing-integral)
7. [Plan de Seguridad y Compliance](#7-plan-de-seguridad-y-compliance)
8. [Plan de Despliegue](#8-plan-de-despliegue)
9. [KPIs y Métricas de Éxito](#9-kpis-y-métricas-de-éxito)
10. [Gestión de Riesgos](#10-gestión-de-riesgos)
11. [Anexos Técnicos](#11-anexos-técnicos)

---

## 1. Resumen Ejecutivo

### 1.1 Propósito del Documento

Este documento establece el plan maestro de ingeniería para transformar el repositorio `aegis_cosmos` de un prototipo experimental con deudas técnicas críticas en un **Motor de Identidad y Cumplimiento Institucional de Grado Producción**. El sistema será la fuente de verdad criptográfica para la red AEGIS, operando como un "Web3 OAuth2" que certifica identidades y estados de cumplimiento para múltiples cadenas de ejecución (Solana RWA, futuras DAOs, protocolos DeFi institucionales).

### 1.2 Objetivos Estratégicos

| Objetivo | Descripción | Medida de Éxito |
|----------|-------------|-----------------|
| **Soberanía de Identidad** | Cosmos como capa de emisión de credenciales verificables | 100% de las wallets institucionales pasan por el flujo de emisión |
| **Privacidad por Diseño** | Cero exposición de PII on-chain | Auditoría externa certifica ausencia de datos sensibles |
| **Interoperabilidad Trustless** | Otras cadenas consumen el estado sin confiar en operadores | Solana RWA verifica inclusiones en < 5ms vía Merkle Proofs |
| **Upgradability Seguro** | Contratos actualizables sin perder estado ni seguridad | 100% de contratos con `migrate` entry point + gobernanza |
| **Cumplimiento Normativo** | AML/KYC/OFAC en tiempo real | Integración con listas sancionatorias actualizadas cada 24h |

### 1.3 Alcance del Proyecto

**Incluye:**
- 5 contratos CosmWasm principales (`aegis-rwa`, `aegis-zk-verifier`, `aegis-nullifier`, `aegis-governance`, `aegis-pii-vault`)
- 3 contratos nuevos de identidad (`identity-registry`, `credential-issuer`, `merkle-anchor`)
- Tooling de desarrollo nativo (sin Docker)
- Infraestructura de observabilidad (Prometheus + Grafana)
- Documentación técnica y ADRs
- Suite de pruebas unitarias, integración y E2E

**Excluye:**
- Implementación de la capa Solana RWA (responsabilidad del repo `aegis-rwa`)
- Desarrollo del frontend (responsabilidad del repo `aegis-web`)
- Integración con proveedores KYC externos (Sumsub, Onfido) - se asume como servicio off-chain

### 1.4 Cronograma General

| Fase | Duración Estimada | Entregable Principal |
|------|-------------------|---------------------|
| Fase 0 | 1 semana | Gobernanza del código y CI/CD base |
| Fase 1 | 2 semanas | Entorno nativo funcional + bugs críticos resueltos |
| Fase 2 | 3 semanas | Motor de identidad operativo |
| Fase 3 | 3 semanas | Privacidad ZK + TEE integrado |
| Fase 4 | 3 semanas | IBC cross-chain funcional |
| Fase 5 | 2 semanas | Gobernanza DAO completa |
| Fase 6 | 2 semanas | Código audit-ready |
| Fase 7 | 2 semanas | Observabilidad y operaciones |
| **Total** | **18 semanas (~4.5 meses)** | **Sistema en Producción** |

---

## 2. Análisis del Estado Actual

### 2.1 Inventario de Componentes Existentes

| Contrato | Estado | Cumplimiento Estándar | Seguridad | Observaciones |
|----------|--------|----------------------|-----------|---------------|
| `aegis-rwa` | ✅ Implementado | 95% (CW20) | ✅ Bueno | Bug de `total_supply` resuelto, allowance implementado |
| `aegis-zk-verifier` | ✅ Implementado | N/A | ⚠️ Moderado | IBC handlers presentes pero timeout sin rollback |
| `aegis-nullifier` | ✅ Implementado | N/A | ✅ Bueno | Falta TTL y provenance tracking |
| `aegis-governance` | ✅ Implementado | N/A | ⚠️ Moderado | Falta quórum, timelock y snapshot de pesos |
| `aegis-pii-vault` | ✅ Implementado | N/A | 🔴 Crítico | Falsa sensación de seguridad TEE, sin integración real |

### 2.2 Hallazgos Críticos de Auditoría

#### 🔴 Hallazgo C-01: Entry Point `migrate` sin Macro de Exposición
**Severidad:** Crítica  
**Impacto:** Imposibilidad de actualizar contratos en producción sin migración manual de estado.  
**Estado:** ⚠️ Pendiente de corrección  
**Ubicación:** `contracts/cosmos/aegis-rwa/src/contract.rs`  
**Corrección Requerida:** Agregar `#[entry_point]` antes de `pub fn migrate(...)`.

#### 🔴 Hallazgo C-02: Falsa Seguridad en `aegis-pii-vault`
**Severidad:** Crítica  
**Impacto:** El contrato afirma usar TEE pero no realiza llamadas reales a un enclave. Datos sensibles podrían estar expuestos.  
**Estado:** 🔴 Requiere refactorización completa  
**Ubicación:** `contracts/cosmos/aegis-pii-vault/src/contract.rs`  
**Corrección Requerida:** Integrar con Secret Network runtime o implementar patrón de attestation verificable.

#### 🟡 Hallazgo A-01: IBC Timeout sin Rollback
**Severidad:** Alta  
**Impacto:** Paquetes perdidos pueden dejar estado inconsistente (nullifiers atrapados en "pending").  
**Estado:** ⚠️ Estructura presente, lógica ausente  
**Ubicación:** `contracts/cosmos/aegis-zk-verifier/src/ibc_impl.rs`  
**Corrección Requerida:** Implementar estado `PENDING_VERIFICATIONS` y rollback en `ibc_packet_timeout`.

#### 🟡 Hallazgo A-02: Gobernanza sin Snapshot de Pesos
**Severidad:** Alta  
**Impacto:** Vulnerable a manipulación de votos mediante préstamos flash o delegación instantánea.  
**Estado:** 🔴 Ausente  
**Ubicación:** `contracts/cosmos/aegis-governance/src/contract.rs`  
**Corrección Requerida:** Capturar balances en `execute_submit_proposal`, no en `execute_vote`.

### 2.3 Deuda Técnica Acumulada

| Categoría | Cantidad | Prioridad |
|-----------|----------|-----------|
| Errores de compilación potenciales | 1 | 🔴 Inmediata |
| Vulnerabilidades de seguridad | 2 | 🔴 Alta |
| Incompatibilidades de estándar | 1 | 🟡 Media |
| Falta de cobertura de pruebas | ~35% | 🟡 Media |
| Documentación incompleta | 5 ADRs faltantes | 🟢 Baja |

### 2.4 Análisis de Complejidad Algorítmica Actual

| Operación | Complejidad | Gas Estimado | Observación |
|-----------|-------------|--------------|-------------|
| `transfer` (RWA) | O(1) | ~80k | Óptimo tras corrección de supply |
| `approve` (Allowance) | O(1) | ~60k | Búsqueda directa en Map |
| `verify_proof` (ZK) | O(n) donde n = inputs | ~500k+ | Depende del circuito Groth16 |
| `store_pii` (Vault) | O(1) | ~40k | Solo escribe Binary cifrado |
| `submit_proposal` (Gov) | O(1) | ~120k | Sin snapshot aún |

**Conclusión:** La complejidad algorítmica actual es aceptable. Ninguna operación introduce riesgo de llenado de bloques o DoS por gas. Las optimizaciones futuras deben enfocarse en la verificación ZK (usando precompilados si están disponibles) y en la eficiencia de los Merkle Trees.

---

## 3. Visión Arquitectónica Final

### 3.1 Diagrama de Arquitectura de Alto Nivel

```
┌─────────────────────────────────────────────────────────────────────────┐
│                        AEGIS IDENTITY NETWORK (Cosmos)                  │
│                        "The Web3 OAuth2 Provider"                       │
├─────────────────────────────────────────────────────────────────────────┤
│                                                                         │
│  ┌──────────────────────────────────────────────────────────────────┐  │
│  │  CAPA DE IDENTIDAD (Identity Layer)                              │  │
│  │  • identity-registry: Registro de wallets y perfiles DID         │  │
│  │  • credential-issuer: Emisor de Credenciales Verificables (VC)   │  │
│  │  • revocation-registry: Lista de credenciales revocadas          │  │
│  └──────────────────────────────────────────────────────────────────┘  │
│                              │                                          │
│                              ▼                                          │
│  ┌──────────────────────────────────────────────────────────────────┐  │
│  │  CAPA DE PRIVACIDAD (Privacy Layer)                              │  │
│  │  • aegis-pii-vault (Secret Network): Almacenamiento TEE de PII   │  │
│  │  • aegis-zk-verifier: Verificación Groth16 on-chain              │  │
│  │  • aegis-nullifier: Prevención de replay de pruebas              │  │
│  └──────────────────────────────────────────────────────────────────┘  │
│                              │                                          │
│                              ▼                                          │
│  ┌──────────────────────────────────────────────────────────────────┐  │
│  │  CAPA DE ANCLAJE (Anchor Layer)                                  │  │
│  │  • merkle-anchor: Genera y expone Merkle Roots de identidades    │  │
│  │  • ibc-state-sync: Sincroniza roots con cadenas suscritas        │  │
│  └──────────────────────────────────────────────────────────────────┘  │
│                              │                                          │
│                              ▼                                          │
│  ┌──────────────────────────────────────────────────────────────────┐  │
│  │  CAPA DE EJECUCIÓN (Execution Layer)                             │  │
│  │  • aegis-rwa: Token CW20 con compliance enforcement              │  │
│  │  • aegis-governance: DAO con quórum, timelock y veto             │  │
│  └──────────────────────────────────────────────────────────────────┘  │
│                                                                         │
└─────────────────────────────────────────────────────────────────────────┘
                              │
                              │ IBC / Relayer / Merkle Proofs
                              ▼
┌─────────────────────────────────────────────────────────────────────────┐
│                     CADENAS CONSUMIDORAS                                │
│  • Solana RWA (Token-2022 Hook verifica inclusiones)                   │
│  • Futuras DAOs Institucionales                                        │
│  • Protocolos DeFi Permissionados                                      │
└─────────────────────────────────────────────────────────────────────────┘
```

### 3.2 Flujo de Identidad "Web3 OAuth2"

```
┌─────────┐        ┌──────────────┐        ┌──────────────┐        ┌──────────┐
│ Usuario │        │ KYC Provider │        │ AEGIS Cosmos │        │ Solana   │
│ (Wallet)│        │ (Off-chain)  │        │ (Identity)   │        │ (RWA)    │
└────┬────┘        └──────┬───────┘        └──────┬───────┘        └────┬─────┘
     │                    │                       │                     │
     │ 1. Envía docs KYC  │                       │                     │
     ├───────────────────►│                       │                     │
     │                    │                       │                     │
     │                    │ 2. Valida documentos  │                     │
     │                    │    (Sumsub/Onfido)    │                     │
     │                    │                       │                     │
     │                    │ 3. Notifica aprobación│                     │
     │                    ├──────────────────────►│                     │
     │                    │                       │                     │
     │                    │                       │ 4. Emite VC +       │
     │                    │                       │    actualiza Merkle │
     │                    │                       │    Root             │
     │                    │                       │                     │
     │ 5. Genera ZK Proof │                       │                     │
     │    de inclusión en │                       │                     │
     │    Merkle Tree     │                       │                     │
     │◄───────────────────────────────────────────┤                     │
     │                    │                       │                     │
     │ 6. Intenta transferir RWA con proof        │                     │
     ├────────────────────────────────────────────────────────────────►│
     │                    │                       │                     │
     │                    │                       │   7. Hook verifica  │
     │                    │                       │      proof on-chain │
     │                    │                       │                     │
     │                    │                       │   8. Si válido:     │
     │                    │                       │      ejecuta        │
     │                    │                       │◄────────────────────┤
     │                    │                       │                     │
     │ 9. Transferencia exitosa                   │                     │
     │◄────────────────────────────────────────────────────────────────┤
```

### 3.3 Decisiones Arquitectónicas Clave (ADRs)

| ADR | Decisión | Justificación |
|-----|----------|---------------|
| ADR-001 | Usar CosmWasm sobre Cosmos SDK nativo | Mayor seguridad por sandboxing Wasm, upgradability nativo |
| ADR-002 | Merkle Trees sobre ZK para sincronización cross-chain | Menor costo computacional, verificable en cualquier cadena |
| ADR-003 | Secret Network para PII Vault | TEE nativo probado en producción, sin necesidad de infraestructura propia |
| ADR-004 | Groth16 sobre PLONK para ZK | Mejor soporte en arkworks, menor tamaño de prueba |
| ADR-005 | IBC sobre puentes terceros | Trust minimizado, nativo del ecosistema Cosmos |
| ADR-006 | Desarrollo nativo sin Docker | Mayor control, mejor debugging, menor overhead |

---

## 4. Principios de Diseño

### 4.1 Principios Fundamentales

1. **Privacidad por Diseño (Privacy by Design)**
   - Ningún dato PII se almacena en texto plano on-chain
   - Solo hashes, commitments o datos cifrados con claves de enclave
   - El usuario siempre tiene control sobre qué revela y a quién

2. **Mínima Confianza (Trust Minimization)**
   - Las cadenas consumidoras no confían en operadores, solo en criptografía
   - Merkle Proofs verificables on-chain sin oráculos de confianza
   - IBC con timeouts y rollbacks para resiliencia

3. **Upgradability Seguro**
   - Todos los contratos implementan `migrate` entry point
   - Migraciones solo vía gobernanza con timelock
   - Estado siempre preservado o migrado explícitamente

4. **Compliance Enforcement en Capa de Token**
   - El token RWA no puede transferirse sin credencial válida
   - Hooks de cumplimiento son ineludibles a nivel de protocolo
   - Revocación inmediata ante cambios en listas de sanciones

5. **Observabilidad Total**
   - Métricas de Prometheus en cada operación crítica
   - Trazas de auditoría inmutables para cada emisión/revocación
   - Alertas automáticas ante anomalías (ej. picos de emisión)

### 4.2 Estándares y Especificaciones

| Estándar | Aplicación | Referencia |
|----------|------------|------------|
| CW20-Baseline | Token RWA | CosmWasm/cw-plus |
| W3C Verifiable Credentials | Formato de VC | https://www.w3.org/TR/vc-data-model/ |
| DID Core | Identificadores descentralizados | https://www.w3.org/TR/did-core/ |
| IBC v3 | Interoperabilidad | Cosmos ICS-004 |
| Groth16 on BN254 | Zero-Knowledge Proofs | arkworks-rs |
| ISO 20022 | Mensajería financiera | Para integración con sistemas tradicionales |

### 4.3 Restricciones Técnicas

- **Tamaño máximo de contrato Wasm:** 800 KB (límite de wasmd)
- **Gas máximo por transacción:** 10M (configurable por la cadena)
- **Tiempo de bloque objetivo:** 5-7 segundos
- **Número máximo de validadores:** 100 (permissionado en fase inicial)
- **Compatibilidad de Rust:** Edition 2021, MSRV 1.70+

---

## 5. Roadmap por Fases

### 🏁 FASE 0: Preparación y Gobernanza del Código

**Duración:** 1 semana  
**Objetivo:** Establecer las bases de calidad de código, gobernanza del repositorio y flujos de trabajo colaborativos antes de cualquier desarrollo funcional.

#### 5.0.1 Estructuración del Repositorio

**Funcionalidades a implementar:**

```
aegis_cosmos/
├── contracts/
│   ├── cosmos/
│   │   ├── aegis-rwa/              # Token CW20 con compliance
│   │   ├── aegis-zk-verifier/      # Verificación Groth16
│   │   ├── aegis-nullifier/        # Prevención de replay
│   │   ├── aegis-governance/       # DAO con timelock
│   │   ├── aegis-pii-vault/        # Almacenamiento TEE
│   │   ├── identity-registry/      # NUEVO: Registro DID
│   │   ├── credential-issuer/      # NUEVO: Emisor de VC
│   │   ├── revocation-registry/    # NUEVO: Lista de revocación
│   │   └── merkle-anchor/          # NUEVO: Generación de roots
│   └── shared/
│       ├── sdk/                    # SDK multi-cadena
│       ├── types/                  # Tipos compartidos
│       └── crypto/                 # Utilidades criptográficas
├── scripts/
│   ├── init-local.sh               # Setup de cadena local
│   ├── deploy.sh                   # Despliegue automatizado
│   └── test-integration.sh         # Suite de integración
├── infra/
│   ├── monitoring/                 # Prometheus + Grafana configs
│   └── docker-compose.yml          # Solo para explorador opcional
├── docs/
│   ├── architecture/               # ADRs y diagramas
│   ├── api/                        # OpenAPI specs
│   ├── security/                   # Threat models
│   └── runbooks/                   # Procedimientos operativos
├── tests/
│   ├── unit/                       # Pruebas unitarias por contrato
│   ├── integration/                # cw-multi-test scenarios
│   └── e2e/                        # Flujos completos
├── .github/
│   └── workflows/
│       ├── ci.yml                  # CI en cada PR
│       ├── audit.yml               # cargo audit semanal
│       └── release.yml             # Publicación de releases
├── Cargo.toml                      # Workspace configuration
├── .rustfmt.toml                   # Formato de código
├── .clippy.toml                    # Linting estricto
└── README.md
```

**Criterios de Aceptación:**
- [ ] Estructura de directorios creada y documentada
- [ ] Workspace `Cargo.toml` actualizado con todos los miembros
- [ ] README.md con instrucciones de inicio rápido
- [ ] `cargo build --workspace` compila sin errores

#### 5.0.2 Configuración de Herramientas de Calidad

**Funcionalidades a implementar:**

```toml
# .rustfmt.toml
edition = "2021"
max_width = 100
tab_spaces = 4
use_field_init_shorthand = true
use_try_shorthand = true

# .clippy.toml
cognitive-complexity-threshold = 30
too-many-arguments-threshold = 8
```

**CI Pipeline Base (`.github/workflows/ci.yml`):**
```yaml
name: CI
on: [push, pull_request]
jobs:
  quality:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with:
          components: rustfmt, clippy
      - uses: Swatinem/rust-cache@v2
      - run: cargo fmt --all -- --check
      - run: cargo clippy --workspace --all-targets -- -D warnings
      - run: cargo test --workspace
      - run: cargo audit
```

**Criterios de Aceptación:**
- [ ] `cargo fmt --check` pasa en todo el workspace
- [ ] `cargo clippy -- -D warnings` no genera warnings
- [ ] CI pipeline ejecuta en < 5 minutos
- [ ] `cargo audit` integrado en cada PR

#### 5.0.3 Documentación de Arquitectura (ADRs)

**ADRs a crear:**
- ADR-001: CosmWasm sobre Cosmos SDK nativo
- ADR-002: Merkle Trees sobre ZK para sincronización
- ADR-003: Secret Network para PII Vault
- ADR-004: Groth16 sobre BN254
- ADR-005: IBC sobre puentes terceros
- ADR-006: Desarrollo nativo sin Docker
- ADR-007: Formato de Credencial Verificable (VC)
- ADR-008: Estrategia de Migración de Contratos

**Criterios de Aceptación:**
- [ ] Todos los ADRs siguen el formato estándar (Context, Decision, Consequences)
- [ ] Cada ADR tiene estado (Proposed/Accepted/Deprecated)
- [ ] ADRs indexados en `docs/architecture/INDEX.md`

#### 5.0.4 Definición de Convenciones de Código

**Convenciones a establecer:**
- Nomenclatura: `snake_case` para funciones/variables, `PascalCase` para tipos
- Manejo de errores: Usar `thiserror` con enums específicos por contrato
- Comentarios: Documentación pública en español + inglés (formato docstring)
- Testing: Cada función pública requiere al menos 2 tests (happy path + error path)
- Commits: Conventional Commits (feat:, fix:, docs:, refactor:, test:)

**Criterios de Aceptación:**
- [ ] Documento `CONTRIBUTING.md` publicado
- [ ] Template de PR con checklist de calidad
- [ ] Template de issue con etiquetas de severidad

---

### 🏗️ FASE 1: Fundamentos, Integridad y Entorno Nativo

**Duración:** 2 semanas  
**Dependencias:** Fase 0 completada  
**Objetivo:** Resolver todas las deudas técnicas críticas identificadas en la auditoría y establecer un entorno de desarrollo nativo de alto rendimiento.

#### 5.1.1 Corrección del Entry Point `migrate` (C-01)

**Funcionalidades a implementar:**

En cada contrato (`aegis-rwa`, `aegis-zk-verifier`, `aegis-nullifier`, `aegis-governance`, `aegis-pii-vault`):

```rust
// contracts/cosmos/aegis-rwa/src/contract.rs

use cw2::set_contract_version;

const CONTRACT_NAME: &str = "crates.io:aegis-rwa";
const CONTRACT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[entry_point]
pub fn migrate(deps: DepsMut, _env: Env, msg: MigrateMsg) -> Result<Response, ContractError> {
    let current_version = cw2::get_contract_version(deps.storage)?;
    
    // Validar que la migración sea de una versión anterior
    if current_version.contract != CONTRACT_NAME {
        return Err(ContractError::Unauthorized(format!(
            "Cannot migrate from {} to {}",
            current_version.contract, CONTRACT_NAME
        )));
    }
    
    // Lógica de migración de estado específica por versión
    match current_version.version.as_str() {
        "0.1.0" => migrate_v0_1_to_current(deps)?,
        _ => {} // Versiones futuras pueden no requerir migración
    }
    
    // Actualizar versión del contrato
    set_contract_version(deps.storage, CONTRACT_NAME, CONTRACT_VERSION)?;
    
    Ok(Response::new()
        .add_attribute("action", "migrate")
        .add_attribute("contract", CONTRACT_NAME)
        .add_attribute("new_version", CONTRACT_VERSION))
}

fn migrate_v0_1_to_current(deps: DepsMut) -> Result<(), ContractError> {
    // Ejemplo: migrar estructura de CONFIG si cambió
    // Por ahora, no hay cambios de estado entre v0.1.0 y v0.2.0
    Ok(())
}
```

**Criterios de Aceptación:**
- [ ] Todos los 5 contratos tienen `#[entry_point]` en `migrate`
- [ ] `cosmwasm-check` valida que el entry point esté expuesto
- [ ] Prueba de integración con `cw-multi-test` demuestra migración exitosa
- [ ] Documentación en `docs/architecture/ADR-008-migration-strategy.md`

#### 5.1.2 Mejora del Manejo de Errores

**Funcionalidades a implementar:**

Reemplazar patrones no idiomáticos en todos los contratos:

```rust
// ANTES (No idiomático)
let balance = BALANCES
    .load(deps.storage, sender.clone())
    .map_err(|_| ContractError::StateNotFound("sender balance".to_string()))?;

// DESPUÉS (Idiomático)
let balance = BALANCES
    .load(deps.storage, sender.clone())
    .ok_or_else(|| ContractError::StateNotFound("sender balance".to_string()))?;
```

**Refactorización del enum `ContractError` en cada contrato:**

```rust
// contracts/cosmos/aegis-rwa/src/error.rs
use cosmwasm_std::StdError;
use thiserror::Error;

#[derive(Error, Debug, PartialEq)]
pub enum ContractError {
    #[error("{0}")]
    Std(#[from] StdError),
    
    #[error("Unauthorized: {0}")]
    Unauthorized(String),
    
    #[error("Invalid amount: {0}")]
    InvalidAmount(String),
    
    #[error("Invalid status: {0}")]
    InvalidStatus(String),
    
    #[error("State not found: {0}")]
    StateNotFound(String),
    
    #[error("Contract is paused")]
    Paused,
    
    #[error("Compliance not verified for address")]
    ComplianceNotVerified,
    
    #[error("Compliance expired at {0}")]
    ComplianceExpired(u64),
    
    #[error("Insufficient allowance")]
    InsufficientAllowance,
    
    #[error("Allowance expired")]
    AllowanceExpired,
}
```

**Criterios de Aceptación:**
- [ ] Cero usos de `.map_err(|_| ...)` en el workspace
- [ ] Todos los errores tienen mensajes descriptivos y accionables
- [ ] `cargo clippy` no reporta warnings de manejo de errores
- [ ] Cobertura de pruebas > 90% en manejo de errores

#### 5.1.3 Pipeline de Desarrollo Nativo (Sin Docker)

**Funcionalidades a implementar:**

**Script `scripts/init-local.sh`:**
```bash
#!/bin/bash
set -euo pipefail

# Configuración
CHAIN_ID="aegis-localnet"
MONIKER="local-validator"
DENOM="uaegis"
RPC_PORT=26657
LCD_PORT=1317
GRPC_PORT=9090

echo "🚀 Inicializando AEGIS LocalNet..."

# 1. Verificar dependencias
command -v wasmd >/dev/null 2>&1 || { echo "❌ wasmd no instalado. Ejecutar: make install-wasmd"; exit 1; }
command -v cargo >/dev/null 2>&1 || { echo "❌ cargo no instalado"; exit 1; }

# 2. Limpiar estado anterior
rm -rf ~/.wasmd
echo "✅ Estado anterior limpiado"

# 3. Inicializar cadena
wasmd init $MONIKER --chain-id $CHAIN_ID
echo "✅ Cadena inicializada con chain-id: $CHAIN_ID"

# 4. Configurar puertos y APIs
sed -i 's/enable = false/enable = true/g' ~/.wasmd/config/app.toml
sed -i 's/swagger = false/swagger = true/g' ~/.wasmd/config/app.toml
sed -i 's/laddr = "tcp:\/\/127.0.0.1:26657"/laddr = "tcp:\/\/0.0.0.0:26657"/g' ~/.wasmd/config/config.toml
echo "✅ APIs habilitadas (RPC, LCD, gRPC, Swagger)"

# 5. Crear cuentas
wasmd keys add validator --keyring-backend test
wasmd keys add compliance_admin --keyring-backend test
wasmd keys add tester --keyring-backend test
echo "✅ Cuentas creadas: validator, compliance_admin, tester"

# 6. Asignar tokens en genesis
VALIDATOR_ADDR=$(wasmd keys show validator -a --keyring-backend test)
COMPLIANCE_ADDR=$(wasmd keys show compliance_admin -a --keyring-backend test)
TESTER_ADDR=$(wasmd keys show tester -a --keyring-backend test)

wasmd genesis add-genesis-account $VALIDATOR_ADDR 1000000000000$DENOM
wasmd genesis add-genesis-account $COMPLIANCE_ADDR 1000000000000$DENOM
wasmd genesis add-genesis-account $TESTER_ADDR 1000000000000$DENOM
echo "✅ Cuentas fondeadas con 1M tokens cada una"

# 7. Crear transacción de génesis
wasmd genesis gentx validator 1000000000$DENOM \
  --chain-id $CHAIN_ID \
  --keyring-backend test
wasmd genesis collect-gentxs
echo "✅ Transacción de génesis creada"

# 8. Configurar parámetros de bloque rápido (para desarrollo)
sed -i 's/timeout_commit = "5s"/timeout_commit = "2s"/g' ~/.wasmd/config/config.toml
echo "✅ Bloques cada 2 segundos (modo desarrollo)"

# 9. Iniciar nodo
echo "🎉 Iniciando nodo local..."
echo "📡 RPC: http://localhost:$RPC_PORT"
echo "📡 LCD: http://localhost:$LCD_PORT"
echo "📡 gRPC: localhost:$GRPC_PORT"
echo "📡 Swagger: http://localhost:$LCD_PORT/swagger/"
echo ""
echo "🔑 Direcciones:"
echo "   Validator: $VALIDATOR_ADDR"
echo "   Compliance: $COMPLIANCE_ADDR"
echo "   Tester: $TESTER_ADDR"
echo ""
echo "Presiona Ctrl+C para detener el nodo"

wasmd start --pruning=nothing --rpc.unsafe --log_level "info,wasm:debug"
```

**Script `scripts/deploy.sh`:**
```bash
#!/bin/bash
set -euo pipefail

echo "🚀 Desplegando contratos AEGIS..."

# Compilar todos los contratos
echo "📦 Compilando contratos..."
RUSTFLAGS='-C link-arg=-s' cargo build --workspace --release --target wasm32-unknown-unknown

# Verificar binarios
echo "✅ Verificando binarios Wasm..."
for wasm in target/wasm32-unknown-unknown/release/*.wasm; do
    cosmwasm-check "$wasm" || exit 1
done

# Desplegar cada contrato
deploy_contract() {
    local name=$1
    local wasm_path="target/wasm32-unknown-unknown/release/${name}.wasm"
    
    echo "📤 Almacenando $name..."
    local store_result=$(wasmd tx wasm store "$wasm_path" \
        --from validator \
        --gas 5000000 \
        --fees 500000uaegis \
        --chain-id aegis-localnet \
        --keyring-backend test \
        --yes \
        --output json)
    
    local code_id=$(echo "$store_result" | jq -r '.logs[0].events[] | select(.type=="store_code") | .attributes[] | select(.key=="code_id") | .value')
    echo "✅ $name almacenado con code_id: $code_id"
    echo "$code_id" > ".deployed_${name}_code_id"
}

deploy_contract "aegis_rwa"
deploy_contract "aegis_zk_verifier"
deploy_contract "aegis_nullifier"
deploy_contract "aegis_governance"
deploy_contract "aegis_pii_vault"

echo "🎉 Todos los contratos desplegados exitosamente"
echo "📝 Code IDs guardados en archivos .deployed_*"
```

**Criterios de Aceptación:**
- [ ] `./scripts/init-local.sh` levanta una cadena funcional en < 3 minutos
- [ ] `./scripts/deploy.sh` compila, verifica y despliega todos los contratos
- [ ] Swagger UI accesible en `http://localhost:1317/swagger/`
- [ ] Métricas disponibles en `http://localhost:26660/metrics`
- [ ] Documentación en `docs/development/local-setup.md`

#### 5.1.4 Monitoreo Nativo (Prometheus + Grafana)

**Funcionalidades a implementar:**

**Configuración de Prometheus (`infra/monitoring/prometheus.yml`):**
```yaml
global:
  scrape_interval: 15s
  evaluation_interval: 15s

scrape_configs:
  - job_name: 'wasmd'
    static_configs:
      - targets: ['localhost:26660']
    metrics_path: '/metrics'
    
  - job_name: 'node_exporter'
    static_configs:
      - targets: ['localhost:9100']
```

**Dashboard de Grafana (`infra/monitoring/grafana/dashboards/aegis-cosmos.json`):**

Métricas clave a visualizar:
- `cosmwasm_contract_execute_time` (p50, p95, p99)
- `cosmwasm_contract_gas_used` por contrato
- `tendermint_consensus_block_interval_seconds`
- `tendermint_mempool_size`
- `go_memstats_heap_alloc_bytes`
- `tendermint_p2p_peers`

**Criterios de Aceptación:**
- [ ] Prometheus scrapea métricas de `wasmd` correctamente
- [ ] Grafana muestra dashboard con todas las métricas clave
- [ ] Alertas configuradas para:
  - Latencia de bloque > 10s
  - Uso de memoria > 80%
  - Tamaño de mempool > 1000 transacciones
- [ ] Documentación en `docs/operations/monitoring.md`

#### 5.1.5 Pruebas de Integración con `cw-multi-test`

**Funcionalidades a implementar:**

```rust
// tests/integration/src/lib.rs
use cw_multi_test::{App, AppBuilder, Contract, ContractWrapper, Executor};
use cosmwasm_std::{Addr, coins, Uint128};

fn contract_aegis_rwa() -> Box<dyn Contract<ContractError>> {
    let contract = ContractWrapper::new(
        aegis_rwa::contract::execute,
        aegis_rwa::contract::instantiate,
        aegis_rwa::contract::query,
    )
    .with_migrate(aegis_rwa::contract::migrate);
    Box::new(contract)
}

#[test]
fn test_full_rwa_lifecycle() {
    let mut app = App::default();
    
    let admin = Addr::unchecked("admin");
    let compliance_admin = Addr::unchecked("compliance");
    let user1 = Addr::unchecked("user1");
    let user2 = Addr::unchecked("user2");
    
    // 1. Desplegar contrato
    let code_id = app.store_code(contract_aegis_rwa());
    let contract_addr = app.instantiate_contract(
        code_id,
        admin.clone(),
        &InstantiateMsg {
            name: "AEGIS RWA".into(),
            symbol: "ARWA".into(),
            decimals: 6,
            initial_supply: Uint128::zero(),
            holder: admin.to_string(),
            admin: admin.to_string(),
            compliance_admin: compliance_admin.to_string(),
            kyc_locked_percentage: 100,
            kyc_ttl_seconds: Some(365 * 24 * 60 * 60),
            aml_ttl_seconds: Some(365 * 24 * 60 * 60),
            description: Some("Institutional RWA Token".into()),
            token_uri: None,
            mint_cap: Some(Uint128::new(1_000_000_000_000)),
        },
        &[],
        "AEGIS-RWA",
        None,
    ).unwrap();
    
    // 2. Verificar compliance de user1
    app.execute_contract(
        compliance_admin.clone(),
        contract_addr.clone(),
        &ExecuteMsg::VerifyCompliance {
            address: user1.to_string(),
            kyc_proof: Some("hash_kyc_user1".into()),
            aml_proof: Some("hash_aml_user1".into()),
            kyc_expiry_seconds: Some(365 * 24 * 60 * 60),
            aml_expiry_seconds: Some(365 * 24 * 60 * 60),
        },
        &[],
    ).unwrap();
    
    // 3. Mint tokens a user1
    app.execute_contract(
        admin.clone(),
        contract_addr.clone(),
        &ExecuteMsg::Mint {
            recipient: user1.to_string(),
            amount: Uint128::new(1000),
        },
        &[],
    ).unwrap();
    
    // 4. Verificar balance
    let balance: Uint128 = app.wrap().query_wasm_smart(
        contract_addr.clone(),
        &QueryMsg::Balance { address: user1.to_string() },
    ).unwrap();
    assert_eq!(balance, Uint128::new(1000));
    
    // 5. Transferir a user2 (debe fallar sin compliance)
    let result = app.execute_contract(
        user1.clone(),
        contract_addr.clone(),
        &ExecuteMsg::Transfer {
            recipient: user2.to_string(),
            amount: Uint128::new(500),
        },
        &[],
    );
    assert!(result.is_err()); // user2 no tiene compliance
    
    // 6. Verificar compliance de user2
    app.execute_contract(
        compliance_admin.clone(),
        contract_addr.clone(),
        &ExecuteMsg::VerifyCompliance {
            address: user2.to_string(),
            kyc_proof: Some("hash_kyc_user2".into()),
            aml_proof: Some("hash_aml_user2".into()),
            kyc_expiry_seconds: Some(365 * 24 * 60 * 60),
            aml_expiry_seconds: Some(365 * 24 * 60 * 60),
        },
        &[],
    ).unwrap();
    
    // 7. Transferir a user2 (ahora debe funcionar)
    app.execute_contract(
        user1.clone(),
        contract_addr.clone(),
        &ExecuteMsg::Transfer {
            recipient: user2.to_string(),
            amount: Uint128::new(500),
        },
        &[],
    ).unwrap();
    
    // 8. Verificar balances finales
    let balance1: Uint128 = app.wrap().query_wasm_smart(
        contract_addr.clone(),
        &QueryMsg::Balance { address: user1.to_string() },
    ).unwrap();
    let balance2: Uint128 = app.wrap().query_wasm_smart(
        contract_addr.clone(),
        &QueryMsg::Balance { address: user2.to_string() },
    ).unwrap();
    assert_eq!(balance1, Uint128::new(500));
    assert_eq!(balance2, Uint128::new(500));
    
    // 9. Verificar que total_supply no cambió
    let info: InfoResponse = app.wrap().query_wasm_smart(
        contract_addr.clone(),
        &QueryMsg::TokenInfo {},
    ).unwrap();
    assert_eq!(info.total_supply, Uint128::new(1000));
}
```

**Criterios de Aceptación:**
- [ ] Suite de pruebas de integración cubre todos los flujos críticos
- [ ] Tiempo de ejecución de toda la suite < 30 segundos
- [ ] Cobertura de código > 85%
- [ ] Documentación de escenarios de prueba en `docs/testing/integration-scenarios.md`

---

### 🆔 FASE 2: Motor de Identidad Institucional

**Duración:** 3 semanas  
**Dependencias:** Fase 1 completada  
**Objetivo:** Implementar el núcleo del "Web3 OAuth2" - la capacidad de emitir, verificar y revocar credenciales de cumplimiento de manera criptográficamente segura.

#### 5.2.1 Contrato `identity-registry`

**Propósito:** Registro descentralizado de identidades DID (Decentralized Identifiers) asociadas a wallets institucionales.

**Estructura de Estado:**
```rust
// contracts/cosmos/identity-registry/src/state.rs

#[cw_serde]
pub struct IdentityProfile {
    /// DID de la identidad (ej. did:web:aegis.network:user:123)
    pub did: String,
    /// Wallet asociada
    pub wallet: Addr,
    /// Nivel de verificación (None, Basic, Institutional)
    pub verification_level: VerificationLevel,
    /// Timestamp de creación
    pub created_at: u64,
    /// Timestamp de última actualización
    pub updated_at: u64,
    /// Hash de metadata (nombre legal, jurisdicción, etc.) - NO PII
    pub metadata_hash: Option<String>,
    /// Estado de la identidad
    pub status: IdentityStatus,
}

#[cw_serde]
pub enum VerificationLevel {
    None,
    Basic,      // Email + teléfono verificado
    Institutional, // KYC completo + documentos legales
}

#[cw_serde]
pub enum IdentityStatus {
    Active,
    Suspended,
    Revoked,
}

pub const IDENTITIES: Map<Addr, IdentityProfile> = Map::new("identities");
pub const DID_TO_WALLET: Map<String, Addr> = Map::new("did_to_wallet");
pub const ADMIN: Item<Addr> = Item::new("admin");
```

**Mensajes:**
```rust
// contracts/cosmos/identity-registry/src/msg.rs

#[cw_serde]
pub enum ExecuteMsg {
    /// Registrar nueva identidad (solo admin)
    RegisterIdentity {
        did: String,
        wallet: String,
        verification_level: VerificationLevel,
        metadata_hash: Option<String>,
    },
    /// Actualizar nivel de verificación (solo admin)
    UpdateVerificationLevel {
        wallet: String,
        new_level: VerificationLevel,
    },
    /// Suspender identidad (solo admin)
    SuspendIdentity {
        wallet: String,
        reason: String,
    },
    /// Reactivar identidad (solo admin)
    ReactivateIdentity {
        wallet: String,
    },
    /// Revocar identidad permanentemente (solo admin)
    RevokeIdentity {
        wallet: String,
        reason: String,
    },
    /// Transferir rol de admin (solo admin actual)
    TransferAdmin {
        new_admin: String,
    },
}

#[cw_serde]
#[derive(QueryResponses)]
pub enum QueryMsg {
    #[returns(IdentityProfile)]
    GetIdentity { wallet: String },
    
    #[returns(Option<Addr>)]
    ResolveDid { did: String },
    
    #[returns(Vec<IdentityProfile>)]
    ListIdentities {
        start_after: Option<String>,
        limit: Option<u32>,
    },
    
    #[returns(u64)]
    CountIdentities {},
    
    #[returns(Addr)]
    GetAdmin {},
}
```

**Lógica de Ejecución:**
```rust
// contracts/cosmos/identity-registry/src/contract.rs

fn execute_register_identity(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    did: String,
    wallet: String,
    verification_level: VerificationLevel,
    metadata_hash: Option<String>,
) -> Result<Response, ContractError> {
    // Solo admin puede registrar
    let admin = ADMIN.load(deps.storage)?;
    if info.sender != admin {
        return Err(ContractError::Unauthorized("Only admin can register identities".into()));
    }
    
    let wallet_addr = deps.api.addr_validate(&wallet)?;
    
    // Verificar que el DID no esté ya registrado
    if DID_TO_WALLET.may_load(deps.storage, did.clone())?.is_some() {
        return Err(ContractError::DidAlreadyRegistered(did));
    }
    
    // Verificar que la wallet no tenga identidad previa
    if IDENTITIES.may_load(deps.storage, wallet_addr.clone())?.is_some() {
        return Err(ContractError::WalletAlreadyRegistered(wallet));
    }
    
    let profile = IdentityProfile {
        did: did.clone(),
        wallet: wallet_addr.clone(),
        verification_level,
        created_at: env.block.time.seconds(),
        updated_at: env.block.time.seconds(),
        metadata_hash,
        status: IdentityStatus::Active,
    };
    
    IDENTITIES.save(deps.storage, wallet_addr.clone(), &profile)?;
    DID_TO_WALLET.save(deps.storage, did.clone(), &wallet_addr)?;
    
    Ok(Response::new()
        .add_attribute("action", "register_identity")
        .add_attribute("did", did)
        .add_attribute("wallet", wallet)
        .add_attribute("verification_level", format!("{:?}", profile.verification_level)))
}
```

**Criterios de Aceptación:**
- [ ] Solo el admin puede registrar identidades
- [ ] Un DID no puede ser registrado dos veces
- [ ] Una wallet no puede tener múltiples identidades
- [ ] Las queries son eficientes (O(1) para lookup por wallet o DID)
- [ ] Cobertura de pruebas > 90%
- [ ] Documentación de API en `docs/api/identity-registry.md`

#### 5.2.2 Contrato `credential-issuer`

**Propósito:** Emisor de Credenciales Verificables (VC) que firman criptográficamente el estado de cumplimiento de una wallet.

**Formato de Credencial (basado en W3C VC):**
```rust
// contracts/cosmos/credential-issuer/src/types.rs

#[cw_serde]
pub struct VerifiableCredential {
    /// Contexto (siempre incluye schema W3C)
    pub context: Vec<String>,
    /// Identificador único de la credencial (UUID)
    pub id: String,
    /// Tipo de credencial
    pub credential_type: Vec<String>,
    /// Emisor (dirección del contrato o DID del emisor)
    pub issuer: String,
    /// Fecha de emisión (ISO 8601)
    pub issuance_date: u64,
    /// Fecha de expiración (ISO 8601)
    pub expiration_date: Option<u64>,
    /// Sujeto de la credencial
    pub credential_subject: CredentialSubject,
    /// Firma criptográfica (Ed25519 o Secp256k1)
    pub proof: Proof,
}

#[cw_serde]
pub struct CredentialSubject {
    /// Wallet del sujeto
    pub id: String,
    /// Nivel de KYC verificado
    pub kyc_level: KycLevel,
    /// Jurisdicción (hash)
    pub jurisdiction_hash: Option<String>,
    /// Timestamp de última verificación AML
    pub aml_last_checked: u64,
    /// Lista de sanciones verificadas (hash de la lista)
    pub sanctions_list_hash: String,
}

#[cw_serde]
pub enum KycLevel {
    None,
    Basic,
    Enhanced,
    Institutional,
}

#[cw_serde]
pub struct Proof {
    /// Tipo de prueba (Ed25519Signature2020, EcdsaSecp256k1Signature2019)
    pub proof_type: String,
    /// Fecha de creación de la prueba
    pub created: u64,
    /// Propósito de la prueba (assertionMethod, authentication)
    pub verification_method: String,
    /// Firma en formato Base64
    pub signature: String,
}
```

**Lógica de Emisión:**
```rust
// contracts/cosmos/credential-issuer/src/contract.rs

fn execute_issue_credential(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    subject_wallet: String,
    kyc_level: KycLevel,
    jurisdiction_hash: Option<String>,
    sanctions_list_hash: String,
    expiration_days: Option<u64>,
) -> Result<Response, ContractError> {
    // Solo compliance_issuer puede emitir
    let config = CONFIG.load(deps.storage)?;
    if info.sender != config.issuer {
        return Err(ContractError::Unauthorized("Only authorized issuer can issue credentials".into()));
    }
    
    let subject_addr = deps.api.addr_validate(&subject_wallet)?;
    
    // Verificar que el sujeto tenga identidad registrada
    let identity = IDENTITIES_REGISTRY
        .query(deps, subject_addr.clone())?
        .ok_or(ContractError::IdentityNotFound(subject_wallet.clone()))?;
    
    if identity.status != IdentityStatus::Active {
        return Err(ContractError::IdentityNotActive(subject_wallet));
    }
    
    // Generar UUID para la credencial
    let credential_id = generate_uuid(&env, &subject_addr);
    
    // Construir el payload a firmar
    let subject = CredentialSubject {
        id: subject_wallet.clone(),
        kyc_level: kyc_level.clone(),
        jurisdiction_hash,
        aml_last_checked: env.block.time.seconds(),
        sanctions_list_hash,
    };
    
    let expiration_date = expiration_days.map(|days| {
        env.block.time.seconds() + (days * 24 * 60 * 60)
    });
    
    let credential = VerifiableCredential {
        context: vec![
            "https://www.w3.org/2018/credentials/v1".into(),
            "https://aegis.network/credentials/v1".into(),
        ],
        id: credential_id.clone(),
        credential_type: vec![
            "VerifiableCredential".into(),
            "AEGISKYCCredential".into(),
        ],
        issuer: env.contract.address.to_string(),
        issuance_date: env.block.time.seconds(),
        expiration_date,
        credential_subject: subject,
        proof: Proof {
            proof_type: "Ed25519Signature2020".into(),
            created: env.block.time.seconds(),
            verification_method: format!("{}#key-1", env.contract.address),
            signature: "".into(), // Se firma off-chain con la clave del emisor
        },
    };
    
    // Almacenar credencial
    CREDENTIALS.save(deps.storage, credential_id.clone(), &credential)?;
    
    // Actualizar índice por sujeto
    SUBJECT_CREDENTIALS.save(
        deps.storage,
        (subject_addr.clone(), credential_id.clone()),
        &(),
    )?;
    
    // Emitir evento para indexadores
    Ok(Response::new()
        .add_attribute("action", "issue_credential")
        .add_attribute("credential_id", credential_id)
        .add_attribute("subject", subject_wallet)
        .add_attribute("kyc_level", format!("{:?}", kyc_level))
        .add_attribute("expiration", expiration_date.unwrap_or(0).to_string()))
}
```

**Criterios de Aceptación:**
- [ ] Solo el emisor autorizado puede emitir credenciales
- [ ] Cada credencial tiene un UUID único
- [ ] Las credenciales siguen el formato W3C VC
- [ ] Las credenciales expiran automáticamente (verificación en queries)
- [ ] Eventos emitidos para indexadores off-chain
- [ ] Cobertura de pruebas > 90%

#### 5.2.3 Contrato `revocation-registry`

**Propósito:** Lista inmutable de credenciales revocadas, consultable por cualquier cadena consumidora.

**Estructura de Estado:**
```rust
// contracts/cosmos/revocation-registry/src/state.rs

#[cw_serde]
pub struct RevocationEntry {
    /// ID de la credencial revocada
    pub credential_id: String,
    /// Wallet del sujeto
    pub subject: Addr,
    /// Razón de la revocación
    pub reason: RevocationReason,
    /// Timestamp de revocación
    pub revoked_at: u64,
    /// Autor que revocó
    pub revoked_by: Addr,
}

#[cw_serde]
pub enum RevocationReason {
    ComplianceViolation,
    SanctionsListMatch,
    UserRequest,
    Expiration,
    FraudDetected,
    Other(String),
}

pub const REVOCATIONS: Map<String, RevocationEntry> = Map::new("revocations");
pub const REVOKED_BY_SUBJECT: Map<Addr, Vec<String>> = Map::new("revoked_by_subject");
```

**Criterios de Aceptación:**
- [ ] Una credencial revocada no puede ser re-emitida con el mismo ID
- [ ] Las queries permiten verificar el estado de revocación en O(1)
- [ ] Eventos emitidos para sincronización cross-chain
- [ ] Lista de revocaciones es inmutable (no se puede "des-revocar")

#### 5.2.4 Contrato `merkle-anchor`

**Propósito:** Generar y exponer Merkle Roots de todas las identidades activas y credenciales válidas, para consumo por cadenas externas.

**Estructura de Datos:**
```rust
// contracts/cosmos/merkle-anchor/src/state.rs

#[cw_serde]
pub struct MerkleRoot {
    /// Hash raíz del árbol
    pub root: [u8; 32],
    /// Altura del árbol
    pub height: u32,
    /// Número de hojas (identidades)
    pub leaf_count: u64,
    /// Timestamp de generación
    pub generated_at: u64,
    /// Bloque en el que se generó
    pub block_height: u64,
    /// Versión del algoritmo (SHA256, Keccak256)
    pub algorithm: String,
}

#[cw_serde]
pub struct MerkleProof {
    /// Hoja a probar
    pub leaf: [u8; 32],
    /// Hermanos en el camino a la raíz
    pub siblings: Vec<[u8; 32]>,
    /// Índice de la hoja
    pub index: u64,
}

pub const CURRENT_ROOT: Item<MerkleRoot> = Item::new("current_root");
pub const ROOT_HISTORY: Map<u64, MerkleRoot> = Map::new("root_history");
pub const LEAVES: Map<Addr, [u8; 32]> = Map::new("leaves");
```

**Lógica de Generación:**
```rust
// contracts/cosmos/merkle-anchor/src/contract.rs

fn execute_update_root(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
) -> Result<Response, ContractError> {
    // Solo updater autorizado (gobernanza o relayer)
    let config = CONFIG.load(deps.storage)?;
    if info.sender != config.updater {
        return Err(ContractError::Unauthorized("Only authorized updater".into()));
    }
    
    // Recolectar todas las hojas (wallets con credenciales válidas)
    let leaves: Vec<[u8; 32]> = LEAVES
        .range(deps.storage, None, None, Order::Ascending)
        .map(|item| item.map(|(_, v)| v))
        .collect::<StdResult<Vec<_>>>()?;
    
    if leaves.is_empty() {
        return Err(ContractError::NoLeavesToAnchor);
    }
    
    // Construir árbol Merkle
    let (root, height) = build_merkle_tree(&leaves);
    
    let merkle_root = MerkleRoot {
        root,
        height,
        leaf_count: leaves.len() as u64,
        generated_at: env.block.time.seconds(),
        block_height: env.block.height,
        algorithm: "SHA256".into(),
    };
    
    // Guardar raíz actual
    CURRENT_ROOT.save(deps.storage, &merkle_root)?;
    
    // Guardar en historial
    ROOT_HISTORY.save(deps.storage, env.block.height, &merkle_root)?;
    
    Ok(Response::new()
        .add_attribute("action", "update_root")
        .add_attribute("root", hex::encode(root))
        .add_attribute("leaf_count", leaves.len().to_string())
        .add_attribute("height", height.to_string()))
}

fn build_merkle_tree(leaves: &[[u8; 32]]) -> ([u8; 32], u32) {
    if leaves.is_empty() {
        return ([0u8; 32], 0);
    }
    
    let mut current_level = leaves.to_vec();
    let mut height = 0;
    
    while current_level.len() > 1 {
        let mut next_level = Vec::new();
        
        for chunk in current_level.chunks(2) {
            let hash = if chunk.len() == 2 {
                hash_pair(&chunk[0], &chunk[1])
            } else {
                hash_pair(&chunk[0], &chunk[0]) // Duplicar si es impar
            };
            next_level.push(hash);
        }
        
        current_level = next_level;
        height += 1;
    }
    
    (current_level[0], height)
}

fn hash_pair(left: &[u8; 32], right: &[u8; 32]) -> [u8; 32] {
    let mut combined = Vec::with_capacity(64);
    combined.extend_from_slice(left);
    combined.extend_from_slice(right);
    
    let mut hasher = sha2::Sha256::new();
    hasher.update(&combined);
    let result = hasher.finalize();
    
    let mut hash = [0u8; 32];
    hash.copy_from_slice(&result);
    hash
}
```

**Criterios de Aceptación:**
- [ ] El Merkle Root se actualiza correctamente cuando cambian las identidades
- [ ] Las pruebas de inclusión (Merkle Proofs) son verificables off-chain
- [ ] El historial de roots permite verificar estados pasados
- [ ] La generación del árbol es eficiente (O(n log n))
- [ ] Documentación del formato de Merkle Proof en `docs/api/merkle-proof-format.md`

---

### 🔐 FASE 3: Privacidad Avanzada y Criptografía ZK

**Duración:** 3 semanas  
**Dependencias:** Fase 2 completada  
**Objetivo:** Garantizar privacidad de nivel institucional mediante TEE y Zero-Knowledge Proofs, permitiendo verificar cumplimiento sin revelar datos sensibles.

#### 5.3.1 Refactorización de `aegis-pii-vault` con TEE Real

**Problema Actual:** El contrato afirma usar TEE pero no realiza llamadas reales a un enclave.

**Solución:** Integrar con Secret Network runtime o implementar patrón de attestation verificable.

**Opción A: Secret Network Nativa (Recomendada)**

```rust
// contracts/cosmos/aegis-pii-vault/src/contract.rs

#[cfg(feature = "secret")]
use secret_toolkit::crypto::{sha_256, AESKey, Iv, PaddingRules, Aes128, Aes128Ctr64BE};

#[cfg(feature = "secret")]
fn execute_store_pii(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    user: String,
    encrypted_data: Binary,
    nonce: String,
) -> Result<Response, ContractError> {
    // Verificar que los datos estén cifrados (longitud mínima esperada)
    if encrypted_data.len() < 16 {
        return Err(ContractError::InvalidEncryptedData("Data too short".into()));
    }
    
    let user_addr = deps.api.addr_validate(&user)?;
    
    // Almacenar datos cifrados
    let pii_entry = PiiEntry {
        owner: user_addr.clone(),
        encrypted_data: encrypted_data.clone(),
        nonce,
        created_at: env.block.time.seconds(),
        access_count: 0,
    };
    
    PII_VAULT.save(deps.storage, user_addr.clone(), &pii_entry)?;
    
    Ok(Response::new()
        .add_attribute("action", "store_pii")
        .add_attribute("user", user)
        .add_attribute("data_size", encrypted_data.len().to_string()))
}

#[cfg(feature = "secret")]
fn execute_request_decryption(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    user: String,
    requester: String,
    purpose: String,
) -> Result<Response, ContractError> {
    let user_addr = deps.api.addr_validate(&user)?;
    let requester_addr = deps.api.addr_validate(&requester)?;
    
    // Verificar política de acceso
    let entry = PII_VAULT.load(deps.storage, user_addr.clone())?;
    
    let policy = ACCESS_POLICIES
        .may_load(deps.storage, (user_addr.clone(), requester_addr.clone()))?
        .unwrap_or(DecryptionPolicy::AdminOnly);
    
    match policy {
        DecryptionPolicy::AdminOnly => {
            let admin = ADMIN.load(deps.storage)?;
            if info.sender != admin {
                return Err(ContractError::Unauthorized("Only admin can decrypt".into()));
            }
        }
        DecryptionPolicy::AuthorizedUsers => {
            // Verificar que el requester esté en la lista
            let authorized = AUTHORIZED_USERS
                .may_load(deps.storage, (user_addr.clone(), requester_addr.clone()))?
                .unwrap_or(false);
            if !authorized {
                return Err(ContractError::Unauthorized("Not authorized".into()));
            }
        }
        DecryptionPolicy::Anyone => {
            // Permitir acceso, pero registrar
        }
    }
    
    // En Secret Network, la desencriptación ocurre automáticamente
    // al enviar la respuesta al cliente (el runtime maneja el enclave)
    // Aquí solo registramos la solicitud
    
    let request = DecryptionRequest {
        user: user_addr.clone(),
        requester: requester_addr.clone(),
        purpose,
        requested_at: env.block.time.seconds(),
        status: DecryptionStatus::Pending,
    };
    
    DECRYPTION_REQUESTS.save(
        deps.storage,
        (user_addr.clone(), env.block.height),
        &request,
    )?;
    
    Ok(Response::new()
        .add_attribute("action", "request_decryption")
        .add_attribute("user", user)
        .add_attribute("requester", requester))
}
```

**Opción B: Attestation Verificable (Para otras cadenas Cosmos)**

```rust
// contracts/cosmos/aegis-pii-vault/src/contract.rs

#[cw_serde]
pub struct EnclaveAttestation {
    /// Quote del enclave (SGX/Nitro)
    pub quote: Binary,
    /// Clave pública del enclave
    pub enclave_pubkey: Binary,
    /// Timestamp de la attestation
    pub timestamp: u64,
    /// Nonce para prevenir replay
    pub nonce: String,
}

fn execute_register_enclave(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    attestation: EnclaveAttestation,
) -> Result<Response, ContractError> {
    // Verificar attestation (simplificado, en producción usar librería de verificación)
    verify_enclave_attestation(&attestation)?;
    
    ENCLAVE_INFO.save(deps.storage, &EnclaveInfo {
        pubkey: attestation.enclave_pubkey.clone(),
        registered_at: env.block.time.seconds(),
        last_attestation: attestation.timestamp,
    })?;
    
    Ok(Response::new()
        .add_attribute("action", "register_enclave")
        .add_attribute("pubkey", hex::encode(&attestation.enclave_pubkey)))
}

fn verify_enclave_attestation(attestation: &EnclaveAttestation) -> Result<(), ContractError> {
    // En producción, verificar:
    // 1. Firma del quote por Intel/Amazon
    // 2. MRENCLAVE/MRSIGNER esperados
    // 3. Nonce no reutilizado
    // 4. Timestamp dentro de ventana aceptable
    
    if attestation.quote.len() < 100 {
        return Err(ContractError::InvalidAttestation("Quote too short".into()));
    }
    
    Ok(())
}
```

**Criterios de Aceptación:**
- [ ] El contrato rechaza datos en texto plano
- [ ] La attestation del enclave es verificable criptográficamente
- [ ] Las solicitudes de desencriptación se registran y auditan
- [ ] Políticas de acceso configurables por usuario
- [ ] Cobertura de pruebas > 85%

#### 5.3.2 Verificador ZK Robusto (`aegis-zk-verifier`)

**Mejoras a implementar:**

```rust
// contracts/cosmos/aegis-zk-verifier/src/contract.rs

#[cw_serde]
pub struct VerificationRequest {
    /// ID único de la solicitud
    pub id: String,
    /// Quién solicita la verificación
    pub requester: Addr,
    /// Prueba a verificar
    pub proof: Binary,
    /// Inputs públicos
    pub public_inputs: Vec<String>,
    /// Versión del algoritmo
    pub algorithm_version: String,
    /// Timestamp de la solicitud
    pub requested_at: u64,
    /// Estado de la verificación
    pub status: VerificationStatus,
}

#[cw_serde]
pub enum VerificationStatus {
    Pending,
    Valid,
    Invalid,
    Expired,
}

fn execute_verify_proof(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    proof: String,
    inputs: Vec<String>,
    algorithm_version: String,
) -> Result<Response, ContractError> {
    // 1. Cargar clave de verificación
    let key_entry = VERIFICATION_KEYS
        .load(deps.storage, algorithm_version.clone())
        .or_else(|_| {
            let config = CONFIG.load(deps.storage)?;
            let default_key = config.default_verification_key
                .ok_or(ContractError::VerificationKeyNotFound("No default VK".into()))?;
            Ok(VerificationKeyEntry {
                algorithm_version: algorithm_version.clone(),
                verification_key: default_key,
                algorithm_name: "default".into(),
                activated_at: env.block.time.seconds(),
                status: VerificationKeyStatus::Active,
            })
        })?;
    
    // 2. Decodificar prueba
    let proof_bytes = general_purpose::STANDARD
        .decode(&proof)
        .map_err(|e| ContractError::InvalidProof(format!("Base64 decode failed: {}", e)))?;
    
    let proof_obj = Proof::<ark_bn254::Bn254>::deserialize_uncompressed(&mut &proof_bytes[..])
        .map_err(|e| ContractError::InvalidProof(format!("Proof deserialization failed: {}", e)))?;
    
    // 3. Decodificar clave de verificación
    let vk_bytes = general_purpose::STANDARD
        .decode(&key_entry.verification_key)
        .map_err(|e| ContractError::InvalidProof(format!("VK decode failed: {}", e)))?;
    
    let verifying_key = VerifyingKey::<ark_bn254::Bn254>::deserialize_uncompressed(&mut &vk_bytes[..])
        .map_err(|e| ContractError::ArkworksError(format!("VK deserialization failed: {}", e)))?;
    
    // 4. Convertir inputs a field elements
    let public_inputs: Vec<Fr> = inputs
        .iter()
        .filter_map(|input| {
            general_purpose::STANDARD
                .decode(input)
                .ok()
                .and_then(|bytes| bytes_to_fr(&bytes))
        })
        .collect();
    
    if public_inputs.is_empty() {
        return Err(ContractError::InvalidContext("No valid public inputs".into()));
    }
    
    // 5. Preparar clave de verificación (precomputación)
    let pvk = PreparedVerifyingKey::from(verifying_key);
    
    // 6. Verificar prueba
    let result = ark_groth16::Groth16::<ark_bn254::Bn254>::verify_proof(
        &pvk,
        &proof_obj,
        &public_inputs[..],
    );
    
    match result {
        Ok(true) => Ok(Response::new()
            .add_attribute("action", "verify_proof")
            .add_attribute("status", "valid")
            .add_attribute("algorithm_version", algorithm_version)
            .add_attribute("timestamp", env.block.time.seconds().to_string())),
        Ok(false) | Err(_) => Err(ContractError::ZKVerificationFailed(
            "Proof verification failed".into()
        )),
    }
}
```

**Circuitos ZK a soportar:**

1. **KYC Inclusion Proof:** Prueba que una wallet está en el Merkle Root de identidades aprobadas
2. **Age Verification:** Prueba que el usuario es mayor de 18 sin revelar fecha de nacimiento
3. **Jurisdiction Proof:** Prueba que el usuario es de una jurisdicción permitida
4. **Sanctions Check:** Prueba que el usuario no está en listas de sanciones

**Criterios de Aceptación:**
- [ ] Verificación de pruebas Groth16 en < 500k gas
- [ ] Soporte para múltiples versiones de Verification Keys
- [ ] Manejo robusto de errores de deserialización
- [ ] Documentación de los circuitos ZK en `docs/architecture/zk-circuits.md`
- [ ] Scripts de generación de pruebas de prueba en `scripts/zk-test-proofs/`

#### 5.3.3 Nullifier con TTL y Provenance

**Mejoras a `aegis-nullifier`:**

```rust
// contracts/cosmos/aegis-nullifier/src/state.rs

#[cw_serde]
pub struct NullifierEntry {
    /// Hash del nullifier
    pub hash: [u8; 32],
    /// Quién registró el nullifier
    pub registered_by: Addr,
    /// Contexto de uso (ej. "transfer", "mint")
    pub context: String,
    /// Timestamp de registro
    pub registered_at: u64,
    /// Expiración (None = nunca expira)
    pub expires_at: Option<u64>,
}

pub const NULLIFIERS: Map<[u8; 32], NullifierEntry> = Map::new("nullifiers");
pub const NULLIFIERS_BY_CONTEXT: Map<(String, [u8; 32]), ()> = Map::new("nullifiers_by_context");
```

```rust
// contracts/cosmos/aegis-nullifier/src/contract.rs

fn execute_register_nullifier(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    nullifier_hash: String,
    context: String,
    ttl_seconds: Option<u64>,
) -> Result<Response, ContractError> {
    let hash_bytes = hex::decode(&nullifier_hash)
        .map_err(|_| ContractError::InvalidNullifier("Invalid hex".into()))?;
    
    if hash_bytes.len() != 32 {
        return Err(ContractError::InvalidNullifier("Must be 32 bytes".into()));
    }
    
    let mut hash = [0u8; 32];
    hash.copy_from_slice(&hash_bytes);
    
    // Verificar que no exista
    if NULLIFIERS.may_load(deps.storage, hash)?.is_some() {
        return Err(ContractError::NullifierAlreadyExists(nullifier_hash));
    }
    
    let expires_at = ttl_seconds.map(|ttl| env.block.time.seconds() + ttl);
    
    let entry = NullifierEntry {
        hash,
        registered_by: info.sender.clone(),
        context: context.clone(),
        registered_at: env.block.time.seconds(),
        expires_at,
    };
    
    NULLIFIERS.save(deps.storage, hash, &entry)?;
    NULLIFIERS_BY_CONTEXT.save(deps.storage, (context.clone(), hash), &())?;
    
    Ok(Response::new()
        .add_attribute("action", "register_nullifier")
        .add_attribute("hash", nullifier_hash)
        .add_attribute("context", context)
        .add_attribute("registered_by", info.sender.to_string()))
}

fn execute_cleanup_expired(
    deps: DepsMut,
    env: Env,
    _info: MessageInfo,
) -> Result<Response, ContractError> {
    let current_time = env.block.time.seconds();
    let mut cleaned = 0;
    
    // Recolectar nullifiers expirados
    let expired: Vec<[u8; 32]> = NULLIFIERS
        .range(deps.storage, None, None, Order::Ascending)
        .filter_map(|item| {
            item.ok().and_then(|(hash, entry)| {
                if let Some(expires_at) = entry.expires_at {
                    if expires_at < current_time {
                        return Some(hash);
                    }
                }
                None
            })
        })
        .collect();
    
    // Eliminar nullifiers expirados
    for hash in &expired {
        if let Some(entry) = NULLIFIERS.may_load(deps.storage, *hash)? {
            NULLIFIERS.remove(deps.storage, *hash);
            NULLIFIERS_BY_CONTEXT.remove(deps.storage, (entry.context.clone(), *hash));
            cleaned += 1;
        }
    }
    
    Ok(Response::new()
        .add_attribute("action", "cleanup_expired")
        .add_attribute("cleaned_count", cleaned.to_string()))
}
```

**Criterios de Aceptación:**
- [ ] Nullifiers con TTL se limpian automáticamente
- [ ] Provenance tracking (quién registró cada nullifier)
- [ ] Queries por contexto eficientes
- [ ] Mecanismo de cleanup invocable por cualquier usuario (incentivado)

---

### 🌉 FASE 4: Interoperabilidad Cross-Chain (IBC)

**Duración:** 3 semanas  
**Dependencias:** Fases 2 y 3 completadas  
**Objetivo:** Permitir que cadenas externas consuman el estado de identidad de AEGIS Cosmos de manera segura y asíncrona mediante IBC.

#### 5.4.1 Handlers IBC Robustos con Rollback

**Problema Actual:** `ibc_packet_timeout` no realiza rollback de estado.

**Solución:** Implementar estado `PENDING_VERIFICATIONS` y lógica de rollback.

```rust
// contracts/cosmos/aegis-zk-verifier/src/state.rs

#[cw_serde]
pub struct PendingVerification {
    /// ID del paquete IBC
    pub packet_sequence: u64,
    /// Canal de origen
    pub source_channel: String,
    /// Datos de la verificación
    pub proof: Binary,
    pub public_inputs: Vec<String>,
    pub algorithm_version: String,
    /// Timestamp de envío
    pub sent_at: u64,
    /// Timeout (en segundos desde sent_at)
    pub timeout_seconds: u64,
}

pub const PENDING_VERIFICATIONS: Map<(String, u64), PendingVerification> = 
    Map::new("pending_verifications");
```

```rust
// contracts/cosmos/aegis-zk-verifier/src/ibc_impl.rs

pub fn ibc_packet_timeout(
    deps: DepsMut,
    env: Env,
    packet: IbcPacket,
) -> Result<Response, ContractError> {
    let packet_data: IbcPacketData = from_json(&packet.data)
        .map_err(|e| ContractError::IbcError(format!("Failed to parse packet: {}", e)))?;
    
    // Rollback: eliminar de PENDING_VERIFICATIONS
    let key = (packet.src.channel_id.clone(), packet.sequence);
    
    if PENDING_VERIFICATIONS.may_load(deps.storage, key.clone())?.is_some() {
        PENDING_VERIFICATIONS.remove(deps.storage, key);
        
        // Emitir evento de rollback para indexadores
        Ok(Response::new()
            .add_attribute("action", "ibc_packet_timeout")
            .add_attribute("channel_id", packet.src.channel_id)
            .add_attribute("sequence", packet.sequence.to_string())
            .add_attribute("status", "rolled_back")
            .add_attribute("timestamp", env.block.time.seconds().to_string()))
    } else {
        // Paquete no estaba pendiente (ya fue procesado o nunca existió)
        Ok(Response::new()
            .add_attribute("action", "ibc_packet_timeout")
            .add_attribute("status", "no_pending_state"))
    }
}

pub fn ibc_packet_ack(
    deps: DepsMut,
    env: Env,
    packet: IbcPacket,
    acknowledgement: Vec<u8>,
) -> Result<Response, ContractError> {
    let packet_data: IbcPacketData = from_json(&packet.data)
        .map_err(|e| ContractError::IbcError(format!("Failed to parse packet: {}", e)))?;
    
    // Parsear acknowledgement
    let ack: IbcAckResponse = from_json(&acknowledgement)
        .map_err(|e| ContractError::IbcError(format!("Failed to parse ack: {}", e)))?;
    
    // Eliminar de PENDING_VERIFICATIONS
    let key = (packet.src.channel_id.clone(), packet.sequence);
    PENDING_VERIFICATIONS.remove(deps.storage, key);
    
    // Procesar resultado
    match ack.verification_status.as_str() {
        "valid" => {
            // Almacenar resultado exitoso
            VERIFICATION_RESULTS.save(
                deps.storage,
                (packet.src.channel_id.clone(), packet.sequence),
                &VerificationResult {
                    status: VerificationStatus::Valid,
                    verified_at: env.block.time.seconds(),
                },
            )?;
        }
        "invalid" => {
            VERIFICATION_RESULTS.save(
                deps.storage,
                (packet.src.channel_id.clone(), packet.sequence),
                &VerificationResult {
                    status: VerificationStatus::Invalid,
                    verified_at: env.block.time.seconds(),
                },
            )?;
        }
        _ => {
            return Err(ContractError::IbcError(format!(
                "Unknown verification status: {}",
                ack.verification_status
            )));
        }
    }
    
    Ok(Response::new()
        .add_attribute("action", "ibc_packet_ack")
        .add_attribute("channel_id", packet.src.channel_id)
        .add_attribute("sequence", packet.sequence.to_string())
        .add_attribute("status", ack.verification_status))
}
```

**Criterios de Aceptación:**
- [ ] Timeouts realizan rollback completo del estado pendiente
- [ ] Acknowledgements procesan resultados correctamente
- [ ] Pruebas de integración con dos cadenas Cosmos locales
- [ ] Documentación del protocolo IBC en `docs/architecture/ibc-protocol.md`

#### 5.4.2 Sincronización de Merkle Roots vía IBC

**Nuevo contrato `ibc-state-sync`:**

```rust
// contracts/cosmos/ibc-state-sync/src/contract.rs

fn execute_send_merkle_root(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    target_channel: String,
    timeout_seconds: u64,
) -> Result<Response, ContractError> {
    // Solo sincronizador autorizado
    let config = CONFIG.load(deps.storage)?;
    if info.sender != config.sync_authority {
        return Err(ContractError::Unauthorized("Only sync authority".into()));
    }
    
    // Obtener Merkle Root actual
    let root = MERKLE_ANCHOR_QUERY.query_current_root(deps)?;
    
    // Construir paquete IBC
    let packet_data = MerkleRootPacket {
        root: hex::encode(root.root),
        leaf_count: root.leaf_count,
        block_height: root.block_height,
        generated_at: root.generated_at,
    };
    
    let packet_binary = to_json_binary(&packet_data)?;
    
    let msg = IbcMsg::SendPacket {
        channel_id: target_channel.clone(),
        data: packet_binary,
        timeout: IbcTimeout::with_timestamp(
            env.block.time.plus_seconds(timeout_seconds)
        ),
    };
    
    // Registrar como pendiente
    PENDING_ROOTS.save(
        deps.storage,
        (target_channel.clone(), env.block.height),
        &PendingRoot {
            root: root.root,
            sent_at: env.block.time.seconds(),
            timeout_seconds,
        },
    )?;
    
    Ok(Response::new()
        .add_message(msg)
        .add_attribute("action", "send_merkle_root")
        .add_attribute("channel", target_channel)
        .add_attribute("root", hex::encode(root.root)))
}
```

**Criterios de Aceptación:**
- [ ] Merkle Roots se envían correctamente a cadenas suscritas
- [ ] Timeouts manejados con rollback
- [ ] Historial de sincronizaciones disponible para auditoría
- [ ] Documentación del flujo de sincronización en `docs/architecture/ibc-sync-flow.md`

---

### 🏛️ FASE 5: Gobernanza Descentralizada

**Duración:** 2 semanas  
**Dependencias:** Fase 1 completada  
**Objetivo:** Implementar un sistema DAO completo con quórum, timelock y snapshot de pesos de voto para gobernar los contratos AEGIS.

#### 5.5.1 Sistema de Gobernanza con Snapshot

**Mejoras a `aegis-governance`:**

```rust
// contracts/cosmos/aegis-governance/src/state.rs

#[cw_serde]
pub struct Proposal {
    pub id: u64,
    pub proposer: Addr,
    pub title: String,
    pub description: String,
    pub status: ProposalStatus,
    pub votes_for: Uint128,
    pub votes_against: Uint128,
    pub votes_abstain: Uint128,
    /// Snapshot de pesos de voto al momento de creación
    pub voting_power_snapshot: Map<Addr, Uint128>,
    /// Timestamp de creación
    pub created_at: u64,
    /// Timestamp de inicio de votación
    pub voting_starts_at: u64,
    /// Timestamp de fin de votación
    pub voting_ends_at: u64,
    /// Timestamp de ejecución (después de timelock)
    pub executable_at: Option<u64>,
    /// Mensajes a ejecutar si pasa
    pub messages: Vec<ProposalMessage>,
}

#[cw_serde]
pub enum ProposalStatus {
    Pending,
    VotingPeriod,
    Passed,
    Rejected,
    QuorumNotReached,
    Executed,
    Failed,
    Cancelled,
    Vetoed,
}

#[cw_serde]
pub struct Config {
    /// Porcentaje de quórum requerido (0-100)
    pub quorum_percent: u8,
    /// Porcentaje de umbral para aprobar (0-100)
    pub threshold_percent: u8,
    /// Duración del período de votación (segundos)
    pub voting_period_seconds: u64,
    /// Duración del timelock antes de ejecución (segundos)
    pub timelock_seconds: u64,
    /// Token de gobernanza (para pesos de voto)
    pub governance_token: Addr,
    /// Multisig que puede vetar propuestas
    pub veto_authority: Option<Addr>,
}
```

```rust
// contracts/cosmos/aegis-governance/src/contract.rs

fn execute_submit_proposal(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    title: String,
    description: String,
    messages: Vec<ProposalMessage>,
) -> Result<Response, ContractError> {
    let config = CONFIG.load(deps.storage)?;
    
    // Verificar que el proposer tenga tokens de gobernanza (umbral mínimo)
    let proposer_balance: Uint128 = deps.querier.query_wasm_smart(
        config.governance_token.clone(),
        &Cw20QueryMsg::Balance { address: info.sender.to_string() },
    )?;
    
    if proposer_balance < config.min_proposal_threshold {
        return Err(ContractError::InsufficientVotingPower(
            proposer_balance,
            config.min_proposal_threshold,
        ));
    }
    
    // Capturar snapshot de pesos de voto
    let mut snapshot = Map::new(&format!("proposal_{}_votes", NEXT_PROPOSAL_ID.load(deps.storage)?));
    
    // Iterar sobre todos los holders del token de gobernanza
    // (En producción, usar un índice o evento para eficiencia)
    let holders: Vec<(Addr, Uint128)> = query_all_token_holders(deps.as_ref(), &config.governance_token)?;
    
    for (holder, balance) in holders {
        snapshot.save(deps.storage, holder, &balance)?;
    }
    
    let proposal_id = NEXT_PROPOSAL_ID.load(deps.storage)?;
    NEXT_PROPOSAL_ID.save(deps.storage, &(proposal_id + 1))?;
    
    let proposal = Proposal {
        id: proposal_id,
        proposer: info.sender.clone(),
        title,
        description,
        status: ProposalStatus::Pending,
        votes_for: Uint128::zero(),
        votes_against: Uint128::zero(),
        votes_abstain: Uint128::zero(),
        voting_power_snapshot: snapshot,
        created_at: env.block.time.seconds(),
        voting_starts_at: env.block.time.seconds(),
        voting_ends_at: env.block.time.seconds() + config.voting_period_seconds,
        executable_at: None,
        messages,
    };
    
    PROPOSALS.save(deps.storage, proposal_id, &proposal)?;
    
    Ok(Response::new()
        .add_attribute("action", "submit_proposal")
        .add_attribute("proposal_id", proposal_id.to_string())
        .add_attribute("proposer", info.sender.to_string()))
}

fn execute_vote(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    proposal_id: u64,
    vote: VoteOption,
) -> Result<Response, ContractError> {
    let mut proposal = PROPOSALS.load(deps.storage, proposal_id)?;
    
    // Verificar que esté en período de votación
    let current_time = env.block.time.seconds();
    if current_time < proposal.voting_starts_at || current_time > proposal.voting_ends_at {
        return Err(ContractError::VotingPeriodEnded);
    }
    
    // Obtener peso de voto del snapshot (no del balance actual)
    let voting_power = proposal
        .voting_power_snapshot
        .may_load(deps.storage, info.sender.clone())?
        .unwrap_or(Uint128::zero());
    
    if voting_power.is_zero() {
        return Err(ContractError::NoVotingPower);
    }
    
    // Verificar que no haya votado ya
    let vote_key = (proposal_id, info.sender.clone());
    if VOTES.may_load(deps.storage, vote_key.clone())?.is_some() {
        return Err(ContractError::AlreadyVoted);
    }
    
    // Registrar voto
    match vote {
        VoteOption::For => proposal.votes_for += voting_power,
        VoteOption::Against => proposal.votes_against += voting_power,
        VoteOption::Abstain => proposal.votes_abstain += voting_power,
    }
    
    VOTES.save(deps.storage, vote_key, &vote)?;
    PROPOSALS.save(deps.storage, proposal_id, &proposal)?;
    
    Ok(Response::new()
        .add_attribute("action", "vote")
        .add_attribute("proposal_id", proposal_id.to_string())
        .add_attribute("voter", info.sender.to_string())
        .add_attribute("vote", format!("{:?}", vote))
        .add_attribute("voting_power", voting_power.to_string()))
}

fn execute_execute_proposal(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    proposal_id: u64,
) -> Result<Response, ContractError> {
    let mut proposal = PROPOSALS.load(deps.storage, proposal_id)?;
    let config = CONFIG.load(deps.storage)?;
    
    // Verificar que el período de votación haya terminado
    let current_time = env.block.time.seconds();
    if current_time < proposal.voting_ends_at {
        return Err(ContractError::VotingPeriodNotEnded);
    }
    
    // Calcular resultados
    let total_votes = proposal.votes_for + proposal.votes_against + proposal.votes_abstain;
    let total_voting_power = query_total_supply(deps.as_ref(), &config.governance_token)?;
    
    let quorum_reached = total_votes * Uint128::from(100u128) >= 
        total_voting_power * Uint128::from(config.quorum_percent as u128);
    
    if !quorum_reached {
        proposal.status = ProposalStatus::QuorumNotReached;
        PROPOSALS.save(deps.storage, proposal_id, &proposal)?;
        return Err(ContractError::QuorumNotReached);
    }
    
    let threshold_met = proposal.votes_for * Uint128::from(100u128) >= 
        (proposal.votes_for + proposal.votes_against) * Uint128::from(config.threshold_percent as u128);
    
    if !threshold_met {
        proposal.status = ProposalStatus::Rejected;
        PROPOSALS.save(deps.storage, proposal_id, &proposal)?;
        return Err(ContractError::ThresholdNotMet);
    }
    
    // Verificar timelock
    if proposal.executable_at.is_none() {
        proposal.executable_at = Some(current_time + config.timelock_seconds);
        proposal.status = ProposalStatus::Passed;
        PROPOSALS.save(deps.storage, proposal_id, &proposal)?;
        return Ok(Response::new()
            .add_attribute("action", "proposal_passed")
            .add_attribute("executable_at", proposal.executable_at.unwrap().to_string()));
    }
    
    if current_time < proposal.executable_at.unwrap() {
        return Err(ContractError::TimelockNotExpired);
    }
    
    // Ejecutar mensajes
    let mut response = Response::new();
    for msg in &proposal.messages {
        response = response.add_message(msg.to_cosmos_msg()?);
    }
    
    proposal.status = ProposalStatus::Executed;
    PROPOSALS.save(deps.storage, proposal_id, &proposal)?;
    
    Ok(response
        .add_attribute("action", "execute_proposal")
        .add_attribute("proposal_id", proposal_id.to_string()))
}
```

**Criterios de Aceptación:**
- [ ] Snapshot de pesos de voto capturado al crear propuesta
- [ ] Quórum verificable y obligatorio
- [ ] Timelock respetado antes de ejecución
- [ ] Mecanismo de veto funcional
- [ ] Pruebas de integración con `cw-multi-test` cubriendo todos los escenarios
- [ ] Documentación del proceso de gobernanza en `docs/governance/process.md`

---

### 🔒 FASE 6: Hardening, Auditoría y Producción

**Duración:** 2 semanas  
**Dependencias:** Todas las fases anteriores completadas  
**Objetivo:** Preparar el código para una auditoría de seguridad externa formal y asegurar calidad de producción.

#### 5.6.1 Suite Completa de Pruebas de Seguridad

**Pruebas a implementar:**

```rust
// tests/security/src/lib.rs

#[test]
fn test_reentrancy_protection() {
    // CosmWasm no es vulnerable a reentrancia por diseño,
    // pero verificamos que no haya llamadas externas inseguras
}

#[test]
fn test_integer_overflow_underflow() {
    // Verificar que todas las operaciones aritméticas usen checked_*
}

#[test]
fn test_unauthorized_access() {
    // Intentar ejecutar funciones admin desde cuentas no autorizadas
}

#[test]
fn test_timestamp_manipulation() {
    // Verificar que el contrato no dependa críticamente de timestamps
}

#[test]
fn test_front_running_protection() {
    // Verificar que no haya ventanas de oportunidad para front-running
}

#[test]
fn test_denial_of_service() {
    // Verificar que bucles estén acotados y gas sea predecible
}

#[test]
fn test_cryptographic_correctness() {
    // Verificar que las firmas y hashes se validen correctamente
}
```

**Criterios de Aceptación:**
- [ ] Cobertura de pruebas > 95% en contratos críticos
- [ ] Todas las pruebas de seguridad pasan
- [ ] `cargo audit` no reporta vulnerabilidades
- [ ] `cargo deny` verifica licencias de dependencias

#### 5.6.2 Documentación para Auditoría Externa

**Documentos a preparar:**

1. **Threat Model (`docs/security/threat-model.md`):**
   - Activos críticos
   - Actores de amenaza
   - Vectores de ataque
   - Mitigaciones implementadas

2. **Attack Surface (`docs/security/attack-surface.md`):**
   - Entry points públicos
   - Suposiciones de confianza
   - Límites del sistema

3. **Cryptographic Specifications (`docs/security/crypto-specs.md`):**
   - Algoritmos utilizados
   - Longitudes de clave
   - Fuentes de aleatoriedad

4. **Deployment Checklist (`docs/security/deployment-checklist.md`):**
   - Verificaciones pre-despliegue
   - Configuraciones de seguridad
   - Plan de respuesta a incidentes

**Criterios de Aceptación:**
- [ ] Todos los documentos revisados por el equipo de seguridad
- [ ] Documentación lista para entregar a firma de auditoría
- [ ] Proceso de auditoría definido con Oak Security o Halborn

#### 5.6.3 Optimización de Gas

**Técnicas a aplicar:**

```rust
// ANTES (Ineficiente)
let balance = BALANCES.load(deps.storage, addr.clone())?;
BALANCES.save(deps.storage, addr, &(balance + amount))?;

// DESPUÉS (Eficiente)
BALANCES.update(deps.storage, addr, |existing| -> StdResult<_> {
    Ok(existing.unwrap_or(Uint128::zero()) + amount)
})?;
```

**Criterios de Aceptación:**
- [ ] Gas promedio por transacción < 500k para operaciones comunes
- [ ] Sin bucles no acotados en rutas críticas
- [ ] Uso de iteradores con límites en queries

---

### 📊 FASE 7: Observabilidad y Operaciones

**Duración:** 2 semanas  
**Dependencias:** Fase 6 completada  
**Objetivo:** Establecer monitoreo, alertas y procedimientos operativos para producción.

#### 5.7.1 Métricas de Negocio

**Métricas a exponer:**

```rust
// contracts/cosmos/aegis-rwa/src/contract.rs

// Emitir eventos detallados para indexadores
Ok(Response::new()
    .add_attribute("action", "transfer")
    .add_attribute("from", sender.to_string())
    .add_attribute("to", recipient)
    .add_attribute("amount", amount.to_string())
    .add_attribute("timestamp", env.block.time.seconds().to_string())
    .add_attribute("block_height", env.block.height.to_string())
    .add_attribute("tx_hash", env.transaction.map(|t| t.hash).unwrap_or_default()))
```

**Dashboard de Grafana:**
- Total de identidades registradas
- Credenciales emitidas por día
- Merkle Roots generados
- Transacciones IBC exitosas/fallidas
- Propuestas de gobernanza activas

**Criterios de Aceptación:**
- [ ] Todas las métricas de negocio disponibles en Grafana
- [ ] Alertas configuradas para anomalías
- [ ] Runbooks para incidentes comunes

#### 5.7.2 Procedimientos Operativos

**Runbooks a crear:**

1. **Emergency Pause (`docs/runbooks/emergency-pause.md`):**
   - Cómo pausar contratos en caso de incidente
   - Quién tiene autoridad
   - Proceso de reactivación

2. **Contract Migration (`docs/runbooks/contract-migration.md`):**
   - Proceso paso a paso para migrar contratos
   - Verificaciones pre y post migración
   - Rollback plan

3. **Key Compromise (`docs/runbooks/key-compromise.md`):**
   - Qué hacer si una clave admin se compromete
   - Proceso de rotación de claves
   - Notificación a usuarios

4. **IBC Channel Issues (`docs/runbooks/ibc-issues.md`):**
   - Cómo diagnosticar problemas de canales IBC
   - Proceso de reapertura de canales
   - Sincronización de estado

**Criterios de Aceptación:**
- [ ] Todos los runbooks probados en entorno de staging
- [ ] Equipo de operaciones entrenado
- [ ] Simulacros de incidentes realizados

---

## 6. Plan de Testing Integral

### 6.1 Pirámide de Pruebas

```
           ┌─────────────┐
           │  E2E Tests  │  < 10% (Flujos completos)
           ├─────────────┤
           │ Integration │  < 30% (cw-multi-test)
           ├─────────────┤
           │   Unit      │  > 60% (Por función)
           └─────────────┘
```

### 6.2 Cobertura por Contrato

| Contrato | Unit | Integration | E2E | Seguridad |
|----------|------|-------------|-----|-----------|
| aegis-rwa | 95% | 90% | 85% | 100% |
| aegis-zk-verifier | 90% | 85% | 80% | 100% |
| aegis-nullifier | 95% | 90% | 85% | 95% |
| aegis-governance | 95% | 95% | 90% | 100% |
| aegis-pii-vault | 90% | 85% | 80% | 100% |
| identity-registry | 95% | 90% | 85% | 95% |
| credential-issuer | 95% | 90% | 85% | 100% |
| revocation-registry | 95% | 90% | 85% | 95% |
| merkle-anchor | 90% | 85% | 80% | 95% |

### 6.3 Herramientas de Testing

- **Unitarias:** `cargo test` con `mock_dependencies`
- **Integración:** `cw-multi-test` para simulación de cadena
- **E2E:** Scripts bash con `wasmd` CLI
- **Fuzzing:** `cargo fuzz` para módulos criptográficos
- **Property-based:** `proptest` para invariantes

---

## 7. Plan de Seguridad y Compliance

### 7.1 Principios de Seguridad

1. **Defense in Depth:** Múltiples capas de validación
2. **Least Privilege:** Roles mínimos necesarios
3. **Fail Secure:** Errores bloquean, no permiten
4. **Audit Trail:** Toda acción registrada
5. **Cryptographic Agility:** Algoritmos actualizables

### 7.2 Compliance Normativo

| Regulación | Aplicación | Implementación |
|------------|------------|----------------|
| GDPR | Datos personales | PII Vault con TEE, derecho al olvido |
| MiCA (UE) | Activos cripto | KYC/AML en emisión y transferencia |
| FATF Travel Rule | Transferencias | Metadata de origen/destino |
| OFAC | Sanciones | Listas actualizadas cada 24h |

### 7.3 Auditorías Programadas

| Fase | Auditoría | Firma Objetivo | Fecha Estimada |
|------|-----------|----------------|----------------|
| Fase 3 | ZK Circuits | Veridise | Semana 8 |
| Fase 6 | Smart Contracts | Oak Security | Semana 16 |
| Fase 7 | Infraestructura | Trail of Bits | Semana 18 |

---

## 8. Plan de Despliegue

### 8.1 Entornos

| Entorno | Propósito | Cadencia de Despliegue |
|---------|-----------|------------------------|
| Local | Desarrollo | Cada commit |
| Devnet | Testing | Diario |
| Testnet | Pre-producción | Semanal |
| Mainnet | Producción | Mensual (post-auditoría)

### 8.2 Estrategia de Despliegue

1. **Blue-Green Deployment:** Dos conjuntos de contratos, switch atómico
2. **Feature Flags:** Nuevas funcionalidades desactivadas por defecto
3. **Gradual Rollout:** 10% -> 50% -> 100% de usuarios
4. **Automated Rollback:** Si métricas degradan, revertir automáticamente

### 8.3 Checklist de Despliegue

- [ ] Todas las pruebas pasan
- [ ] Auditoría de seguridad completada
- [ ] Documentación actualizada
- [ ] Equipo de operaciones notificado
- [ ] Monitoreo y alertas configurados
- [ ] Plan de rollback documentado
- [ ] Comunicación a usuarios preparada

---

## 9. KPIs y Métricas de Éxito

### 9.1 KPIs Técnicos

| KPI | Objetivo | Medición |
|-----|----------|----------|
| Tiempo de bloque | < 7s | Prometheus |
| Gas promedio | < 500k | Logs de transacciones |
| Cobertura de pruebas | > 90% | `cargo tarpaulin` |
| Uptime | > 99.9% | Monitoreo externo |
| Tiempo de respuesta API | < 500ms | APM |

### 9.2 KPIs de Negocio

| KPI | Objetivo | Medición |
|-----|----------|----------|
| Identidades registradas | 1000 en 3 meses | Query on-chain |
| Credenciales emitidas | 500 en 3 meses | Query on-chain |
| Cadenas integradas | 2 (Solana + 1) | Documentación |
| Propuestas de gobernanza | 10 en 6 meses | Query on-chain |

### 9.3 KPIs de Seguridad

| KPI | Objetivo | Medición |
|-----|----------|----------|
| Vulnerabilidades críticas | 0 | Auditorías |
| Incidentes de seguridad | 0 | Runbooks |
| Tiempo de respuesta a incidentes | < 1h | Alertas |

---

## 10. Gestión de Riesgos

### 10.1 Matriz de Riesgos

| Riesgo | Probabilidad | Impacto | Mitigación |
|--------|--------------|---------|------------|
| Bug en contrato ZK | Media | Crítico | Auditoría externa + tests exhaustivos |
| Compromiso de clave admin | Baja | Crítico | Multisig + timelock + monitoreo |
| Fallo en IBC | Media | Alto | Timeouts + rollback + monitoreo |
| Cambio regulatorio | Alta | Alto | Arquitectura modular + upgradability |
| Dependencia de Secret Network | Media | Medio | Plan B con TEE alternativo |

### 10.2 Plan de Contingencia

**Escenario 1: Vulnerabilidad crítica descubierta post-despliegue**
1. Pausar contratos afectados
2. Comunicar a usuarios
3. Desplegar contrato migrado con fix
4. Migrar estado vía gobernanza
5. Reactivar contratos
6. Post-mortem y lecciones aprendidas

**Escenario 2: Cadena consumidora (Solana) falla**
1. AEGIS Cosmos continúa operando normalmente
2. Merkle Roots siguen actualizándose
3. Cuando Solana se recupere, sincroniza estado
4. No hay pérdida de datos ni integridad

---

## 11. Anexos Técnicos

### 11.1 Glosario de Términos

| Término | Definición |
|---------|------------|
| **DID** | Decentralized Identifier, identificador único descentralizado |
| **VC** | Verifiable Credential, credencial verificable criptográficamente |
| **TEE** | Trusted Execution Environment, entorno de ejecución confiable |
| **ZKP** | Zero-Knowledge Proof, prueba de conocimiento cero |
| **IBC** | Inter-Blockchain Communication, protocolo de comunicación entre cadenas |
| **PDA** | Program Derived Address, dirección derivada de programa (Solana) |
| **RWA** | Real World Asset, activo del mundo real tokenizado |

### 11.2 Referencias

- [CosmWasm Documentation](https://docs.cosmwasm.com/)
- [W3C Verifiable Credentials](https://www.w3.org/TR/vc-data-model/)
- [IBC Specification](https://github.com/cosmos/ibc)
- [arkworks-rs](https://github.com/arkworks-rs)
- [Secret Network Docs](https://docs.scrt.network/)

### 11.3 Contacto y Soporte

- **Arquitectura:** architecture@aegis.network
- **Seguridad:** security@aegis.network
- **Operaciones:** ops@aegis.network
- **Comunidad:** Discord: discord.gg/aegis-network

---

## 📝 Conclusión

Este roadmap representa un plan exhaustivo y realista para transformar `aegis_cosmos` en un Motor de Identidad y Cumplimiento Institucional de grado producción. Cada fase está diseñada para construir sobre la anterior, minimizando riesgos y maximizando la calidad del entregable final.


**Éxito del proyecto depende de:**
- Disciplina en la ejecución de fases
- Comunicación transparente de bloqueos
- Flexibilidad para ajustar según aprendizajes
- Compromiso con la calidad y seguridad

---

**Fin del Documento**

*Este documento es vivo y se actualizará conforme el proyecto evolucione. Última actualización: 27 de Diciembre de 2026.*
