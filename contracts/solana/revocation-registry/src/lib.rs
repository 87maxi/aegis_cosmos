//! # AEGIS Revocation Registry
//!
//! Registro para revocar credenciales

#![allow(clippy::all)]

use anchor_lang::prelude::*;

declare_id!("REVOCATION_REGISTRY_ID_PLACEHOLDER");

/// Razón de revocación
#[derive(AccountSerialize, AccountDeserialize, Clone, Debug, PartialEq)]
pub enum RevocationReason {
    UserRequest,
    ComplianceIssue,
    AmlMatch,
    KycExpired,
    DuplicateCredential,
    FraudSuspected,
    SystemError,
    Other,
}

impl Default for RevocationReason {
    fn default() -> Self {
        RevocationReason::Other
    }
}

/// Entry de revocación
#[account]
#[derive(Debug)]
pub struct RevocationEntry {
    /// ID de la credencial
    pub credential_id: Pubkey,
    /// Hash de la credencial
    pub credential_hash: [u8; 32],
    /// Razón de revocación
    pub revocation_reason: RevocationReason,
    /// Hash de la razón (opcional, para privacidad)
    pub reason_hash: Option<[u8; 32]>,
    /// Quien revocó
    pub revoked_by: Pubkey,
    /// Timestamp de revocación
    pub revoked_at: u64,
    /// Timestamp de expiración (opcional, para periodo de gracia)
    pub expires_at: Option<u64>,
    /// Status (active, under_review, lifted)
    pub status: RevocationStatus,
    /// Notas (hash de metadatos)
    pub notes_hash: Option<[u8; 32]>,
}

/// Status de revocación
#[derive(AccountSerialize, AccountDeserialize, Clone, Debug, PartialEq)]
pub enum RevocationStatus {
    Active,
    UnderReview,
    Lifted,
}

impl Default for RevocationStatus {
    fn default() -> Self {
        RevocationStatus::Active
    }
}

/// Registry principal de revocaciones
#[account]
#[derive(Debug)]
pub struct RevocationRegistry {
    /// Admin del registry
    pub admin: Pubkey,
    /// Revocaciones activas
    pub revocations: BTreeMap<Pubkey, RevocationEntry>,
    /// Mapeo de credential_id a revocación
    pub id_to_revocation: BTreeMap<Pubkey, Pubkey>,
    /// Timestamp de última actualización
    pub last_updated: u64,
    /// Total de revocaciones
    pub total_count: u64,
    /// Count por razón
    pub user_request_count: u64,
    pub compliance_issue_count: u64,
    pub aml_match_count: u64,
    pub kyc_expired_count: u64,
    pub duplicate_count: u64,
    pub fraud_count: u64,
    pub system_error_count: u64,
    pub other_count: u64,
    /// Count por status
    pub active_count: u64,
    pub under_review_count: u64,
    pub lifted_count: u64,
}

/// Configuración del registry
#[account]
#[derive(Debug)]
pub struct RegistryConfig {
    /// Admin
    pub admin: Pubkey,
    /// Habilitar revocaciones
    pub revocations_enabled: bool,
    /// Periodo de gracia para revisión (horas)
    pub review_grace_period_hours: u64,
    /// Retención de registros (años)
    pub record_retention_years: u64,
    /// Notificar sobre revocaciones
    pub notify_on_revocation: bool,
}

// ==================== CONTEXT STRUCTURES ====================

#[derive(Accounts)]
pub struct InitializeRegistry<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(
        init,
        payer = admin,
        space = 8 + 32 + BTreeMap::<Pubkey, RevocationEntry>::space(100000)
            + BTreeMap::<Pubkey, Pubkey>::space(100000),
        seeds = [b"revocation_registry"],
        bump,
    )]
    pub registry: Account<'info, RevocationRegistry>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct InitializeConfig<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(
        init,
        payer = admin,
        space = 8 + 32 + 1 + 1 + 1 + 8 + 8,
        seeds = [b"registry_config"],
        bump,
    )]
    pub config: Account<'info, RegistryConfig>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct RevokeCredential<'info> {
    #[account(mut)]
    pub revoker: Signer<'info>,
    #[account(
        mut,
        constraints = registry.revocations_enabled,
        constraints = registry.admin == revoker.key(),
        seeds = [b"revocation_registry"],
        bump,
    )]
    pub registry: Account<'info, RevocationRegistry>,
}

#[derive(Accounts)]
pub struct CheckRevocation<'info> {
    pub registry: Account<'info, RevocationRegistry>,
}

#[derive(Accounts)]
pub struct LiftRevocation<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(
        mut,
        has_one = admin,
        constraints = registry.admin == admin.key(),
        seeds = [b"revocation_registry"],
        bump,
    )]
    pub registry: Account<'info, RevocationRegistry>,
}

