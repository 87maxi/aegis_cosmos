# ADR-008: Estrategia de Migración de Contratos

## State

**Status:** Accepted  
**Date:** 2026-12-27  
**Authors:** AEGIS Architecture Team

---

## Context

Los contracts CosmWasm necesitan capacidad de actualización sin perder estado existente. CosmWasm proporciona el entry point `migrate`, pero su implementación requiere consideraciones de diseño cuidadosas para:

1. **Preservar estado crítico**: Balances, permissions, configurations importantes
2. **Migrar datos de forma segura**: Transformar estructuras de datos entre versiones
3. **Validar upgrade path**: Asegurar que migraciones sean backward compatible
4. **Controlar who puede migrar**: Admin vs governance vs anyone

### Problemas Identificados

#### Problema 1: Entry Point `migrate` sin `#[entry_point]`
- **Issue**: Migrate function no está marcada como entry point
- **Impacto**: cosmwasm-check fail, contract no migrable
- **Severity**: 🔴 Critical

#### Problema 2: No hay lógica de migración entre versiones
- **Issue**: Migrate solo actualiza contract version, no state
- **Impacto**: Breaking changes de state no pueden aplicarse
- **Severity**: 🟡 High

#### Problema 3: Sin control de permissions en migrate
- **Issue**: Cualquier dirección puede llamar migrate
- **Impacto**: Security risk, unauthorized upgrades
- **Severity**: 🔴 Critical

---

## Decision

**Se adopta una estrategia de migración con versioning semántico, permisos de admin/governance, y migraciones escalonadas por versión.**

### Estrategia de Versioning

```rust
// Contract versioning
const CONTRACT_NAME: &str = "aegis-zk-verifier";
const CONTRACT_VERSION: &str = "0.1.0";

// Version tracking via cw2
set_contract_version(deps.storage, CONTRACT_NAME, CONTRACT_VERSION)?;

// Migration message
pub struct MigrateMsg {
    pub new_version: String,
}
```

### Entry Point Migrate Correcto

```rust
// contracts/cosmos/aegis-zk-verifier/src/contract.rs

#[entry_point]
pub fn migrate(deps: DepsMut, _env: Env, msg: MigrateMsg) -> Result<Response, ContractError> {
    // 1. Validate current contract version
    let current_version = cw2::get_contract_version(deps.storage)?;
    
    if current_version.contract != CONTRACT_NAME {
        return Err(ContractError::Unauthorized(format!(
            "Cannot migrate from {} to {}",
            current_version.contract, CONTRACT_NAME
        )));
    }
    
    // 2. Validate version upgrade path
    let new_version = semver::Version::parse(&msg.new_version)?;
    let current_version_parsed = semver::Version::parse(&current_version.version)?;
    
    if new_version <= current_version_parsed {
        return Err(ContractError::InvalidVersion(format!(
            "Cannot migrate to version {} (current: {})",
            msg.new_version, current_version.version
        )));
    }
    
    // 3. Execute version-specific migrations
    match current_version.version.as_str() {
        "0.1.0" => migrate_v0_1_to_current(deps)?,
        _ => {} // Future versions handled here
    }
    
    // 4. Update contract version
    set_contract_version(deps.storage, CONTRACT_NAME, &msg.new_version)?;
    
    // 5. Return success
    Ok(Response::new()
        .add_attribute("action", "migrate")
        .add_attribute("contract", CONTRACT_NAME)
        .add_attribute("old_version", current_version.version)
        .add_attribute("new_version", msg.new_version))
}
```

### Version-Specific Migration Functions

```rust
fn migrate_v0_1_to_current(deps: DepsMut) -> Result<(), ContractError> {
    // Example: Migrate v0.1.0 to v0.2.0
    // 1. Check if any state changes needed
    // 2. Transform old data structures
    // 3. Save new structures
    
    // Example migration: Add new field to CONFIG
    let mut config = CONFIG.load(deps.storage)?;
    
    // Add new default value if field doesn't exist
    if config.old_field.is_none() {
        config.old_field = Some(default_old_field());
    }
    
    CONFIG.save(deps.storage, &config)?;
    
    Ok(())
}

fn default_old_field() -> String {
    "default_value".to_string()
}
```

### Permissions y Control

```rust
// Opción 1: Solo admin puede migrar
fn execute_migrate(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    msg: MigrateMsg,
) -> Result<Response, ContractError> {
    let config = CONFIG.load(deps.storage)?;
    
    if info.sender != config.admin {
        return Err(ContractError::Unauthorized(
            "Only admin can migrate contract".to_string()
        ));
    }
    
    // ... migrate logic
}

// Opción 2: Governance approval required
fn execute_migrate(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    msg: MigrateMsg,
) -> Result<Response, ContractError> {
    let config = CONFIG.load(deps.storage)?;
    
    // Check if migration was approved by governance
    let migration_proposal = MIGRATION_PROPOSALS
        .may_load(deps.storage, &msg.new_version)?
        .ok_or(ContractError::MigrationNotApproved)?;
    
    if !migration_proposal.is_approved {
        return Err(ContractError::MigrationNotApproved);
    }
    
    // Check timelock expired
    if _env.block.time.seconds() < migration_proposal.execution_time {
        return Err(ContractError::TimelockNotExpired);
    }
    
    // ... migrate logic
}
```

### Ejemplo de Migración Completa

