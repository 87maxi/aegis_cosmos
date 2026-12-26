# ADR-002: Merkle Trees sobre ZK para Sincronización Cross-Chain

## State

**Status:** Accepted  
**Date:** 2026-12-27  
**Authors:** AEGIS Architecture Team

---

## Context

Para sincronizar el estado de identidades entre Cosmos y otras chains (Solana, EVM), necesitamos un mecanismo que permita:

1. **Pruebas de inclusión verificables**: Cualquier chain puede verificar que una identidad está en el estado de Cosmos
2. **Sin oráculos de confianza**: La verificación debe ser cryptográficamente segura
3. **Efficient**: Las pruebas deben ser pequeñas y verificables rápidamente
4. **Privacidad**: Revelar solo lo necesario (sí/no está verificada)

### Alternativas Consideradas

#### Opción A: Oráculos Centralizados
- Relayer confiable lee estado de Cosmos y publica en otra chain
- **Problema**: Introduce un punto único de confianza

#### Opción B: IBC Directo
- Usar IBC para sincronizar estado completo
- **Problema**: Costoso, complexo, requiere relayer permanente

#### Opción C: ZK Proofs (Zero-Knowledge)
- Generar proof Groth16 de inclusión en Merkle Tree
- **Ventaja**: Sin confianza, prueba pequeña (~288 bytes), verifica en < 5ms
- **Desventaja**: Complejidad de implementación

#### Opción D: Merkle Proofs Simples
- Publicar camino Merkle (siblings) en otra chain
- **Ventaja**: Simple, sin ZK overhead
- **Desventaja**: Proof más grande (O(log n)), verifica en O(log n) operations

---

## Decision

**Se adopta Merkle Trees con verificación via Merkle Proofs simples para sincronización cross-chain.**

### Justificación

1. **Balance Optimo Complejidad-Eficiencia**
   - Para N = 10,000 identidades: proof size ≈ 4KB (128 siblings × 32 bytes)
   - Verificación: 128 hash operations (SHA256)
   - Total gas en EVM: ~50,000 gas (aceptable)
   - Total gas en Solana: ~10,000 units (aceptable)

2. **Simplicidad de Implementación**
   - No requiere circuitos ZK complejos
   - Verificación en cualquier chain (cosmwasm_std, Solana program, EVM smart contract)
   - Fácil de auditar

3. **Generación Eficiente Off-Chain**
   - Merkle root se genera on-chain cada N blocks
   - Relayer off-chain genera proofs y los entrega a consumers
   - Costo marginal bajo por proof generado

4. **Compatibilidad con ZK Future**
   - Merkle Tree estructura base para futuros ZK circuits
   - Si performance se vuelve crítica, migrar a Groth16 proofs
   - Backward compatible

### Algoritmo Implementado

```rust
// Contratos: aegis-merkle-anchor
struct MerkleRoot {
    root: [u8; 32],        // SHA256 hash
    height: u32,           // Tree height
    leaf_count: u64,       // Number of identities
    algorithm: String,     // "SHA256"
}

struct MerkleProof {
    leaf: [u8; 32],        // Hash de la identidad
    siblings: Vec<[u8; 32]>, // Camino a la root
    index: u64,            // Índice de la hoja
}

// Verificación:
fn verify_proof(proof: MerkleProof, root: [u8; 32]) -> bool {
    let mut current = proof.leaf;
    for (i, sibling) in proof.siblings.iter().enumerate() {
        let index_bit = (proof.index >> i) & 1;
        current = if index_bit == 0 {
            hash_pair(current, *sibling)
        } else {
            hash_pair(*sibling, current)
        };
    }
    current == root
}
```

### Estructura de Datos

```rust
// Cada identidad como leaf
struct IdentityLeaf {
    wallet: Addr,
    did: String,
    verification_level: u8,
    metadata_hash: [u8; 32],
}

// Hash de leaf para tree
fn leaf_hash(leaf: &IdentityLeaf) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(&binary_serialize(leaf));
    hasher.finalize().into()
}
```

---

## Consequences

### Positives

- **Verificación Trustless**: Cualquier consumer verifica mathemáticamente
- **Bajo Costo**: Proof size y gas aceptables para mayoría de chains
- **Simple**: Sin complex ZK circuitry required
- **Flexible**: Soporta futuros upgrades a ZK si needed

### Negatives

- **Proof Size**: ~4KB para 10k leaves vs ~300 bytes para Groth16
- **Verificación Cost**: O(log n) hash operations vs O(1) para ZK
- **Relayer Dependency**: Necesidad de relayer para entregar proofs

### Future Considerations

1. **Migración a ZK**: Si proof size se vuelve crítico:
   - Usar `ark-groth16` para generar proofs de inclusión
   - Contract `aegis-zk-verifier` ya soporta Groth16
   - Backward compatible con Merkle proofs

2. **Batch Proofs**: Si muchos consumers queries:
   - Generar批量 proofs una vez y distribuir
   - Optimizar tree height para balance depth vs width

3. **Verificación On-Chain**: Para high-security scenarios:
   - Contract relayer genera proofs automáticamente cada N blocks
   - Publica proofs on-chain para queries directas

---

## References

- [Merkle Tree Implementation](https://en.wikipedia.org/wiki/Merkle_tree)
- [CosmWasm Crypto Utilities](https://docs.rs/cosmwasm-crypto/)
- [EVM Merkle Proof Verifier](https://github.com/OpenZeppelin/openzeppelin-contracts/blob/master/contracts/utils/cryptography/MerkleProof.sol)
- [Solana Merkle Tree Program](https://github.com/metaplex-foundation/metaplex-program-library/tree/master/token-metadata/cpi/merkle-tree)

---

## Appendix: Performance Comparison

| Parameter | Merkle Proof | Groth16 ZK Proof |
|-----------|--------------|------------------|
| Proof Size | ~4KB (10k leaves) | ~288 bytes |
| Verification Time | ~1-5ms (128 hashes) | ~0.5-2ms |
| Gas (EVM) | ~50,000 gas | ~200,000 gas |
| Setup Time | Instant | ~10-60 seconds |
| Generator | Simple script | ZK circuit + trusted setup |
| Trust Assumption | None | Trusted setup (TS) |
| Complexity | Bajo | Alto |

**Decision Rationale**: Para N < 100k, Merkle proofs ofrecen mejor balance. Migrar a ZK si N > 100k o proof size se vuelve crítico.
