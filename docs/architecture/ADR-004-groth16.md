# ADR-004: Groth16 sobre BN254 para Zero-Knowledge Proofs

## State

**Status:** Accepted  
**Date:** 2026-12-27  
**Authors:** AEGIS Architecture Team

---

## Context

El sistema AEGIS necesita pruebas de conocimiento cero (ZK proofs) para:

1. **Verificar cumplimiento sin revelar PII**: Probar que un usuario está verificado sin exponer sus datos
2. **Verificar inclusión en Merkle Tree**: Probar que una identidad está en el state sin revelar todo el tree
3. **Verificar revocación**: Probar que una credencial no ha sido revocada

### Alternativas de ZK Consideradas

#### Opción A: Groth16
- Circuito Schnorr para signature verification
- **Proof size**: ~288 bytes (3 curve points)
- **Verification time**: O(1) pairings
- **Setup**: Trusted setup required
- **Maturity**: Production (Zcash,Loopring)

#### Opción B: PLONK
- Circuitos generales sin trusted setup
- **Proof size**: ~30-50KB
- **Verification time**: O(n) operations
- **Setup**: Universaltrusted setup
- **Maturity**: Production (Aztec, Polygon)

#### Opción C: STARK
- Sin trusted setup (post-crypto)
- **Proof size**: ~50-100KB
- **Verification time**: O(log n) hash operations
- **Setup**: No trusted setup (FRI proof)
- **Maturity**: Growing ( StarkNet)

#### Opción D: Bulletproofs
- Sin trusted setup
- **Proof size**: O(log n) KB
- **Verification time**: O(n)
- **Setup**: No trusted setup
- **Maturity**: Mature (Monero)

---

## Decision

**Se adopta Groth16 con curva BN254 (Bn254) para ZK proofs en AEGIS.**

### Justificación

1. **Tamaño de Proof Óptimo**
   - ~288 bytes vs 30-100KB de alternativas
   - Menor gas cost para verification on-chain
   - Ideal para cross-chain communication

2. **Performance de Verificación**
   - O(1) pair operations (~10-50ms)
   - Comparado a O(n) de STARK o PLONK
   - Crítico para high-throughput scenarios

3. **Ecosystem Integration**
   - `arkworks` (Rust) tiene excelente soporte Groth16
   - `ark-groth16`, `ark-bn254` ya en dependencies
   - Compatible con CosmWasm (aegis-zk-verifier existe)

4. **Production Proven**
   - Groth16 usado en Zcash, Loopring, dYdX
   - Trusted setup una vez, infinite proofs
   - Certificados de seguridad bien establecidos

### Parámetros BN254

```rust
// contracts/cosmos/aegis-zk-verifier/src/contract.rs

use ark_bn254::{Bn254, Fr, G1Affine, G2Affine};
use ark_groth16::{Proof, PreparedVerifyingKey, verify_proof};

// Curva BN254
// Field: Fp = 2^255 + 17 * 2^192 + 1 (prime field)
// Group order: q = 21888242871839275222246405745257275088548364400416034343698204634583618963239

// Parámetros clave:
// - G1: Puntos en curva (generadores, pruebas)
// - G2: Puntos en twist curve (verifying key)
// - Fr: Field elements (inputs públicos)

const BN254_G1_ORDER: u64 = 21888242871839275222246405745257275088848098437915193130058853878470761211612;
const BN254_G2_ORDER: u64 = 21888242871839275222246405745257275088696311157297823662689873792473484981505;
```

### Circuitos ZK Definidos

#### Circuito 1: `ComplianceProof`
```rust
// Prueba que un usuario tiene compliance activa sin revelar PII

// Public Inputs:
// - wallet: Address (1 Fr element)
// - expiration_timestamp: u64 (1 Fr element)

// Private Witness:
// - kyc_data: Identity (hidden)
// - aml_data: ComplianceCheck (hidden)
// - signature: ed25519 signature (hidden)

// Constraints:
// 1. signature.verify(kyc_public_key, kyc_data)
// 2. aml_check.is_valid()
// 3. expiration_timestamp >= current_time
// 4. identity.wallet == wallet
```

#### Circuito 2: `MerkleInclusionProof`
```rust
// Prueba que una identidad está en Merkle Tree

// Public Inputs:
// - leaf_hash: Hash de la identidad (32 bytes)
// - root: Merkle root (32 bytes)

// Private Witness:
// - siblings: Merkle path (log n siblings)
// - index: Leaf index (u64)

// Constraints:
// 1. compute_root(leaf_hash, siblings, index) == root
// 2. leaf_hash == Hash(identity_data)
```

