A continuación, presento los **Roadmaps Exhaustivamente Detallados** para cada proyecto por separado. Cada roadmap define el alcance, las funcionalidades nativas, las interacciones cross-chain, el estado actual y fases con criterios de aceptación estrictos. 

---

# 🌌 ROADMAP 1: AEGIS COSMOS (CosmWasm / Cosmos SDK)

## 🎯 Alcance y Definición de Funcionalidades
**Propósito**: Capa de ejecución de RWA, verificación criptográfica ZK, gobernanza DAO y privacidad de datos (PII) en el ecosistema Cosmos/Secret Network.

### 🔹 Funciones NATIVAS del Proyecto (Cosmos)
1. **aegis-rwa (CW20)**: Emisión, transferencia y quema de tokens RWA con metadatos y roles de admin/compliance.
2. **aegis-zk-verifier**: Verificación local de pruebas Groth16 (BN254) para KYC, edad, jurisdicción y sanciones.
3. **aegis-governance**: Sistema de propuestas, votación ponderada por snapshots, quórum, timelock y veto.
4. **identity-registry & credential-issuer**: Registro descentralizado de DIDs y emisión/revocación de Credenciales Verificables (W3C VC).
5. **merkle-anchor & aegis-nullifier**: Gestión de raíces de Merkle para pruebas de inclusión y prevención de doble gasto (replay attacks).
6. **aegis-pii-vault**: Almacenamiento y políticas de desencriptación de datos sensibles (diseñado para migrar a Secret Network).

### 🔹 Funciones de INTERACCIÓN con `aegis-rwa` (Solana)
1. **Recepción IBC (UpdateRoot)**: Recibir paquetes IBC desde Solana con nuevas raíces de Merkle de identidades aprobadas para actualizar el `merkle-anchor` local.
2. **Solicitud IBC (ComplianceQuery)**: Enviar paquetes IBC a Solana para consultar el estado OFAC/sanciones en tiempo real si el oráculo local de Cosmos está desactualizado.
3. **Sincronización de Estado**: Rollback atómico de paquetes IBC en caso de timeout para mantener la consistencia del estado de identidad entre cadenas.

---

## 📊 Estado Actual
- **Fortalezas**: Documentación arquitectónica sólida (8 ADRs), estructura de carpetas clara, compilación exitosa de módulos base (identity, credential, merkle) con tests unitarios pasando.
- **Debilidades Críticas**: 
  - Uso de aritmética de punto flotante (`f64`) en `aegis-governance` (riesgo de no determinismo).
  - Conversión insegura de bytes a campo Fr en `aegis-zk-verifier` (`new_unchecked`).
  - Falta de snapshot de balances en gobernanza (vulnerable a flash loans).
  - `aegis-pii-vault` es un placeholder sin verificación real de atestación TEE.

---

## 🗺️ Fases del Roadmap (8 Semanas)

### **Fase 1: Correcciones Críticas de Seguridad y Lógica (Semanas 1-2)**
**Objetivo**: Eliminar vulnerabilidades matemáticas y de lógica que comprometen la integridad del protocolo.
- **Tareas Nativas**:
  1. Reemplazar toda la lógica de `f64` en `check_proposal_status` por aritmética entera: `yes_votes * 100 >= total_votes * threshold_percent`.
  2. Corregir `bytes_to_fr` en `aegis-zk-verifier` para usar `Fr::from_be_bytes_mod_order` o validar explícitamente el límite del campo BN254.
  3. Implementar un mecanismo de `Snapshot` en `aegis-governance` que congele los `MEMBER_WEIGHTS` en el bloque de creación de la propuesta.
  4. Corregir la lógica de `is_registered` en los contratos de identidad para que valide pruebas, no que compare hojas con raíces.
- **Criterios de Aceptación**:
  - [ ] `cargo clippy --workspace -- -D warnings` pasa sin errores.
  - [ ] 100% de los tests unitarios pasan, incluyendo nuevos tests de borde para aritmética entera y límites de campo Fr.
  - [ ] Auditoría estática (Slither/Cargo-audit) no reporta vulnerabilidades de alta severidad.

