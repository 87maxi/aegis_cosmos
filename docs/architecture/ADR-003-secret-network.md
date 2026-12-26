# ADR-003: Secret Network para PII Vault

## State

**Status:** Accepted  
**Date:** 2026-12-27  
**Authors:** AEGIS Architecture Team

---

## Context

El sistema AEGIS necesita almacenar datos PII (Personally Identifiable Information) de manera segura:

- Datos sensibles: nombres completos, direcciones, documentos oficiales
- Requisitos: cifrado, acceso controlado, compliance con GDPR/CCPA
- Restricción: Nada de PII en texto plano on-chain

### Problema Actual con `aegis-pii-vault`

El contrato actual afirma usar TEE (Trusted Execution Environment) pero:
- No realiza llamadas reales a un enclave
- Los datos se almacenan en estado Wasm (visible en blockchain)
- Crea "falsa sensación de seguridad"

### Alternativas Consideradas

#### Opción A: Secret Network Nativa
- Usar Secret Network como chain especializada en privacidad
- Datos cifrados con claves de enclave (SECR)
- **Ventaja**: TEE probado en producción, maduro, integrado con CosmWasm
- **Desventaja**: Chain adicional, costos de operación

#### Opción B: Enclave Propio (Intel SGX)
- Implementar enclave propio con Intel SGX
- Keys gestionadas por hardware
- **Ventaja**: Control total, no depende de terceros
- **Desventaja**: Costo de hardware, complejidad, supply chain risk

#### Opción C: Cifrado Homomórfico
- Procesar datos cifrados sin desencriptar
- **Ventaja**: Máxima privacidad, datos siempre cifrados
- **Desventaja**: Performance extremadamente lento, immature

#### Opción D: Multi-Party Computation (MPC)
- Keys compartidas entre múltiples parties
- Requiere colaboración para acceder a datos
- **Ventaja**: No single point of failure
- **Desventaja**: Complejo, requiere infraestructura distribuida

---

## Decision

**Se adopta Secret Network para PII Vault con integración nativa CosmWasm.**

### Justificación

1. **Madurez y Producción**
   - Secret Network opera en mainnet desde 2019
   - Miles de contracts desplegados exitosamente
   - TEE basado en Intel SGX probado en production

2. **Integración CosmWasm Nativa**
   - Misma API que CosmWasm standard
   - `secret256` para criptografía de enclave
   - Herramientas existentes: `cosmwasm-std`, `cw-multi-test` (con mock)

3. **Privacidad Verificable**
   - Attestations de enclave verificables
   - Keys nunca salen del enclave
   - Solo resultados desencriptados salen

4. **Compliance**
   - Datos nunca expuestos on-chain
   - Cifrado end-to-end
   - Auditorías de seguridad regulares

### Arquitectura de Integración

```
┌─────────────────────────────────────────────────────┐
│                    Client Application               │
│           (KYC Provider / Compliance Admin)         │
└─────────────────────┬───────────────────────────────┘
                      │
                      │ 1. Encrypt PII with enclave key
                      │    (off-chain or via SDK)
                      ▼
┌─────────────────────────────────────────────────────┐
│                  AEGIS PII Vault                    │
│              (CosmWasm on Secret Network)           │
│                                                     │
│  ┌─────────────────────────────────────────────┐   │
│  │  ExecuteStorePII                            │   │
│  │  - Recibes datos YA cifrados                │   │
│  │  - Almacenados en estado cifrado            │   │
│  │  - Solo enclave puede desencriptar          │   │
│  └─────────────────────────────────────────────┘   │
└─────────────────────┬───────────────────────────────┘
                      │
                      │ 2. QueryPII (solo autorizado)
                      ▼
┌─────────────────────────────────────────────────────┐
│                   Secret Network                    │
│                      (TEE)                          │
│  ┌─────────────────────────────────────────────┐   │
│  │  ExecuteQueryPII                            │   │
│  │  - Enclave verifica permissions              │   │
│  │  - Desencripta datos dentro del enclave      │   │
│  │  - Retorna SOLO resultados al requester      │   │
│  └─────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────┘
```