#### Circuito 3: `RevocationCheckProof`
```rust
// Prueba que una credencial NO está revocada

// Public Inputs:
// - credential_id: Hash de la credencial (32 bytes)
// - root: Revocation list root (32 bytes)

// Private Witness:
// - siblings: Revocation tree path
// - index: Credential index

// Constraints:
// 1. credential_id NO IN revocation_tree
// 2. compute_root(credential_id, siblings, index) == root
```

### Verificación On-Chain

```rust
// contracts/cosmos/aegis-zk-verifier/src/contract.rs

fn execute_verify_proof(
    deps: DepsMut,
    env: Env,
    _info: MessageInfo,
    proof: String,  // Base64 encoded Groth16 proof
    public_inputs: Vec<String>,  // Base64 encoded Fr elements
    algorithm_version: String,
) -> Result<Response, ContractError> {
    // 1. Decode proof from base64
    let proof_bytes = general_purpose::STANDARD.decode(&proof)?;
    let proof: Proof<Bn254> = Proof::deserialize_uncompressed(&mut &proof_bytes[..])?;

    // 2. Load verification key
    let vk_entry = VERIFICATION_KEYS.load(deps.storage, algorithm_version)?;
    let vk_bytes = general_purpose::STANDARD.decode(&vk_entry.verification_key)?;
    let verifying_key: VerifyingKey<Bn254> = VerifyingKey::deserialize_uncompressed(
        &mut &vk_bytes[..]
    )?;

    // 3. Convert public inputs to Fr elements
    let public_inputs_fr: Vec<Fr> = public_inputs
        .iter()
        .filter_map(|input| {
            general_purpose::STANDARD.decode(input).ok()
                .and_then(|bytes| bytes_to_fr(&bytes))
        })
        .collect();

    // 4. Verify the proof
    let pvk = PreparedVerifyingKey::from(verifying_key);
    let result = ark_groth16::verify_proof(&pvk, &proof, &public_inputs_fr[..]);

    match result {
        Ok(_) => Ok(Response::new()
            .add_attribute("action", "verify_proof")
            .add_attribute("status", "valid")),
        Err(e) => Err(ContractError::ZKVerificationFailed(format!(
            "Groth16 proof verification failed: {:?}",
            e
        ))),
    }
}
```

---

## Consequences

### Positives

- **Compact Proofs**: ~288 bytes ideal para cross-chain
- **Fast Verification**: O(1) pair operations
- **Mature Ecosystem**: arkworks + production use cases
- **Low Gas Cost**: Ideal for EVM/Solana verification

### Negatives

- **Trusted Setup Required**: Ceremonia inicial one-time
- **Circuit Complexity**: Circuit design requiere expertise ZK
- **No Post-Quantum**: BN254 vulnerable a attacks cuánticos

### Mitigation Strategies

1. **Trusted Setup**: Usar ceremony pública (groth16-power-of-twinkle)
2. **Circuit Design**: Usar `arkworks` circuit macros para evitar bugs
3. **Future Upgrade**: Soporte multi-circuit para transición a post-quantum

---

## References

- [arkworks Groth16 Documentation](https://docs.rs/ark-groth16/)
- [BN254 Curve Specification](https://github.com/ethereum/eth2.0-specs/blob/master/merkle_proof/bls.py)
- [Groth16 Paper](https://ia.cr/2016/260)
- [CosmWasm ZK Verifier](https://github.com/CosmWasm/cosmwasm/tree/main/packages/vm/examples)

---

## Appendix: Groth16 vs PLONK vs STARK Comparison

| Parameter | Groth16 | PLONK | STARK | Bulletproofs |
|-----------|---------|-------|-------|--------------|
| Proof Size | ~288B | 30-50KB | 50-100KB | O(log n)KB |
| Verification | O(1) pairs | O(n) | O(log n) hashes | O(n) |
| Trusted Setup | Yes (per circuit) | Yes (universal) | No | No |
| Quantum Safe | No | No | Yes | Yes |
| Maturity | ✅ Production | ✅ Production | ⚠️ Growing | ✅ Mature |
| Best For | High throughput | General purpose | Quantum resistance | Small proofs |

**AEGIS Choice**: Groth16 para optimal proof size y verification performance