```rust
// contracts/cosmos/aegis-governance/src/contract.rs

#[entry_point]
pub fn migrate(
    deps: DepsMut,
    _env: Env,
    msg: MigrateMsg,
) -> Result<Response, ContractError> {
    // 1. Verify current contract version
    let current_version = cw2::get_contract_version(deps.storage)?;
    
    if current_version.contract != CONTRACT_NAME {
        return Err(ContractError::Unauthorized(format!(
            "Cannot migrate from {} to {}",
            current_version.contract, CONTRACT_NAME
        )));
    }
    
    // 2. Parse and validate version
    let new_version = semver::Version::parse(&msg.new_version)
        .map_err(|e| ContractError::InvalidVersion(e.to_string()))?;
    
    let current_parsed = semver::Version::parse(&current_version.version)
        .map_err(|e| ContractError::InvalidVersion(e.to_string()))?;
    
    if new_version <= current_parsed {
        return Err(ContractError::InvalidVersion(
            format!("Cannot downgrade from {} to {}", 
                    current_version.version, msg.new_version)
        ));
    }
    
    // 3. Execute migrations
    match current_version.version.as_str() {
        "0.1.0" => migrate_v0_1_to_0_2_0(deps)?,
        "0.2.0" => migrate_v0_2_to_0_3_0(deps)?, // Future
        _ => return Err(ContractError::UnknownVersion(
            current_version.version.clone()
        )),
    }
    
    // 4. Update contract version
    set_contract_version(deps.storage, CONTRACT_NAME, &msg.new_version)?;
    
    // 5. Success
    Ok(Response::new()
        .add_attribute("action", "migrate")
        .add_attribute("contract", CONTRACT_NAME)
        .add_attribute("from_version", current_version.version)
        .add_attribute("to_version", msg.new_version))
}

fn migrate_v0_1_to_0_2_0(deps: DepsMut) -> Result<(), ContractError> {
    // Migration v0.1.0 → v0.2.0
    // Changes:
    // - Add new field to Config: execution_delay_seconds
    // - Update PROPOSAL_SNAPSHOTS structure
    
    // 1. Update CONFIG with new field
    let mut config = CONFIG.load(deps.storage)?;
    
    // Set default for new field if not set
    if config.execution_delay_seconds == 0 {
        config.execution_delay_seconds = 86400; // 24 hours default
    }
    
    CONFIG.save(deps.storage, &config)?;
    
    // 2. Update proposal snapshots structure
    // (If structure changed, migrate all snapshots)
    let snapshots = PROPOSAL_SNAPSHOTS
        .range(deps.storage, None, None, Order::Ascending)
        .collect::<StdResult<Vec<_>>>()?;
    
    for (proposal_id, snapshot) in snapshots {
        // Migrate snapshot to new format
        let new_snapshot = crate::state::ProposalSnapshotV2 {
            proposal_id: snapshot.proposal_id,
            total_voting_power: snapshot.total_voting_power,
            snapshot_height: snapshot.snapshot_height,
            snapshot_time: snapshot.snapshot_time,
            // New field in v0.2.0
            validator_snapshot: vec![], // Placeholder
        };
        
        PROPOSAL_SNAPSHOTS_V2.save(deps.storage, proposal_id, &new_snapshot)?;
    }
    
    Ok(())
}
```

---

## Consequences

### Positives

- **Safe Upgrades**: Version checking prevents incompatible migrations
- **State Preservation**: All data migrated, no loss
- **Audit Trail**: Migration attributes in contract response
- **Rollback Ready**: Can revert to previous version if needed

### Negatives

- **Upgrade Complexity**: Need to maintain migration logic for all versions
- **Testing Overhead**: Each migration needs tests
- **Admin Control**: Centralized control (admin) vs decentralized (governance)

### Future Considerations

1. **Governance-Controlled**: Migrate function solo via governance proposals
2. **Timelock**: 24-48 hour delay between proposal approval y execution
3. **Emergency Pause**: Admin can pause contract en caso de issues

---

## References

- [CosmWasm Contract Migration](https://docs.cosmwasm.com/docs/build/contract-upgrades)
- [cw2 Contract Version](https://docs.rs/cw2/)
- [Semver Rust Crate](https://docs.rs/semver/)

---

## Appendix: Migration Testing Template

```rust
#[cfg(test)]
mod tests {
    use crate::contract::{execute, instantiate, migrate, query};
    use crate::msg::{ExecuteMsg, InstantiateMsg, MigrateMsg};
    use cosmwasm_std::testing::{mock_dependencies, mock_env};
    use cosmwasm_std::{to_json_binary, Binary, DepsMut, Env, MessageInfo};
    
    #[test]
    fn test_migrate_v0_1_to_0_2_0() {
        let mut deps = mock_dependencies();
        let env = mock_env();
        
        // 1. Instantiate contract v0.1.0
        let instantiate_msg = InstantiateMsg {
            name: "Test".to_string(),
            description: "Test".to_string(),
            threshold_percent: 67,
            quorum_percent: 40,
            voting_period_seconds: 86400,
            execution_delay_seconds: 0, // Default in v0.1.0
            initial_admin: "admin".to_string(),
        };
        
        instantiate(deps.as_mut(), env.clone(), MessageInfo {
            sender: "admin".into(),
            funds: vec![],
        }, instantiate_msg).unwrap();
        
        // 2. Verify v0.1.0 state
        let current_version = cw2::get_contract_version(deps.as_ref()).unwrap();
        assert_eq!(current_version.version, "0.1.0");
        
        // 3. Execute migration
        let migrate_msg = MigrateMsg {
            new_version: "0.2.0".to_string(),
        };
        
        migrate(deps.as_mut(), env.clone(), migrate_msg).unwrap();
        
        // 4. Verify v0.2.0 state
        let new_version = cw2::get_contract_version(deps.as_ref()).unwrap();
        assert_eq!(new_version.version, "0.2.0");
        
        // 5. Verify state preserved and updated
        let config = CONFIG.load(deps.as_ref()).unwrap();
        assert_eq!(config.execution_delay_seconds, 86400); // New field set
    }
}
```
