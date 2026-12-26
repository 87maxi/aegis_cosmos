# ADR-001: CosmWasm sobre Cosmos SDK Nativo

## State

**Status:** Accepted  
**Date:** 2026-12-27  
**Authors:** AEGIS Architecture Team

---

## Context

El ecosistema Cosmos proporciona dos principales enfoques para construir lógica de negocio:

1. **Cosmos SDK Nativo (Go)**: Contratos escritos en Go, compilados como parte del daemon
2. **CosmWasm (Rust)**: Contratos WebAssembly compilados y ejecutados en un sandbox

### Alternativas Consideradas

- Cosmos SDK nativo con modules en Go
- Inter-blockchain Communication (IBC) con lógica en chain-specific modules
- OTRAS blockchains multi-vm como Polkadot/Substrate

---

## Decision

**Se adopta CosmWasm (Rust/Wasm) como capa de ejecución principal para todos los contracts AEGIS.**

### Justificación

1. **Seguridad por Sandboxing**
   - Wasm ejecuta código en un sandbox aislado, previene crashes del node
   - Gas metering preciso para operaciones preventivas de DoS
   - Sin riesgo de memory leaks o panics que afecten el consensus

2. **Upgradability Nativo**
   - CosmWasm incluye `migrate` entry point en el spec
   - Migraciones sin downtime, preserving state
   - Actualizaciones de seguridad sin hard forks

3. **Portabilidad**
   - Misma codebase para diferentes chains del ecosistema Cosmos
   - Interoperabilidad nativa vía IBC
   - Herramientas establecidas: `cosmwasm-std`, `cw-multi-test`, `cosmwasm-schema`

4. **Ecosistema Maduro**
   - `cw-plus` con estándares probados (CW20, CW721, CW4, etc.)
   - Herramientas de testing robustas
   - Comunidad activa y auditorías de seguridad

5. **Performance Adecuada**
   - Compilation a Wasm optimizado
   - Ejecución ~10-20x más lento que Go nativo, pero suficiente para lógica de compliance/identity
   - Gas limits previenen operations costosas

---

## Consequences

### Positives

- **Developer Experience**: Rust tooling excelente (cargo, clippy, rustfmt)
- **Security**: Wasm sandbox + gas metering
- **Upgradability**: Migrate entry point nativo
- **Interoperability**: IBC, cross-chain queries
- **Ecosystem**: cw-utils, cw-storage-plus, cw-multi-test

### Negatives

- **Learning Curve**: Rust no es tan accesible como Go para algunos developers
- **Performance**: Wasm es más lento que Go nativo (~10-20x)
- **Debugging**: Stack traces menos claros en Wasm errors
- **Tooling Overhead**: Necesidad de wasm32-unknown-unknown target

### Future Considerations

- Si performance se vuelve crítica, considerar **precompilados** (Wasm calls a native Go modules)
- Para modules computacionalmente intensivos, usar **off-chain computation + ZK proofs**
- Monitorear evolucón de **CosmWasm 2.0** y mejoras de performance

---

## References

- [CosmWasm Documentation](https://docs.cosmwasm.com/)
- [CW-Plus Standards](https://github.com/CosmWasm/cw-plus)
- [IBC Specification](https://github.com/cosmos/ibc)
- [Rust Wasm Target](https://doc.rust-lang.org/nightly/rustc/platform-support/wasm32-unknown-unknown.html)

---

## Appendix: Comparison Table

| Feature | CosmWasm | Cosmos SDK Native |
|---------|----------|-------------------|
| Language | Rust | Go |
| Sandbox | ✅ Wasm | ❌ Native code |
| Gas Metering | ✅ Precise | ⚠️ Manual |
| Upgradability | ✅ Native migrate | ❌ Hard fork |
| Security | ✅ Isolated | ⚠️ Shared process |
| Performance | ~10-20x slower | Native |
| Tooling | ✅ cargo, clippy, rustfmt | ✅ go, golangci-lint |
| Ecosystem | ✅ cw-plus | ✅ SDK modules |
| Testing | ✅ cw-multi-test | ⚠️ Manual testing |
