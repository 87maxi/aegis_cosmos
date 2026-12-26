# ADR-007: Formato de Credencial Verificable (VC) W3C

## State

**Status:** Accepted  
**Date:** 2026-12-27  
**Authors:** AEGIS Architecture Team

---

## Context

El sistema AEGIS emite credenciales que certificarán el estado de cumplimiento de usuarios institucionales. Necesitamos un formato estandarizado que:

1. **Sea reconocible** por sistemas externos (bancos, exchanges, regulators)
2. **Sea verificable** criptográficamente sin depender de AEGIS
3. **Sea privacy-preserving** (revelar solo lo necesario)
4. **Sea interoperable** con otros sistemas de identidad descentralizada

### Alternativas Consideradas

#### Opción A: W3C Verifiable Credentials (VC)
- Estándar W3C recomendado para identidades descentralizadas
- **Ventajas**: Estándar internacional, soporte multi-plataforma
- **Desventajas**: Complejo, requiere infraestructura DID

#### Opción B: JWT (JSON Web Tokens)
- Formato simple y ampliamente adoptado
- **Ventajas**: Simple, universal support
- **Desventajas**: No diseñado para identidad descentralizada, expiration handling complexo

#### Opción C: SSI (Self-Sovereign Identity) DIF
- Estandar de Decentralized Identity Foundation
- **Ventajas**: Enfocado en identidad descentralizada
- **Desventajas**: Menor adopción que W3C VC

#### Opción D: Custom Binary Format
- Formato binario propio para eficiencia
- **Ventajas**: Compacto, efficient
- **Desventajas**: Propietario, difícil de integrar

---

## Decision

**Se adopta W3C Verifiable Credentials como formato principal para credenciales AEGIS.**

### Justificación

1. **Estándar Internacional**
   - W3C VC Data Model v1.1 estandarizado
   - Adoptado por W3C, EU eIDAS, NIST
   - Amplia adoption en industria (Mattr, Sovrin, etc.)

2. **Soporte de Ecosystem**
   - Librerias en múltiples lenguajes (JS, Python, Rust)
   - Validadores y parsers establecidos
   - Herramientas de testing y verification

3. **Privacy-Preserving**
   - Soporte para VC Selective Disclosure
   - Compatible con ZK proofs (VC + ZK = ZK-VC)
   - Verifiable Presentations para revelar solo lo necesario

4. **Interoperability**
   - Compatible con DID (Decentralized Identifiers)
   - Soporte para múltiples proof mechanisms
   - Integración con sistemas legacy via JWT wrapping

### Estructura de Credencial Verificable

```rust
// contracts/cosmos/credential-issuer/src/types.rs

/// W3C Verifiable Credential structure
#[cw_serde]
pub struct VerifiableCredential {
    /// Contextos obligatorios
    pub context: Vec<String>,
    
    /// Tipo de credencial
    pub type: Vec<String>,
    
    /// ID único de la credencial (UUID v4)
    pub id: String,
    
    /// Emisor (DID o contract address)
    pub issuer: String,
    
    /// Timestamp de emisión (ISO 8601 / Unix epoch)
    pub issuance_date: u64,
    
    /// Timestamp de expiración (opcional)
    pub expiration_date: Option<u64>,
    
    /// Subject de la credencial
    pub credential_subject: CredentialSubject,
    
    /// Proof de firma
    pub proof: VCProof,
}

#[cw_serde]
pub struct CredentialSubject {
    /// ID del subject (wallet address o DID)
    pub id: String,
    
    /// Tipo de KYC completado
    pub kyc_level: KycLevel,
    
    /// Jurisdicción de cumplimiento (hash)
    pub jurisdiction_hash: Option<String>,
    
    /// Timestamp de última verificación AML
    pub aml_last_checked: u64,
    
    /// Hash de lista de sanciones verificada
    pub sanctions_list_hash: String,
}

#[cw_serde]
pub enum KycLevel {
    /// Verificación básica (email + teléfono)
    Basic,
    
    /// KYC completo (documentos verificados)
    Enhanced,
    
    /// KYC institucional (corporate entity)
    Institutional,
}

#[cw_serde]
pub struct VCProof {
    /// Tipo de proof mechanism
    pub type: String,
    
    /// Fecha de creación de proof
    pub created: u64,
    
    /// Verification method (DID fragment o contract address)
    pub verification_method: String,
    
    /// Proof purpose (assertionMethod, authentication)
    pub proof_purpose: String,
    
    /// Proof value (firma o ZK proof)
    pub proof_value: String,
}
```

### Credencial Completa (JSON)

```json
{
  "@context": [
    "https://www.w3.org/2018/credentials/v1",
    "https://w3id.org/security/suites/ed25519-2020/v1"
  ],
  "id": "https://aegis.network/credentials/uuid-123-456-789",
  "type": ["VerifiableCredential", "AEGISKYCCredential"],
  "issuer": "did:aegis:contract:cosmos1...zk-verifier",
  "issuanceDate": "2026-12-27T10:00:00Z",
  "expirationDate": "2027-12-27T10:00:00Z",
  "credentialSubject": {
    "id": "did:aegis:wallet:cosmos1user123",
    "kycLevel": "enhanced",
    "jurisdictionHash": "0xabc123...",
    "amlLastChecked": 1735294800,
    "sanctionsListHash": "0xdef456..."
  },
  "proof": {
    "type": "Ed25519Signature2020",
    "created": "2026-12-27T10:00:00Z",
    "verificationMethod": "did:aegis:contract:cosmos1...#key-1",
    "proofPurpose": "assertionMethod",
    "proofValue": "z3MvGX8J...base64encodedsignature..."
  }
}
```