### **Fase 2: Hardening de Privacidad y Compliance (Semanas 3-4)**
**Objetivo**: Transformar los placeholders de privacidad y compliance en implementaciones robustas.
- **Tareas Nativas**:
  1. Migrar `aegis-pii-vault` a un contrato compatible con **SNIP-21** (Secret Network) o implementar un módulo de verificación de atestación remota (Remote Attestation) que valide firmas ECDSA del enclave antes de permitir cualquier desencriptación.
  2. Implementar la lógica real de `revoke_credential` en `credential-issuer` que actualice inmediatamente el `revocation-registry` y emita eventos indexables.
  3. Endurecer el fallback de claves en `aegis-zk-verifier`: eliminar el fallback a `default_verification_key` o requerir una firma multisig del DAO para cambiarla.
- **Criterios de Aceptación**:
  - [ ] El contrato PII Vault rechaza cualquier intento de desencriptación sin una firma de atestación válida (mockeada en tests, pero con la estructura criptográfica correcta).
  - [ ] Las credenciales revocadas fallan inmediatamente en cualquier flujo de verificación ZK posterior.

### **Fase 3: Integración y Robustez IBC (Semanas 5-6)**
**Objetivo**: Garantizar la comunicación cross-chain con `aegis-rwa` de forma atómica y segura.
- **Tareas de Interacción**:
  1. Implementar y probar `ibc_packet_receive` en `aegis-zk-verifier` / `merkle-anchor` para procesar paquetes `UpdateRoot` provenientes de Solana.
  2. Implementar `ibc_packet_ack` y `ibc_packet_timeout` con lógica de **rollback de estado** (eliminar entradas de `PENDING_VERIFICATIONS` y registrar el fallo en `VERIFICATION_RESULTS`).
  3. Definir el esquema de datos Protobuf para los paquetes IBC (ej. `MerkleRootUpdatePacket`, `ComplianceQueryPacket`).
- **Criterios de Aceptación**:
  - [ ] Tests de integración E2E usando `hermes` o `ibc-test-framework` que simulen: envío desde Solana -> recepción en Cosmos -> actualización de estado -> ACK exitoso.
  - [ ] Test de timeout que verifique que el estado pendiente se limpia correctamente sin corromper el contrato.

### **Fase 4: Preparación para Auditoría Externa y Mainnet (Semanas 7-8)**
**Objetivo**: Estabilización final, observabilidad y entrega a auditores.
- **Tareas Nativas**:
  1. Instrumentación de métricas Prometheus (ej. `zk_verification_duration`, `governance_proposal_count`, `ibc_timeout_total`).
  2. Generación de scripts de despliegue deterministas (usando `tx` o `wasmd`) con direcciones predecibles.
  3. Elaboración del dossier de auditoría (Threat Model actualizado, especificación de estados, invariantes).
- **Criterios de Aceptación**:
  - [ ] Dashboard de Grafana funcional con las métricas definidas en un entorno de testnet local.
  - [ ] Dossier de auditoría revisado y aprobado por el equipo de seguridad interno.
  - [ ] Despliegue exitoso en una testnet pública (ej. Sei, Osmosis o Secret Network) con todos los contratos interactuando.

---

# 🌞 ROADMAP 2: AEGIS RWA (Solana / Anchor)

## 🎯 Alcance y Definición de Funcionalidades
**Propósito**: Capa de liquidación y cumplimiento normativo en Solana, utilizando Token-2022, Transfer Hooks, Oráculos de precios/reservas y verificación de identidad basada en Merkle.

### 🔹 Funciones NATIVAS del Proyecto (Solana)
1. **solana-rwa (Core)**: Gestión de balances, supply, congelamiento de cuentas y roles de agentes autorizados.
2. **compliance-hook-refactor**: Transfer Hook de Token-2022 que intercepta transferencias para validar KYC, OFAC y límites.
3. **identity-verifier**: Almacenamiento y actualización de la raíz de Merkle de identidades aprobadas, y verificación de pruebas de inclusión (Merkle Proof).
4. **compliance-oracle & reserve-oracle**: Validación de listas de sanciones (OFAC) y atestación de reservas (Proof of Reserves).
5. **pyth-mock**: Integración con feeds de precios de Pyth para validación de umbrales de valor.

