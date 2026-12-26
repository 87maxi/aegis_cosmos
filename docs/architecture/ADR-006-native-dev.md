# ADR-006: Desarrollo Nativo sin Docker para Tooling

## State

**Status:** Accepted  
**Date:** 2026-12-27  
**Authors:** AEGIS Architecture Team

---

## Context

El equipo de desarrollo AEGIS necesita una forma de probar y desplegar contracts CosmWasm de manera eficiente. Existen dos enfoques principales:

### Alternativas Consideradas

#### Opción A: Docker/Containerized Development
- Usar containers oficiales de `cosmwasm-node`, `wasmd`
- Script `docker-compose.yml` para levantar entorno completo
- **Ventajas**: Isolación completa, reproduce producción
- **Desventajas**: Performance inferior, debugging complejo, overhead de setup

#### Opción B: Development Nativo
- Instalar binaries directamente en host machine
- `wasmd`, `cosmd`, `wasmvm` compilados localmente
- **Ventajas**: Performance óptima, debugging directo, menor complexity
- **Desventajas**: Requiere setup manual, más dependencias en host

#### Opción C: Cloud Development
- Usar VMs en la nube para development
- SSH + remote debugging
- **Ventajas**: Consistente entre developers, recursos ilimitados
- **Desventajas**: Latencia de network, costos cloud, less control

---

## Decision

**Se adopta desarrollo nativo sin Docker para tooling y entornos locales de desarrollo.**

### Justificación

1. **Performance Superior**
   - Compilación directa sin VM overhead
   - Gas metering más preciso
   - Menor latency en transacciones locales
   - Debugging más rápido (breakpoints, logs)

2. **Debugging Superior**
   - Stack traces nativos en console
   - Access directo a storage via CLI
   - Logs en tiempo real sin container logs
   - Herramientas de profiling (perf, pprofdirect)

3. **Simplicidad de Setup**
   - Sin Docker Desktop installation
   - Scripts bash simples para iniciar nodos
   - Más transparente (qué se está ejecutando)
   - Menos abstracciones que fallan silenciosamente

4. **Production Parity**
   - Misma binary que se usará en production
   - Sin diferencias de behavior por containerization
   - Más fácil debug issues de production

### Architecture del Tooling Nativo

```bash
# Estructura de scripts scripts/
scripts/
├── init-local.sh          # Setup completo de cadena local
├── deploy.sh              # Deploy de contracts
├── test-integration.sh    # Integration tests
├── cleanup.sh             # Limpiar estado local
└── query.sh               # Querying utilities

# Instalación de binaries
# .env.local o .env development
COSMOS_BINARY_PATH=~/.wasmd
WASM_BINARY_PATH=~/.wasmcli
GO_BIN_PATH=$(go env GOPATH)/bin

# Configurar PATH
export PATH=$PATH:$COSMOS_BINARY_PATH:$WASM_BINARY_PATH:$GO_BIN_PATH
```

### Script de Inicialización Nativa

```bash
#!/bin/bash
# scripts/init-local.sh

set -euo pipefail

# Prerrequisitos
check_dependencies() {
    if ! command -v wasmd &> /dev/null; then
        echo "Error: wasmd no está instalado"
        echo "Install: cosmovisor install wasmd"
        exit 1
    fi
    if ! command -v wasmcli &> /dev/null; then
        echo "Error: wasmcli no está instalado"
        exit 1
    fi
}

# Configurar directorio de datos
export HOME=~/.aegis-localnet
mkdir -p $HOME/config
mkdir -p $HOME/data

# Inicializar wasmd node
wasmd init aegis-localnet \
    --chain-id aegis-localnet \
    --home $HOME

# Configurar genesis para development
wasmd edit genesis \
    --home $HOME \
    --app-state.json dev-genesis.json

# Añadir accounts de test
wasmd keys add validator --keyring-backend test
wasmd keys add compliance_admin --keyring-backend test
wasmd keys add tester --keyring-backend test

# Configurar config.toml para development
sed -i 's/timeout_commit = "5s"/timeout_commit = "2s"/g' $HOME/config/config.toml
sed -i 's/prometheus = false/prometheus = true/g' $HOME/config/config.toml
sed -i 's/enable = false/enable = true/g' $HOME/config/config.toml

# Configurar app.toml para CORS
sed -i 's/^enable = false$/enable = true/' $HOME/config/app.toml
sed -i 's/^api.enable = false$/api.enable = true/' $HOME/config/app.toml

# Iniciar node
echo "Starting wasmd node in development mode..."
wasmd start \
    --home $HOME \
    --pruning=nothing \
    --rpc.unsafe \
    --log_level "info,wasm:debug"
```

---

## Consequences

### Positives

- **Developer Experience**: Mejores tools, logs directos, debugging
- **Performance**: Sin overhead de containers, compilación rápida
- **Transparency**: Todo visible y controlable
- **Production Parity**: Misma binary que production

### Negatives

- **Setup Manual**: Necesita más pasos iniciales
- **Cleanup Manual**: Necesita limpiar manualmente storage
- **Multi-Developer**: Cada developer necesita setup individual
- **OS Compatibility**: Scripts bash可能需要 adaptation para Windows

### Mitigation Strategies

1. **Documentation**: Documentar setup en `docs/development/local-setup.md`
2. **Cross-Platform**: Proveer scripts para Windows (PowerShell)
3. **CI/CD**: Usar Docker en CI para consistency
4. **Docker Optional**: Mantener docker-compose como opción para nuevos developers

---

## References

- [Cosmos SDK Development Guide](https://docs.cosmos.network/v0.45/build/app-development)
- [Wasmd Documentation](https://github.com/CosmWasm/wasmd)
- [Local Development Setup](https://docs.cosmos.network/v0.45/tutorials/local-dev-setup)
- [Rust Debugging Guide](https://github.com/gnzlbg/awesome-rust#debugging)

---

## Appendix: Docker vs Native Comparison

| Feature | Native Development | Docker Development |
|---------|-------------------|-------------------|
| Setup Time | 5-10 minutes | 10-15 minutes |
| Compilation | ~30s | ~45s (container overhead) |
| Gas Metering | Precise | Slightly inflated |
| Debugging | Direct console | Container logs |
| Storage Access | Direct files | Via container |
| Cross-Platform | Linux/Mac (bash) | Any (Docker supports) |
| Cleanup | Manual commands | `docker-compose down` |
| Production Match | 1:1 | May have differences |

**Decision Rationale**: Para equipo con Linux/Mac experience, native development ofrece mejor DX y performance