#[derive(Accounts)]
pub struct UpdateConfig<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(
        mut,
        has_one = admin,
        constraints = config.admin == admin.key(),
        seeds = [b"registry_config"],
        bump,
    )]
    pub config: Account<'info, RegistryConfig>,
}

#[derive(Accounts)]
pub struct ReadRegistry<'info> {
    #[account(constraints = registry.key() == Pubkey::find_program_address(&[b"revocation_registry"], &program_id).0)]
    pub registry: Account<'info, RevocationRegistry>,
}

#[derive(Accounts)]
pub struct ReadConfig<'info> {
    #[account(constraints = config.key() == Pubkey::find_program_address(&[b"registry_config"], &program_id).0)]
    pub config: Account<'info, RegistryConfig>,
}

// ==================== PROGRAM MODULE ====================

#[program]
pub mod revocation_registry {
    use super::*;

    /// Initialize the revocation registry
    pub fn initialize_registry(ctx: Context<InitializeRegistry>) -> Result<()> {
        let registry = &mut ctx.accounts.registry;
        registry.admin = ctx.accounts.admin.key();
        registry.revocations = BTreeMap::new();
        registry.id_to_revocation = BTreeMap::new();
        registry.last_updated = Clock::get()?.unix_timestamp as u64;
        registry.total_count = 0;
        registry.user_request_count = 0;
        registry.compliance_issue_count = 0;
        registry.aml_match_count = 0;
        registry.kyc_expired_count = 0;
        registry.duplicate_count = 0;
        registry.fraud_count = 0;
        registry.system_error_count = 0;
        registry.other_count = 0;
        registry.active_count = 0;
        registry.under_review_count = 0;
        registry.lifted_count = 0;

        emit!(RegistryInitialized {
            timestamp: Clock::get()?.unix_timestamp as u64,
        });

        Ok(())
    }

    /// Initialize registry configuration
    pub fn initialize_registry_config(
        ctx: Context<InitializeConfig>,
        review_grace_period_hours: u64,
        record_retention_years: u64,
        notify_on_revocation: bool,
    ) -> Result<()> {
        let config = &mut ctx.accounts.config;
        config.admin = ctx.accounts.admin.key();
        config.revocations_enabled = true;
        config.review_grace_period_hours = review_grace_period_hours;
        config.record_retention_years = record_retention_years;
        config.notify_on_revocation = notify_on_revocation;

        Ok(())
    }

    /// Revoke a credential
    pub fn revoke_credential(
        ctx: Context<RevokeCredential>,
        credential_id: Pubkey,
        credential_hash: [u8; 32],
        revocation_reason: RevocationReason,
        reason_hash: Option<[u8; 32]>,
        expires_at: Option<u64>,
        notes_hash: Option<[u8; 32]>,
    ) -> Result<()> {
        let registry = &mut ctx.accounts.registry;
        let now = Clock::get()?.unix_timestamp as u64;

        // Check if already revoked
        if registry.revocations.contains_key(&credential_id) {
            return Err(RevocationRegistryError::AlreadyRevoked.into());
        }

        let entry = RevocationEntry {
            credential_id,
            credential_hash,
            revocation_reason: revocation_reason.clone(),
            reason_hash,
            revoked_by: ctx.accounts.revoker.key(),
            revoked_at: now,
            expires_at,
            status: RevocationStatus::Active,
            notes_hash,
        };

        registry.revocations.insert(credential_id, entry);
        registry.id_to_revocation.insert(credential_id, credential_id);
        registry.total_count += 1;

        // Update reason counts
        match revocation_reason {
            RevocationReason::UserRequest => registry.user_request_count += 1,
            RevocationReason::ComplianceIssue => registry.compliance_issue_count += 1,
            RevocationReason::AmlMatch => registry.aml_match_count += 1,
            RevocationReason::KycExpired => registry.kyc_expired_count += 1,
            RevocationReason::DuplicateCredential => registry.duplicate_count += 1,
            RevocationReason::FraudSuspected => registry.fraud_count += 1,
            RevocationReason::SystemError => registry.system_error_count += 1,
            RevocationReason::Other => registry.other_count += 1,
        }
        registry.active_count += 1;

        registry.last_updated = now;

        emit!(CredentialRevoked {
            credential_id,
            revocation_reason,
            revoked_by: ctx.accounts.revoker.key(),
            timestamp: now,
        });

        Ok(())
    }

    /// Check if credential is revoked
    pub fn check_revocation(
        ctx: Context<CheckRevocation>,
        credential_id: Pubkey,
    ) -> Result<RevocationCheckResponse> {
        let registry = &ctx.accounts.registry;

        if let Some(entry) = registry.revocations.get(&credential_id) {
            Ok(RevocationCheckResponse {
                is_revoked: entry.status == RevocationStatus::Active,
                entry: Some(entry.clone()),
            })
        } else {
            Ok(RevocationCheckResponse {
                is_revoked: false,
                entry: None,
            })
        }
    }

