# 🏛️ AEGIS-SOLANA - Multi-Token RWA Token Platform

**Plataforma completa de tokenización de Activos del Mundo Real (RWA) sobre Solana con cumplimiento regulatorio integrado y soporte multi-token.**

Construida con **Anchor Framework** (Rust) para los smart contracts y **Next.js** para la interfaz web. Permite crear, gestionar y transferir múltiples tokens de seguridad desde una misma wallet con controles KYC/AML, restricciones de transferencia y módulos de cumplimiento extensibles.

---

## ✨ Novedades Multi-Token

**Cada wallet puede ahora crear y gestionar múltiples tokens diferenciados por `token_id`:**

- **Seeds PDA**: `[b"token", owner, token_id]` - permite un TokenState PDA único por combinación wallet+token_id
- **token_id**: Identificador de 16 bytes (alfanumérico, guiones y underscores) que diferencia tokens del mismo owner
- **Gestión**: La página `/manage` incluye un selector para cambiar entre tokens del wallet conectado
- **Compatibilidad**: Todos los balances, agentes y estados de congelación se derivan dinámicamente del TokenState seleccionado

---

## 🎯 Módulos Implementados

### 7 Smart Contracts Coordinados

| Programa | Descripción | Program ID (Localnet) |
|----------|-------------|----------------------|
| **solana-rwa** | Programa principal de tokenización con gestión de balances, supply, agentes y congelación | `2XuB3ngjvJkMTxB82eM9NszBUGNovjuJUs4mzdez7EEX` |
| **identity-registry** | Registro on-chain de identidades verificadas | `5SeHm9i7CcgHqF9UBYBtGbzqf3F3FWFETQF8AxfU2Rce` |
| **compliance-aggregator** | Agregador modular de reglas de cumplimiento | `7cURjJvyf3oe6JsuVxS9EiVHKNauiFj7Gao3THzZSnpb` |
| **credential-issuer** | Emisor de credenciales digitales | `CredIss9...` |
| **aml-screening** | Screening AML contra watchlists globales | `AmlScr33...` |
| **credential-store** | Almacenamiento de hashes de credenciales | `CredStr9...` |
| **revocation-registry** | Registro estructurado de revocaciones | `Revoke9...` |

---

## 📦 Módulos Detallados

### 1. solana-rwa (Token Program)

Gestiona el ciclo de vida completo de tokens RWA con arquitectura basada en **PDAs**.

| Instrucción | Permisos | Descripción |
|-------------|----------|-------------|
| `initialize(name, symbol, decimals, token_id)` | Owner | Crea TokenState PDA con seeds `[b"token", owner, token_id]` |
| `mint(to, amount)` | Agent autorizado | Emite nuevos tokens hasta MAX_SUPPLY |
| `burn(from, amount)` | Agent autorizado | Destruye tokens permanentemente |
| `transfer(from, to, amount)` | Sender | Transfiere tokens entre balances PDAs |
| `freeze_account(account)` | Freeze authority | Congela cuenta (bloquea transferencias) |
| `unfreeze_account(account)` | Freeze authority | Descongela cuenta previamente congelada |
| `add_agent(agent)` | Owner | Agrega agente autorizado |
| `remove_agent()` | Agent (self) | Permite renuncia de agente |
| `transfer_owner(new_owner)` | Owner | Transfiere propiedad del token |
| `transfer_freeze_authority(new_authority)` | Freeze authority | Transfiere autoridad de congelación |

**Modelo de datos:**
- **TokenState** (PDA `[b"token", owner, token_id]`): owner, freeze_authority, name, symbol, token_id, total_supply
- **BalanceEntry** (PDA `[b"balance", token, wallet]`): Balance individual
- **FrozenEntry** (PDA `[b"frozen", token, wallet]`): Estado de congelación
- **AgentEntry** (PDA `[b"agent", token, agent]`): Registro de agente

---

### 2. identity-registry (KYC Registry)

Registro on-chain que asocia direcciones wallet con identidades verificadas.

| Instrucción | Permisos | Descripción |
|-------------|----------|-------------|
| `initialize()` | Payer | Crea RegistryState PDA con owner como admin |
| `register_identity(wallet, identity)` | Wallet owner | Registra identidad Pubkey-Pubkey |
| `register_identity_with_data(wallet, name, symbol, identity_data, metadata_uri)` | Wallet owner | Registra con datos completos de perfil |
| `update_identity(...)` | Owner/Admin | Actualiza datos de perfil |
| `remove_identity()` | Owner | Cierra IdentityAccount PDA |

