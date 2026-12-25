//! # AEGIS Credential Store
//!
//! Almacén de hashes de credenciales para revocación

#![allow(clippy::all)]

use anchor_lang::prelude::*;
use std::collections::BTreeMap;

declare_id!("CREDENTIAL_STORE_ID_PLACEHOLDER");

/// Tipo de credencial
#[derive(Clone, Debug, PartialEq, AnchorSerialize, AnchorDeserialize)]
pub enum CredentialType {
    Kyc,
    Aml,
    Both,
}

impl Default for CredentialType {
    fn default() -> Self {
        CredentialType::Both
    }
}

/// Status de credencial
#[derive(Clone, Debug, PartialEq, AnchorSerialize, AnchorDeserialize)]
pub enum CredentialStatus {
    Active,
    Revoked,
    Expired,
}

impl Default for CredentialStatus {
    fn default() -> Self {
        CredentialStatus::Active
    }
}

/// Entry de credencial almacenada
#[account]
#[derive(Debug)]
pub struct CredentialEntry {
    /// Hash de la credencial (32 bytes)
    pub hash: [u8; 32],
    /// ID de la credencial en credential-issuer
    pub credential_id: Pubkey,
    /// Tipo de credencial
    pub credential_type: CredentialType,
    /// Status
    pub status: CredentialStatus,
    /// Timestamp de almacenamiento
    pub stored_at: u64,
    /// Timestamp de expiración (opcional)
    pub expires_at: Option<u64>,
    /// Algoritmo usado para hash
    pub algorithm_version: String,
}

/// Registry principal de credenciales
#[account]
#[derive(Debug)]
pub struct CredentialStore {
    /// Admin del store
    pub admin: Pubkey,
    /// Hashes de credenciales
    pub hashes: BTreeMap<[u8; 32], CredentialEntry>,
    /// Mapeo de credential_id a hash
    pub id_to_hash: BTreeMap<Pubkey, [u8; 32]>,
    /// Timestamp de última actualización
    pub last_updated: u64,
    /// Total de credenciales
    pub total_count: u64,
    /// Count por tipo
    pub kyc_count: u64,
    pub aml_count: u64,
    pub both_count: u64,
    /// Count por status
    pub active_count: u64,
    pub revoked_count: u64,
    pub expired_count: u64,
    /// Max credenciales permitidas
    pub max_credentials: u64,
}

/// Configuración del store
#[account]
#[derive(Debug)]
pub struct StoreConfig {
    /// Admin
    pub admin: Pubkey,
    /// Habilitar almacenamiento
    pub storage_enabled: bool,
    /// Auto-expiración (días)
    pub auto_expiry_days: u64,
    /// Max credenciales
    pub max_credentials: u64,
    /// Retención después de revocación (días)
    pub retention_days: u64,
}

// ==================== CONTEXT STRUCTURES ====================

#[derive(Accounts)]
pub struct InitializeStore<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(
        init,
        payer = admin,
        space = 8 + 32 + BTreeMap::<[u8; 32], CredentialEntry>::space(100000)
            + BTreeMap::<Pubkey, [u8; 32]>::space(100000),
        seeds = [b"credential_store"],
        bump,
    )]
    pub store: Account<'info, CredentialStore>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct InitializeConfig<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(
        init,
        payer = admin,
        space = 8 + 32 + 1 + 1 + 8 + 8,
        seeds = [b"store_config"],
        bump,
    )]
    pub config: Account<'info, StoreConfig>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct StoreCredential<'info> {
    #[account(mut)]
    pub operator: Signer<'info>,
    #[account(
        mut,
        has_one = admin,
        constraints = store.storage_enabled,
        seeds = [b"credential_store"],
        bump,
    )]
    pub store: Account<'info, CredentialStore>,
}

#[derive(Accounts)]
pub struct CheckCredential<'info> {
    pub store: Account<'info, CredentialStore>,
}

#[derive(Accounts)]
pub struct RemoveCredential<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(
        mut,
        has_one = admin,
        constraints = store.admin == admin.key(),
        seeds = [b"credential_store"],
        bump,
    )]
    pub store: Account<'info, CredentialStore>,
}

#[derive(Accounts)]
pub struct UpdateConfig<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(
        mut,
        has_one = admin,
        constraints = config.admin == admin.key(),
        seeds = [b"store_config"],
        bump,
    )]
    pub config: Account<'info, StoreConfig>,
}

#[derive(Accounts)]
pub struct UpdateCounts<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(
        mut,
        has_one = admin,
        seeds = [b"credential_store"],
        bump,
    )]
    pub store: Account<'info, CredentialStore>,
}

// ==================== PROGRAM MODULE ====================

#[program]
pub mod credential_store {
    use super::*;