    /// Lift a revocation (admin only)
    pub fn lift_revocation(
        ctx: Context<LiftRevocation>,
        credential_id: Pubkey,
    ) -> Result<()> {
        let registry = &mut ctx.accounts.registry;

        if let Some(entry) = registry.revocations.get_mut(&credential_id) {
            // Update status count
            match entry.status {
                RevocationStatus::Active => registry.active_count -= 1,
                RevocationStatus::UnderReview => registry.under_review_count -= 1,
                RevocationStatus::Lifted => registry.lifted_count -= 1,
            }

            entry.status = RevocationStatus::Lifted;

            // Update new status count
            registry.lifted_count += 1;

            registry.last_updated = Clock::get()?.unix_timestamp as u64;

            emit!(RevocationLifted {
                credential_id,
                timestamp: registry.last_updated,
            });
        }

        Ok(())
    }

    /// Put a revocation under review
    pub fn put_under_review(
        ctx: Context<LiftRevocation>,
        credential_id: Pubkey,
        review_notes: Option<[u8; 32]>,
    ) -> Result<()> {
        let registry = &mut ctx.accounts.registry;

        if let Some(entry) = registry.revocations.get_mut(&credential_id) {
            // Update status count
            match entry.status {
                RevocationStatus::Active => registry.active_count -= 1,
                RevocationStatus::UnderReview => registry.under_review_count -= 1,
                RevocationStatus::Lifted => registry.lifted_count -= 1,
            }

            if let Some(notes) = review_notes {
                entry.notes_hash = Some(notes);
            }
            entry.status = RevocationStatus::UnderReview;

            // Update new status count
            registry.under_review_count += 1;

            registry.last_updated = Clock::get()?.unix_timestamp as u64;

            emit!(RevocationUnderReview {
                credential_id,
                timestamp: registry.last_updated,
            });
        }

        Ok(())
    }

    /// Update registry configuration
    pub fn update_registry_config(
        ctx: Context<UpdateConfig>,
        revocations_enabled: bool,
        review_grace_period_hours: u64,
    ) -> Result<()> {
        let config = &mut ctx.accounts.config;
        config.revocations_enabled = revocations_enabled;
        config.review_grace_period_hours = review_grace_period_hours;

        Ok(())
    }

    /// Get registry statistics
    pub fn get_registry_stats(
        ctx: Context<ReadRegistry>,
    ) -> Result<RegistryStats> {
        let registry = &ctx.accounts.registry;

        Ok(RegistryStats {
            total_count: registry.total_count,
            user_request_count: registry.user_request_count,
            compliance_issue_count: registry.compliance_issue_count,
            aml_match_count: registry.aml_match_count,
            kyc_expired_count: registry.kyc_expired_count,
            duplicate_count: registry.duplicate_count,
            fraud_count: registry.fraud_count,
            system_error_count: registry.system_error_count,
            other_count: registry.other_count,
            active_count: registry.active_count,
            under_review_count: registry.under_review_count,
            lifted_count: registry.lifted_count,
            last_updated: registry.last_updated,
        })
    }
}

// ==================== ERROR TYPE ====================

#[derive(Error, Debug, Clone)]
pub enum RevocationRegistryError {
    #[msg("Revocations are currently disabled")]
    RevocationsDisabled,
    #[msg("Credential already revoked")]
    AlreadyRevoked,
    #[msg("Credential not found")]
    CredentialNotFound,
    #[msg("Admin authorization required")]
    Unauthorized,
    #[msg("Cannot lift non-active revocation")]
    CannotLift,
}

// ==================== RESPONSES ====================

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug)]
pub struct RevocationCheckResponse {
    pub is_revoked: bool,
    pub entry: Option<RevocationEntry>,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug)]
pub struct RegistryStats {
    pub total_count: u64,
    pub user_request_count: u64,
    pub compliance_issue_count: u64,
    pub aml_match_count: u64,
    pub kyc_expired_count: u64,
    pub duplicate_count: u64,
    pub fraud_count: u64,
    pub system_error_count: u64,
    pub other_count: u64,
    pub active_count: u64,
    pub under_review_count: u64,
    pub lifted_count: u64,
    pub last_updated: u64,
}

// ==================== EVENTS ====================

#[event]
pub struct RegistryInitialized {
    pub timestamp: u64,
}

#[event]
pub struct CredentialRevoked {
    pub credential_id: Pubkey,
    pub revocation_reason: RevocationReason,
    pub revoked_by: Pubkey,
    pub timestamp: u64,
}

#[event]
pub struct RevocationLifted {
    pub credential_id: Pubkey,
    pub timestamp: u64,
}

#[event]
pub struct RevocationUnderReview {
    pub credential_id: Pubkey,
    pub timestamp: u64,
}