**Modelo de datos:**
- **IdentityRegistryState** (PDA `[b"registry"]`): Estado global con owner
- **IdentityAccount** (PDA `[b"identity", registry, owner]`): Perfil con name, symbol, identity_data, metadata_uri

---

### 3. compliance-aggregator (Compliance Engine)

Motor modular que asocia múltiples módulos de validación a cada token.

| Instrucción | Permisos | Descripción |
|-------------|----------|-------------|
| `initialize()` | Payer | Crea AggregatorState PDA |
| `add_module(token, module)` | Owner | Crea TokenComplianceAccount con primer módulo |
| `add_module_to_existing(module)` | Owner | Agrega módulo a TokenComplianceAccount existente |
| `remove_module(module)` | Owner | Elimina módulo del listado |
| `can_transfer(token, sender, recipient, amount)` | Público | Evalúa compliance contra todos módulos activos |

**Modelo de datos:**
- **AggregatorState** (PDA `[b"aggregator"]`): Estado global con owner
- **TokenComplianceAccount** (PDA `[b"compliance", aggregator, token]`): Array de hasta 10 módulos

---

### 4. credential-issuer (Credential Management)

Emisor de credenciales digitales con verificación criptográfica.

| Instrucción | Permisos | Descripción |
|-------------|----------|-------------|
| `initialize_config()` | Admin | Configura parámetros del emisor |
| `issue_credential(user_did, credential_type, metadata)` | Admin | Emite nueva credencial (KYC/AML/both) |
| `verify_credential(hash, signature)` | Público | Verifica firma criptográfica |
| `revoke_credential(credential_id, reason)` | Admin | Revoca credencial con motivo |

**Modelo de datos:**
- **CredentialIssuerState** (PDA `[b"credential_issuer"]`): Config del emisor
- **Credential** (PDA `[b"credential", issuer, hash]`): user_did, type, status, expiry

---

### 5. aml-screening (Watchlist Management)

Screening contra watchlists globales con evaluación de riesgo.

| Instrucción | Permisos | Descripción |
|-------------|----------|-------------|
| `initialize_watchlist()` | Admin | Inicializa watchlist global |
| `check_aml(address)` | Público | Retorna RiskLevel del address |
| `add_address(address, source, risk_level, reason)` | Admin | Añade address a watchlist |
| `remove_address(address)` | Admin | Elimina address de watchlist |
| `add_bulk_addresses(entries[])` | Admin | Bulk update (performance) |

**Modelo de datos:**
- **AmlWatchlist** (PDA `[b"watchlist"]`): State global con BTreeMap<Address, WatchlistEntry>
- **WatchlistEntry**: address, source (OFAC/UN/EU/HLC/Custom), risk_level (Low/Medium/High/Critical), reason

---

### 6. credential-store (Hash Storage)

Almacenamiento eficiente de hashes de credenciales.

| Instrucción | Permisos | Descripción |
|-------------|----------|-------------|
| `add_credential(hash, credential_id, credential_type, issuer)` | Admin | Añade entrada de credencial |
| `get_by_hash(hash)` | Público | Lookup por hash |
| `get_by_id(credential_id)` | Público | Lookup por credential_id |
| `get_credentials_by_wallet(wallet)` | Público | Todas credenciales de wallet |
| `add_bulk_credentials(entries[])` | Admin | Bulk import (performance) |

**Modelo de datos:**
- **CredentialStoreState** (PDA `[b"credential_store"]`): State con count
- **CredentialEntry**: hash, credential_id, credential_type, issued_at, issuer
- **BTreeMap**: hash→entry e id→hash para lookup bidireccional eficiente

---

### 7. revocation-registry (Revocation Tracking)

Registro estructurado de revocaciones con workflows complejos.