    /// Initialize the credential store
    pub fn initialize_store(
        ctx: Context<InitializeStore>,
        max_credentials: u64,
    ) -> Result<()> {
        let store = &mut ctx.accounts.store;
        store.admin = ctx.accounts.admin.key();
        store.hashes = BTreeMap::new();
        store.id_to_hash = BTreeMap::new();
        store.last_updated = Clock::get()?.unix_timestamp as u64;
        store.total_count = 0;
        store.kyc_count = 0;
        store.aml_count = 0;
        store.both_count = 0;
        store.active_count = 0;
        store.revoked_count = 0;
        store.expired_count = 0;
        store.max_credentials = max_credentials;

        emit!(StoreInitialized {
            timestamp: Clock::get()?.unix_timestamp as u64,
            max_credentials,
        });

        Ok(())
    }

    /// Initialize store configuration
    pub fn initialize_store_config(
        ctx: Context<InitializeConfig>,
        auto_expiry_days: u64,
        max_credentials: u64,
        retention_days: u64,
    ) -> Result<()> {
        let config = &mut ctx.accounts.config;
        config.admin = ctx.accounts.admin.key();
        config.storage_enabled = true;
        config.auto_expiry_days = auto_expiry_days;
        config.max_credentials = max_credentials;
        config.retention_days = retention_days;

        Ok(())
    }

    /// Store a credential hash
    pub fn store_credential(
        ctx: Context<StoreCredential>,
        hash: [u8; 32],
        credential_id: Pubkey,
        credential_type: CredentialType,
        expires_at: Option<u64>,
        algorithm_version: String,
    ) -> Result<()> {
        let store = &mut ctx.accounts.store;

        if store.hashes.contains_key(&hash) {
            return Err(CredentialStoreError::HashAlreadyStored.into());
        }

        require!(
            store.total_count < store.max_credentials,
            CredentialStoreError::MaxCredentialsExceeded
        );

        let now = Clock::get()?.unix_timestamp as u64;
        let entry = CredentialEntry {
            hash,
            credential_id,
            credential_type: credential_type.clone(),
            status: CredentialStatus::Active,
            stored_at: now,
            expires_at,
            algorithm_version,
        };

        store.hashes.insert(hash, entry);
        store.id_to_hash.insert(credential_id, hash);
        store.total_count += 1;

        match credential_type {
            CredentialType::Kyc => store.kyc_count += 1,
            CredentialType::Aml => store.aml_count += 1,
            CredentialType::Both => store.both_count += 1,
        }
        store.active_count += 1;

        store.last_updated = now;

        emit!(CredentialStored {
            hash,
            credential_id,
            timestamp: now,
        });

        Ok(())
    }

    /// Check if credential hash exists
    pub fn check_credential(
        ctx: Context<CheckCredential>,
        hash: [u8; 32],
    ) -> Result<CredentialCheckResponse> {
        let store = &ctx.accounts.store;
        
        if let Some(entry) = store.hashes.get(&hash) {
            Ok(CredentialCheckResponse {
                hash,
                exists: true,
                credential_id: entry.credential_id,
                status: entry.status.clone(),
                credential_type: entry.credential_type.clone(),
                stored_at: entry.stored_at,
                expires_at: entry.expires_at,
            })
        } else {
            Ok(CredentialCheckResponse {
                hash,
                exists: false,
                credential_id: Pubkey::default(),
                status: CredentialStatus::Active,
                credential_type: CredentialType::Both,
                stored_at: 0,
                expires_at: None,
            })
        }
    }

    /// Remove credential from store (admin only)
    pub fn remove_credential(
        ctx: Context<RemoveCredential>,
        hash: [u8; 32],
    ) -> Result<()> {
        let store = &mut ctx.accounts.store;

        if let Some(entry) = store.hashes.remove(&hash) {
            if let Some(id) = store.id_to_hash.get(&entry.credential_id) {
                if *id == hash {
                    store.id_to_hash.remove(&entry.credential_id);
                }
            }
            store.total_count -= 1;

            match entry.status {
                CredentialStatus::Active => store.active_count -= 1,
                CredentialStatus::Revoked => store.revoked_count -= 1,
                CredentialStatus::Expired => store.expired_count -= 1,
            }

            match entry.credential_type {
                CredentialType::Kyc => store.kyc_count -= 1,
                CredentialType::Aml => store.aml_count -= 1,
                CredentialType::Both => store.both_count -= 1,
            }

            store.last_updated = Clock::get()?.unix_timestamp as u64;

            emit!(CredentialRemoved {
                hash,
                timestamp: store.last_updated,
            });
        }

        Ok(())
    }

    /// Update credential status
    pub fn update_credential_status(
        ctx: Context<StoreCredential>,
        hash: [u8; 32],
        new_status: CredentialStatus,
    ) -> Result<()> {
        let store = &mut ctx.accounts.store;

        if let Some(entry) = store.hashes.get_mut(&hash) {
            match entry.status {
                CredentialStatus::Active => store.active_count -= 1,
                CredentialStatus::Revoked => store.revoked_count -= 1,
                CredentialStatus::Expired => store.expired_count -= 1,
            }

            entry.status = new_status.clone();

            match new_status {
                CredentialStatus::Active => store.active_count += 1,
                CredentialStatus::Revoked => store.revoked_count += 1,
                CredentialStatus::Expired => store.expired_count += 1,
            }

            store.last_updated = Clock::get()?.unix_timestamp as u64;

            emit!(CredentialStatusUpdated {
                hash,
                new_status,
                timestamp: store.last_updated,
            });
        }

        Ok(())
    }