### Emisión de Credenciales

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
    // 1. Validate subject identity
    let identity = IDENTITY_REGISTRY
        .query(deps.as_ref(), subject_wallet.clone())?
        .ok_or(ContractError::IdentityNotFound(subject_wallet.clone()))?;
    
    if identity.status != IdentityStatus::Active {
        return Err(ContractError::IdentityNotActive(subject_wallet.clone()));
    }
    
    // 2. Generate UUID for credential
    let credential_id = generate_uuid(&env, &subject_wallet);
    
    // 3. Calculate expiration
    let expiration_date = expiration_days.map(|days| {
        env.block.time.seconds() + (days * 24 * 60 * 60)
    });
    
    // 4. Build VC structure
    let credential = VerifiableCredential {
        context: vec![
            "https://www.w3.org/2018/credentials/v1".to_string(),
            "https://aegis.network/credentials/v1".to_string(),
        ],
        r#type: vec![
            "VerifiableCredential".to_string(),
            "AEGISKYCCredential".to_string(),
        ],
        id: credential_id.clone(),
        issuer: env.contract.address.to_string(),
        issuance_date: env.block.time.seconds(),
        expiration_date,
        credential_subject: CredentialSubject {
            id: subject_wallet.clone(),
            kyc_level: kyc_level.clone(),
            jurisdiction_hash,
            aml_last_checked: env.block.time.seconds(),
            sanctions_list_hash,
        },
        proof: VCProof {
            type: "Ed25519Signature2020".to_string(),
            created: env.block.time.seconds(),
            verification_method: format!("{}#key-1", env.contract.address),
            proof_purpose: "assertionMethod".to_string(),
            proof_value: "".to_string(), // Signed off-chain
        },
    };
    
    // 5. Store credential
    CREDENTIALS.save(deps.storage, credential_id.clone(), &credential)?;
    
    // 6. Emit events for indexers
    Ok(Response::new()
        .add_event(Event::new("issue_credential")
            .add_attribute("credential_id", credential_id.clone())
            .add_attribute("subject", subject_wallet.clone())
            .add_attribute("kyc_level", format!("{:?}", kyc_level))
            .add_attribute("expiration", expiration_date.map(|t| t.to_string()).unwrap_or("none".to_string()))))
}
```

### Verificación de Credenciales

```rust
// contracts/cosmos/credential-issuer/src/contract.rs

fn query_credential(
    deps: Deps,
    credential_id: String,
) -> Result<Binary, ContractError> {
    let credential = CREDENTIALS
        .load(deps.storage, credential_id)?;
    
    // Check if expired
    if let Some(expiration) = credential.expiration_date {
        if expiration < env.block.time.seconds() {
            return Ok(to_json_binary(&CredentialStatus::Expired)?);
        }
    }
    
    Ok(to_json_binary(&credential))
}

fn query_is_credential_revoked(
    deps: Deps,
    credential_id: String,
) -> Result<bool, ContractError> {
    // Check revocation registry
    REVOCATION_REGISTRY
        .may_load(deps.storage, credential_id.clone())?
        .is_some()
}
```

---

## Consequences

### Positives

- **Industry Standard**: W3C VC recognized globally
- **Verification**: Cryptographic verification without central authority
- **Privacy**: Selective disclosure supported
- **Interoperability**: Works with DID, ZK, and legacy systems

### Negatives

- **Complexity**: VC structure más complejo que JWT
- **Signing Off-Chain**: Proof value firmado fuera de contract
- **Storage**: VC size (~1-2KB) vs minimal alternatives

### Mitigation Strategies

1. **JWT Compatibility**: Soporte para JWT wrapper de VCs
2. **ZK Integration**: VC + ZK proof para privacy
3. **Compression**: Comprimir VCs con brotli cuando neces

### Future Considerations

1. **VC Format v2.0**: Monitorear evolución W3C VC spec
2. **DID Integration**: Integrar con DID Web para verification
3. **Revocation Registry**: Listas de revocación eficientes (Merkle, SPKI)

---

## References

- [W3C Verifiable Credentials Data Model v1.1](https://www.w3.org/TR/vc-data-model/)
- [W3C Verifiable Presentation](https://www.w3.org/TR/vc-data-model/#presentations)
- [W3C Verifiable Credentials Examples](https://www.w3.org/TR/vc-data-model/#examples)
- [DIF Verifiable Credentials Working Group](https://github.com/decentralized-identity/vc-data-model)

---

## Appendix: VC vs JWT Comparison

| Feature | W3C VC | JWT |
|---------|--------|-----|
| Standard | ✅ W3C Recommendation | ✅ IETF RFC |
| Structure | Complex JSON-LD | Simple JWT |
| Verification | Crypto + Schema | Crypto only |
| Privacy | Selective Disclosure | None |
| Revocation | Built-in (optional) | Manual |
| Size | ~1-2KB | ~0.5KB |
| Adoption | Growing | Universal |
| Best For | Identity, Credentials | Auth tokens |

**AEGIS Choice**: W3C VC para credentials por estandarización y soporte de privacy features