| Instrucción | Permisos | Descripción |
|-------------|----------|-------------|
| `initialize_registry()` | Admin | Inicializa el registry |
| `revoke_credential(credential_id, reason, revoked_by, notes)` | Admin | Marca credential como revocada |
| `lift_revocation(credential_id, lifted_by, notes)` | Admin | Levanta revocación (inocencia) |
| `start_review(credential_id, reviewer, notes)` | Admin | Inicia UnderReview workflow |
| `get_status(credential_id)` | Público | Retorna Active/UnderReview/Lifted |
| `get_statistics()` | Público | Conteo por reason/status |

**Modelo de datos:**
- **RevocationRegistry** (PDA `[b"revocation_registry"]`): State global con count
- **RevocationEntry**: credential_id, revocation_reason (12 tipos), status (Active/UnderReview/Lifted), created_at, expires_at, grace_period, notes

---

## 🚀 Inicio Rápido

### Prerrequisitos

| Software | Versión | Comando de Instalación |
|----------|---------|----------------------|
| **Rust** | latest | `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \| sh` |
| **Solana CLI** | v1.18+ | `sh -c "$(curl -sSfL https://release.solana.com/v1.18.18/install)"` |
| **Anchor CLI** | 0.30.x | `cargo install --git https://github.com/coral-xyz/anchor avm --locked` |
| **Node.js** | 18+ | `nvm install 18` |
| **PNPM** | >= 8 | `npm install -g pnpm` |

### Instalación Rápida

```bash
# 1. Clonar repositorio
git clone https://github.com/87maxi/rwa.git
cd AEGIS-Solana/contracts/solana

# 2. Compilar smart contracts
anchor build

# 3. Desplegar en localnet
anchor deploy

# 4. Iniciar validador local (terminal separada)
solana-test-validator --reset

# 5. Iniciar frontend
cd ../../web
pnpm install
pnpm dev
```