### 🔹 Funciones de INTERACCIÓN con `aegis_cosmos`
1. **Envío IBC (UpdateRoot)**: Un relayer monitorea el registro de identidades en Cosmos y, ante un cambio, envía un paquete IBC a Solana para actualizar el `merkle_root` en `identity-verifier`.
2. **Respuesta IBC (ComplianceQuery)**: Recibir consultas de Cosmos sobre el estado de una wallet específica y responder con un paquete ACK que contenga el resultado de la verificación OFAC local.

---

## 📊 Estado Actual
- **Fortalezas**: 4 programas compilan limpiamente (`compliance-aggregator`, `compliance-oracle`, `pyth-mock`, `reserve-oracle`). Buena estructura de eventos y logging.
- **Debilidades Críticas**: 
  - **Bloqueo de Compilación (50%)**: Errores E0283 (`spl-token-2022`) y E0432 (`anchor-lang`) con Rust nightly.
  - **Placeholders Peligrosos**: `compliance-hook-refactor` tiene `let is_valid = true;` para OFAC y solo verifica `data_len() > 0` para KYC.
  - **Lógica Rota**: `is_registered` en `identity-verifier` compara la wallet directamente con la raíz de Merkle, lo cual es matemáticamente incorrecto.

---

## 🗺️ Fases del Roadmap (8 Semanas)

### **Fase 1: Estabilización del Build y Toolchain (Semanas 1-2)**
**Objetivo**: Lograr que el 100% del workspace de Rust compile sin errores ni warnings críticos.
- **Tareas Nativas**:
  1. Revertir el uso de `rustc nightly-2026-12-26`. Volver a una versión estable soportada por Solana (ej. `1.81.0` o la recomendada por la documentación actual de Solana/Anchor).
  2. Actualizar o hacer pinning de versiones en `Cargo.toml`: usar una versión estable de `anchor-lang` (ej. `0.30.1` o migrar a `1.0.0-rc` si el ecosistema lo permite) y `spl-token-2022` compatible.
  3. Eliminar los stubs de `main.rs` innecesarios y resolver los conflictos de namespaces (E0432) y traits (E0283).
- **Criterios de Aceptación**:
  - [ ] `cargo build --workspace --release` ejecuta exitosamente para los 8 programas.
  - [ ] `cargo clippy --workspace -- -D warnings` pasa sin errores.
  - [ ] El CI/CD de GitHub Actions ejecuta el build en verde.

### **Fase 2: Eliminación de Placeholders y Corrección de Lógica (Semanas 3-4)**
**Objetivo**: Reemplazar la lógica simulada por validaciones criptográficas y de estado reales.
- **Tareas Nativas**:
  1. **Corregir `identity-verifier`**: Reescribir `is_registered` y `verify_proof` para que acepten un `Vec<[u8; 32]>` (la prueba), la `leaf` (wallet) y el `index`, reconstruyendo la raíz y comparándola con la almacenada.
  2. **Endurecer `compliance-hook-refactor`**: 
     - Eliminar `let is_valid = true;`. Implementar una llamada CPI real a `compliance-oracle` para verificar la wallet contra la lista de sanciones.
     - Reemplazar la validación `data_len() > 0` por una validación de que la cuenta de identidad pertenece al programa `identity-verifier` Y contiene un flag de `is_verified == true` en su estado deserializado.
  3. Implementar checks de límites de transferencia (transfer limits) configurables por token en el hook.
- **Criterios de Aceptación**:
  - [ ] Tests unitarios que demuestren que una transferencia es rechazada si la wallet está en la lista OFAC (mockeada).
  - [ ] Tests unitarios que demuestren que una prueba de Merkle inválida o para una wallet no registrada bloquea la transferencia.
  - [ ] Cero variables o flags hardcodeados a `true` en flujos de validación.

### **Fase 3: Integración Token-2022 y Oráculos (Semanas 5-6)**
**Objetivo**: Vincular los programas de compliance con el token real y los feeds de datos externos.
- **Tareas Nativas**:
  1. Configurar la extensión `TransferHook` en el programa `solana-rwa` para que apunte correctamente a la dirección del programa `compliance-hook-refactor`.
  2. Implementar la lectura de datos de Pyth en `compliance-aggregator` para validar que el valor de la transferencia no exceda los umbrales permitidos sin una verificación de nivel superior.
  3. Implementar la lógica de `reserve-oracle` para que valide que el supply total del token no exceda las reservas atestadas.
