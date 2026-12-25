# Circuito AEGIS ZK - Verificación de Credenciales

## Descripción

Este circuito Noir implementa un sistema de verificación de credenciales AML/KYC usando pruebas de conocimiento cero (ZK-SNARKs). Permite verificar que una credencial es válida sin revelar información personal sensible (PII).

## Estructura del Circuito

```
circuits/aegis-zk/
├── Nargo.toml           # Configuración del proyecto Noir
├── src/
│   └── main.nr          # Implementación principal del circuito
└── tests/
    └── aegis_zk_tests.nr # Tests unitarios
```

## Componentes del Circuito

### `AegisCredential`
Estructura que contiene todos los inputs del circuito:
- **`document_hash`** ([u8; 32]): Hash del documento de identidad (input público)
- **`verification_timestamp`** (u64): Timestamp de verificación (input público)
- **`algorithm_version`** (u8): Versión del algoritmo de verificación (input público)
- **`encrypted_pii`** (Field): PII encriptado (input secreto - no revelado)
- **`issuer_signature`** ([u8; 64]): Firma Ed25519 del emisor (input secreto)

### `PublicInputs`
Outputs públicos del circuito (revelados en el proof):
- **`nullifier_hash`** ([u8; 32]): Hash único para prevenir replay attacks
- **`document_hash`** ([u8; 32]): Hash del documento verificado
- **`verification_timestamp`** (u64): Timestamp de verificación
- **`algorithm_version`** (u8): Versión del algoritmo usado

## Flujo de Verificación

```
1. Usuario ingresa credenciales (PII + firma)
2. Circuito Noir genera proof Groth16
3. Proof se envía a contract aegis-zk-verifier
4. Contract verifica proof on-chain
5. Resultado: credencial válida sin revelar PII
```

## Validaciones del Circuito

1. **Verificación de Algoritmo**: `algorithm_version <= 3`
2. **Verificación de Firma Ed25519**: Firma válida sobre (documento + timestamp)
3. **Generación de Nullifier**: Hash único de PII para prevenir replay attacks
4. **Validación de Timestamp**: No futuro (≤ max_timestamp)
5. **Integridad de Documento**: `document_hash` no vacío

## Uso

### Verificar que el circuito compile
```bash
cd circuits/aegis-zk
nargo check
```

### Ejecutar tests unitarios
```bash
nargo test
```

### Generar proof
```bash
nargo prove
```

### Verificar proof localmente
```bash
nargo verify
```

### Generar artifacts para deployment
```bash
nargo compile
# Output: target/prove_aegis_zk/
#   ├── prove_aegis_zk.r1cs    # Circuit constraint system
#   ├── prove_aegis_zk.pv      # Public variables
#   └── prove_aegis_zk.json    # ABI/WASM artifact
```

## Tipos de Pruebas Soportadas

| Versión | Algoritmo | Curve | Descripción |
|---------|-----------|-------|-------------|
| 0 | Groth16 | Bn254 | Versión inicial |
| 1 | Groth16 | Bn254 | Optimizado |
| 2 | Groth16 | Bn254 | con más validaciones |
| 3 | Groth16 | Bn254 | Versión actual |

## Integración con Contract CosmWasm

El circuito está diseñado para integrarse con `aegis-zk-verifier` contract:

```typescript
// Frontend genera proof
const proof = await ZKProver.groth16({
  publicInputs: [...],
  privateInputs: [...]
});

// Contract verifica proof
const tx = await contract.executeVerifyProof({
  proof: toBase64(proof),
  inputs: publicInputs.map(toBase64),
  algorithm_version: "v1.0.0"
});
```

## Seguridad

### Nullifier Replay Prevention
El circuito genera un `nullifier_hash` derivado del PII encriptado:
- Cada usuario único tiene un nullifier único
- El contract `aegis-zk-verifier` almacena nullifiers verificados
- Intentos de reutilización son rechazados on-chain

### PII Protection
- PII nunca se revela on-chain
- Solo el hash del PII (nullifier) es público
- El proof Groth16 demuestra conocimiento sin revelar

### Verificación de Firma
- Firma Ed25519 verificada dentro del circuito
- Asegura que la credencial fue emitida por authority confiable
- Firma no se revela, solo se verifica

## Tests

Ejecutar tests:
```bash
nargo test
```

Tests cubiertos:
- ✓ Credencial válida
- ✗ Algoritmo inválido
- ✗ Hash de documento vacío
- ✗ Timestamp futuro
- ✓ Nullifiers únicos
- ✓ Nullifiers determinísticos
- ✓ Versión de algoritmo 0
- ✓ Versión de algoritmo 3
- ✓ Timestamp mínimo
- ✗ Firma inválida

## Dependencias

- Noir v0.29+
- arkworks (para ark_groth16 en contract)
- BN254 curve

## Contribuciones

Para agregar nuevas validaciones al circuito:
1. Modificar `src/main.nr`
2. Agregar tests en `tests/aegis_zk_tests.nr`
3. Ejecutar `nargo check` y `nargo test`
4. Generar nuevos artifacts si hay cambios en circuito

## Licencia

MIT License