### Contract Modification Required

```rust
// contracts/cosmos/aegis-pii-vault/src/contract.rs

// Antes (incorrecto):
pub fn execute_store_pii(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    pii_data: Binary, // Datos en texto plano
) -> Result<Response, ContractError> {
    // ❌ Almacenado directamente en storage (visible on-chain)
    PII_DATA.save(deps.storage, wallet_addr.clone(), &pii_data)?;
    Ok(Response::new())
}

// Después (correcto):
pub fn execute_store_pii(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    pii_data: Binary, // Datos YA cifrados por enclave
) -> Result<Response, ContractError> {
    // ✅ Datos ya cifrados, almacenados como Binary
    // Solo el enclave puede desencriptar
    PII_DATA.save(deps.storage, wallet_addr.clone(), &pii_data)?;
    Ok(Response::new())
}

pub fn execute_query_pii(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    wallet: String,
) -> Result<Binary, ContractError> {
    // ✅ Llamar a contract en Secret Network para desencriptar
    // El enclave verifica permissions y desencripta internamente
    let encrypted_data = PII_DATA.load(deps.storage, wallet_addr)?;
    
    // Llamar a contract de decoy/decryption en Secret
    let decrypted = secret_contract_query(
        deps,
        DECRIPTION_CONTRACT,
        &encrypted_data,
        &info.sender,
    )?;
    
    Ok(decrypted)
}
```

### Configuración Recomendada

```toml
# .env.local
SECRET_NETWORK_RPC_URL=https://proxy.secretnetwork.org
SECRET_NETWORK_LCD_URL=https://api.secretnetwork.org
PII_VAULT_CONTRACT=secret1... # Contract en Secret Network

# Contract en Secret Network (abi file)
{
  "contract_addr": "secret1...",
  "chain_id": "secret-testnet-4",
  "gas_prices": "0.000001ucnt"
}
```

---

## Consequences

### Positives

- **Privacidad Real**: Datos nunca en texto plano on-chain
- **Verified TEE**: Attestations verificables de enclaves Intel SGX
- **Ecosystem Integration**: CosmWasm, IBC, interop con otros chains
- **Compliance**: GDPR, CCPA compliant por diseño
- **Battle-Tested**: Secret Network opera en production 4+ años

### Negatives

- **Additional Complexity**: Dependencia de Secret Network
- **Cost**: Fees en CNT tokens, costos de operation
- **Development Overhead**: Two chains to maintain/deploy

### Trade-offs

| Factor | Secret Network | Propio SGX | Homomorphic |
|--------|----------------|------------|-------------|
| Privacy | ✅ TEE Verified | ✅ TEE Verified | ✅ Math Verified |
| Maturity | ✅ Production | ⚠️ Immature | ❌ Experimental |
| Performance | ⚠️ Network latency | ⚠️ Hardware cost | ❌ 1000x slower |
| Cost | 💰 Low | 💰💰💰 High | 💰 Variable |
| Integration | ✅ CosmWasm | ⚠️ Custom | ❌ Research |

---

## References

- [Secret Network Documentation](https://docs.secretnetwork.network/)
- [Intel SGX Documentation](https://www.intel.com/content/www/us/en/developer/tools/trusted-execution/overview.html)
- [CW20 Privacy Pattern](https://github.com/CosmWasm/cw-plus/tree/main/packages/crypto)
- [GDPR Compliance with Blockchain](https://blockchainforprivacy.eu/)

---

## Appendix: Secret Network Integration Steps

1. **Setup Secret Network testnet/mainnet access**
2. **Deploy PII Vault contract on Secret Network**
3. **Integrate `secret-scrypt` for enclave cryptography**
4. **Update AEGIS contracts para almacenar cifrado**
5. **Configure relayer para queries cross-chain**
6. **Implement attestation verification**

**Timeline Estimado**: 1-2 semanas para integración completa