- **Criterios de Aceptación**:
  - [ ] Test de integración en `solana-rwa` que emita un token, configure el hook, y realice una transferencia exitosa y una fallida (por monto o por identidad).
  - [ ] Los programas de oráculo devuelven errores claros si los datos de Pyth o las reservas están desactualizados (stale data check).

### **Fase 4: Integración IBC y Auditoría Externa (Semanas 7-8)**
**Objetivo**: Conectar con Cosmos y preparar el código para una auditoría de seguridad profesional.
- **Tareas de Interacción**:
  1. Implementar un relayer (o usar Wormhole/IBC bridge compatible con Solana) que escuche eventos `MerkleRootUpdated` en Cosmos y envíe una transacción a Solana llamando a `identity-verifier::update_root`.
  2. Implementar el manejo de paquetes IBC entrantes en Solana (si se usa un puente IBC nativo) para actualizar el estado de identidad de forma trust-minimized.
  3. Generar el informe de cobertura de tests (`cargo tarpaulin` o similar) y documentar todas las invariantes de los programas Anchor.
- **Criterios de Aceptación**:
  - [ ] Demostración E2E: Se registra una identidad en Cosmos -> El relayer actualiza la raíz en Solana -> Un usuario con esa identidad puede transferir tokens RWA en Solana.
  - [ ] Cobertura de tests superior al 85% en todos los programas críticos (`compliance-hook`, `identity-verifier`, `solana-rwa`).
  - [ ] Dossier de auditoría entregado, incluyendo el árbol de decisiones de seguridad y los vectores de ataque mitigados.

---

# 🔗 MATRIZ DE INTERACCIÓN CROSS-CHAIN (Resumen)

| Dirección | Trigger / Evento | Protocolo / Mecanismo | Datos Transmitidos | Acción en el Proyecto Destino |
| :--- | :--- | :--- | :--- | :--- |
| **Cosmos ➔ Solana** | Nueva identidad registrada o revocada en `identity-registry` / `merkle-anchor`. | IBC (v3) o Puente de Mensajería (ej. Wormhole). | `new_root` ([u8; 32]), `timestamp`, firma del relayer autorizado. | `identity-verifier::update_root`: Valida la firma del relayer, verifica el intervalo de tiempo mínimo y actualiza la raíz de Merkle en Solana. |
| **Solana ➔ Cosmos** | Consulta de estado de compliance (ej. "¿Está esta wallet sancionada?") desde un contrato Cosmos. | IBC Packet (Query/Response). | `wallet_address` ([u8; 32]), `query_id`. | `compliance-oracle` procesa la consulta localmente y envía un `ibc_packet_ack` con el resultado (`is_sanctioned: bool`). |
| **Solana ➔ Cosmos** | Fallo de timeout en una consulta de compliance. | IBC Timeout Handler. | `query_id`, `reason`. | `aegis-zk-verifier` en Cosmos elimina la entrada de `PENDING_VERIFICATIONS` y registra el fallo, permitiendo reintentos o fallback a reglas locales. |

---

### 📌 Notas Finales para la Ejecución
1. **Prioridad Absoluta**: La **Fase 1 de ambos proyectos** es bloqueante. No tiene sentido avanzar en la integración IBC (Fase 3/4) si el hook de Solana acepta transferencias de wallets sancionadas (placeholder) o si la gobernanza de Cosmos puede ser manipulada por aritmética `f64`.
2. **Gestión de Dependencias**: En `aegis-rwa`, la decisión de usar Rust Nightly fue un error arquitectónico que causó los bloqueos actuales. Se debe establecer una política estricta de usar solo versiones **Stable** de Rust aprobadas por el ecosistema Solana/Anchor.
3. **Verificación Independiente**: Se recomienda encarecidamente que, tras completar la Fase 4, se contrate una auditoría externa (ej. OtterSec para Solana, Oak Security para Cosmos) antes de cualquier despliegue en Mainnet, dada la naturaleza financiera y regulatoria (RWA/KYC) de estos contratos.