Abre [http://localhost:3000](http://localhost:3000) en tu navegador.

---

## 📖 Guía de Uso

### Desplegar un Token

1. Conecta tu wallet con el botón **"Connect Wallet"**
2. Navega a **Deploy** page
3. Completa:
   - **Token Name**: Nombre (máx. 32 caracteres)
   - **Symbol**: Símbolo (máx. 8 caracteres)
   - **Decimals**: Precisión (0-18, típico: 9)
   - **Token ID**: Identificador único (máx. 16 caracteres, alfanumérico/guiones/underscores)
4. Haz clic en **"Deploy Token"**
5. Confirma transacción en wallet
6. Espera confirmación (~10-30 segundos)

> **Nota Multi-Token**: Puedes crear múltiples tokens desde misma wallet usando diferentes `token_id`. Cada token tiene su propio TokenState PDA, balances, agentes y estados de congelación independientes.

### Gestión Multi-Token

La página **/manage** incluye:
- **Selector de tokens**: Cambia entre tokens del wallet conectado
- **Dashboard por token**: Balances, agentes, frozen accounts
- **Operaciones independientes**: Mint, burn, freeze/unfreeze por token

### Gestión de Compliance

| Acción | Permisos | Descripción |
|--------|----------|-------------|
| **Initialize Compliance** | Payer | Crear AggregatorState PDA |
| **Add Module** | Owner | Asociar módulo de compliance a token |
| **Check Transfer** | Público | Validar si transferencia permitida |
| **Get Modules** | Público | Listar módulos activos para token |

### Onboarding de Usuario

1. Navega a **Onboarding** page
2. Sube documentos PII (pasaporte, domicilio)
3. El sistema:
   - ✅ Verifica AML contra watchlists
   - ✅ Emite credencial con credential-issuer
   - ✅ Registra hash en credential-store
   - ✅ Inicializa en revocation-registry

---

## 🔒 Seguridad

### Control de Acceso Basado en Roles

| Rol | Permisos | Instrucciones |
|-----|----------|---------------|
| **Owner** | Administración completa | initialize, add_agent, transfer_owner |
| **Freeze Authority** | Control de congelación | freeze_account, unfreeze_account |
| **Agent** | Operaciones de supply | mint, burn |
| **Holder** | Transferencias | transfer (si no está frozen) |
| **Admin (Modules)** | Gestión módulos | credential-issuer, aml-screening, etc. |
| **Público** | Lectura | get_supply_info, check_aml |

### Protecciones On-Chain

- ✅ **PDA multi-token**: seeds `[b"token", owner, token_id]` para aislamiento
- ✅ **Seeds dinámicas**: PDAs derivadas desde TokenState
- ✅ **Validación de signers**: Cada instrucción verifica rol
- ✅ **Protección overflow**: `checked_add`/`checked_sub` con límites
- ✅ **Prevención duplicados**: Validación de agentes/identidades
- ✅ **Validación strings**: Límites de longitud en todos campos

### Multi-Layer Compliance

```rust
can_transfer() {
    Layer 1: Basic validation (sender ≠ 0, amount > 0)
    Layer 2: KYC verification (identity-registry)
    Layer 3: AML screening (risk assessment)
    Layer 4: Credential validation (credential-store)
    Layer 5: Revocation check (revocation-registry)
    Layer 6: Balance check
    Layer 7: Module-specific checks
    All layers must pass → Transfer allowed
}
```

---

## 🧪 Testing

```bash
cd contracts/solana

# Tests unitarios Rust
cargo test --lib

# Tests por programa
cargo test --lib -p solana-rwa           # 28 tests
cargo test --lib -p identity-registry     # 18 tests
cargo test --lib -p compliance-aggregator # 16 tests
cargo test --lib -p credential-issuer     # 8 tests
cargo test --lib -p aml-screening         # 5 tests
cargo test --lib -p credential-store      # 5 tests
cargo test --lib -p revocation-registry   # 5 tests

# Tests integración TypeScript
anchor test

# Frontend
cd ../../web
pnpm run lint
pnpm run build
```

---

## 📚 Documentación

| Documento | Descripción |
|-----------|-------------|
| [ARQUITECTURA.md](docs/ARQUITECTURA.md) | Arquitectura técnica con diagramas UML |
| [DESPLIEGUE.md](docs/DESPLIEGUE.md) | Guía de despliegue paso a paso |
| [SURFPOOL_TXTX.md](docs/SURFPOOL_TXTX.md) | Guía Surfpool/txtx para IaC |
| [USUARIO_GUIDE.md](docs/USUARIO_GUIDE.md) | Guía de usuario para /manage |
| [AEGIS_SOLANA.md](AEGIS_SOLANA.md) | Análisis integración módulos AEGIS |
| [API.md](docs/API.md) | API reference |
| [SECURITY.md](docs/SECURITY.md) | Análisis de seguridad |
| [COMPLIANCE_FLOW.md](docs/COMPLIANCE_FLOW.md) | Flujo KYC/AML |

---

## 🛠️ Stack Tecnológico

### Smart Contracts

| Componente | Tecnología |
|------------|------------|
| Language | Rust |
| Framework | Anchor 0.32.1 |
| Testing | Cargo test + Mocha/Chai |
| Deployment | Surfpool + txtx |

### Frontend

| Componente | Tecnología |
|------------|------------|
| Framework | Next.js 14 (App Router) |
| Language | TypeScript 5.x |
| UI | React 19 |
| Styling | TailwindCSS v4 |
| Wallets | @solana/wallet-adapter |
| Blockchain | @solana/web3.js |

---

## 📊 Estadísticas

| Métrica | Valor |
|---------|-------|
| **Smart Contracts** | 7 programas Anchor |
| **Tests Unitarios (Rust)** | 75+ tests |
| **Tests Integración (TS)** | 1500+ líneas |
| **Tests Seguridad** | SC-001 a SC-042 (42 casos) |
| **Páginas Frontend** | 5 páginas |
| **Wallets Soportados** | 5+ wallets |
| **Costo Promedio** | < $0.01/transacción |

---

## 📄 Licencia

MIT

---

## 🤝 Contribución

Para uso en producción:

1. ✅ Realiza auditoría de seguridad profesional
2. ✅ Asegura cumplimiento legal con regulaciones locales
3. ✅ Implementa gestión segura de claves (HSM, multi-sig)
4. ✅ Añade soporte multi-firma para operaciones críticas
5. ✅ Configura monitoreo y alertas en tiempo real

### Guía de Contribución

1. Fork del repositorio
2. Crear rama feature (`git checkout -b feature/nueva-funcionalidad`)
3. Commit con conventional commits
4. Push y Pull Request

---

**AEGIS-SOLANA** - Multi-Token RWA Token Platform with Comprehensive KYC/AML Compliance  
*Versión: 1.0.0 | Fecha: 2024-12-23*