    /// Update store configuration
    pub fn update_store_config(
        ctx: Context<UpdateConfig>,
        storage_enabled: bool,
        auto_expiry_days: u64,
    ) -> Result<()> {
        let config = &mut ctx.accounts.config;
        config.storage_enabled = storage_enabled;
        config.auto_expiry_days = auto_expiry_days;

        Ok(())
    }

    /// Get store statistics
    pub fn get_store_stats(
        ctx: Context<CheckCredential>,
    ) -> Result<StoreStats> {
        let store = &ctx.accounts.store;

        Ok(StoreStats {
            total_count: store.total_count,
            kyc_count: store.kyc_count,
            aml_count: store.aml_count,
            both_count: store.both_count,
            active_count: store.active_count,
            revoked_count: store.revoked_count,
            expired_count: store.expired_count,
            max_credentials: store.max_credentials,
            last_updated: store.last_updated,
        })
    }

    /// Bulk import credentials
    pub fn bulk_import_credentials(
        ctx: Context<StoreCredential>,
        entries: Vec<BulkCredentialEntry>,
    ) -> Result<u64> {
        let store = &mut ctx.accounts.store;
        let now = Clock::get()?.unix_timestamp as u64;
        let mut imported_count = 0;

        for entry in entries {
            if store.hashes.contains_key(&entry.hash) {
                continue;
            }

            if store.total_count >= store.max_credentials {
                break;
            }

            let credential_entry = CredentialEntry {
                hash: entry.hash,
                credential_id: entry.credential_id,
                credential_type: entry.credential_type,
                status: CredentialStatus::Active,
                stored_at: now,
                expires_at: entry.expires_at,
                algorithm_version: entry.algorithm_version,
            };

            store.hashes.insert(entry.hash, credential_entry);
            store.id_to_hash.insert(entry.credential_id, entry.hash);
            store.total_count += 1;
            imported_count += 1;

            match entry.credential_type {
                CredentialType::Kyc => store.kyc_count += 1,
                CredentialType::Aml => store.aml_count += 1,
                CredentialType::Both => store.both_count += 1,
            }
            store.active_count += 1;
        }

        store.last_updated = now;

        emit!(CredentialsBulkImported {
            count: imported_count,
            timestamp: now,
        });

        Ok(imported_count)
    }
}

// ==================== ERROR TYPE ====================

#[derive(Error, Debug, Clone)]
pub enum CredentialStoreError {
    #[msg("Storage is currently disabled")]
    StorageDisabled,
    #[msg("Hash already stored")]
    HashAlreadyStored,
    #[msg("Hash not found")]
    HashNotFound,
    #[msg("Max credentials exceeded")]
    MaxCredentialsExceeded,
    #[msg("Admin authorization required")]
    Unauthorized,
    #[msg("Invalid credential type")]
    InvalidCredentialType,
}

// ==================== CONTEXT STRUCTURES (READ-ONLY) ====================

#[derive(Accounts)]
pub struct ReadStore<'info> {
    #[account(constraints = store.key() == Pubkey::find_program_address(&[b"credential_store"], &program_id).0)]
    pub store: Account<'info, CredentialStore>,
}

#[derive(Accounts)]
pub struct ReadConfig<'info> {
    #[account(constraints = config.key() == Pubkey::find_program_address(&[b"store_config"], &program_id).0)]
    pub config: Account<'info, StoreConfig>,
}

// ==================== RESPONSES ====================

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug)]
pub struct CredentialCheckResponse {
    pub hash: [u8; 32],
    pub exists: bool,
    pub credential_id: Pubkey,
    pub status: CredentialStatus,
    pub credential_type: CredentialType,
    pub stored_at: u64,
    pub expires_at: Option<u64>,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug)]
pub struct StoreStats {
    pub total_count: u64,
    pub kyc_count: u64,
    pub aml_count: u64,
    pub both_count: u64,
    pub active_count: u64,
    pub revoked_count: u64,
    pub expired_count: u64,
    pub max_credentials: u64,
    pub last_updated: u64,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug)]
pub struct BulkCredentialEntry {
    pub hash: [u8; 32],
    pub credential_id: Pubkey,
    pub credential_type: CredentialType,
    pub expires_at: Option<u64>,
    pub algorithm_version: String,
}

// ==================== EVENTS ====================

#[event]
pub struct StoreInitialized {
    pub timestamp: u64,
    pub max_credentials: u64,
}

#[event]
pub struct CredentialStored {
    pub hash: [u8; 32],
    pub credential_id: Pubkey,
    pub timestamp: u64,
}

#[event]
pub struct CredentialRemoved {
    pub hash: [u8; 32],
    pub timestamp: u64,
}

#[event]
pub struct CredentialStatusUpdated {
    pub hash: [u8; 32],
    pub new_status: CredentialStatus,
    pub timestamp: u64,
}

#[event]
pub struct CredentialsBulkImported {
    pub count: u64,
    pub timestamp: u64,
}
