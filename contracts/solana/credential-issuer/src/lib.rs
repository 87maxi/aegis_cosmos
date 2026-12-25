//! # AEGIS Credential Issuer (Solana)
//!
//! Módulo para emisión de credenciales firmadas AML/KYC

#![allow(clippy::all)]

use anchor_lang::prelude::*;

declare_id!("CREDENTIAL_ISSUER_ID_PLACEHOLDER");

/// Tipo de credencial
#[derive(AccountSerialize, AccountDeserialize, Clone, Debug, PartialEq)]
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
#[derive(AccountSerialize, AccountDeserialize, Clone, Debug, PartialEq)]
pub enum CredentialStatus {
    Pending,
    Verified,
    Revoked,
    Expired,
}

impl Default for CredentialStatus {
    fn default() -> Self {
        CredentialStatus::Pending
    }
}

/// Credencial emitida
#[account]
#[derive(Debug)]
pub struct Credential {
    /// DID del usuario (hash de 32 bytes)
    pub user_did: [u8; 32],
    /// Hash de la credencial
    pub credential_hash: [u8; 32],
    /// Tipo de credencial
    pub credential_type: CredentialType,
    /// Status de la credencial
    pub status: CredentialStatus,
    /// Timestamp de emisión
    pub issued_at: u64,
    /// Timestamp de expiración (opcional)
    pub expires_at: Option<u64>,
    /// Versión del algoritmo usado
    pub algorithm_version: String,
}

/// Configuración del emisor
#[account]
#[derive(Debug)]
pub struct IssuerConfig {
    /// Admin del emisor
    pub admin: Pubkey,
    /// Threshold para emitir credenciales
    pub issuance_threshold: u8,
    /// Default expiration days
    pub default_expiration_days: u64,
    /// Algoritmo por defecto
    pub default_algorithm_version: String,
    /// Estado de emisión (pausado/activo)
    pub issuance_paused: bool,
}

/// Parámetros para emitir credencial
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug)]
pub struct IssueCredentialParams {
    pub user_did: [u8; 32],
    pub credential_hash: [u8; 32],
    pub credential_type: CredentialType,
    pub expires_at: Option<u64>,
    pub algorithm_version: String,
}

/// Parámetros para verificar credencial
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug)]
pub struct VerifyCredentialParams {
    pub credential_id: Pubkey,
}

/// Parámetros para revocar credencial
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug)]
pub struct RevokeCredentialParams {
    pub credential_id: Pubkey,
    pub reason: String,
}

// ==================== CONTEXT STRUCTURES ====================

#[derive(Accounts)]
pub struct InitializeConfig<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(
        init,
        payer = admin,
        space = 8 + 8 + 1 + 8 + 32 + 1,
        seeds = [b"config"],
        bump,
    )]
    pub config: Account<'info, IssuerConfig>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(params: IssueCredentialParams)]
pub struct IssueCredential<'info> {
    #[account(mut)]
    pub issuer: Signer<'info>,
    #[account(
        init,
        payer = issuer,
        space = 8 + 32 + 32 + 1 + 1 + 8 + 8 + 32 + 1,
        seeds = [b"credential", issuer.key().as_ref()],
        bump,
    )]
    pub credential: Account<'info, Credential>,
    #[account(
        seeds = [b"config"],
        bump,
    )]
    pub config: Account<'info, IssuerConfig>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct VerifyCredential<'info> {
    #[account(mut)]
    pub credential: Account<'info, Credential>,
    pub verifier: Signer<'info>,
}

#[derive(Accounts)]
pub struct RevokeCredential<'info> {
    #[account(mut)]
    pub credential: Account<'info, Credential>,
    pub revoker: Signer<'info>,
}

#[derive(Accounts)]
pub struct UpdateAlgorithm<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(
        mut,
        has_one = admin,
        seeds = [b"config"],
        bump,
    )]
    pub config: Account<'info, IssuerConfig>,
}

#[derive(Accounts)]
pub struct Configure<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(
        mut,
        has_one = admin,
        seeds = [b"config"],
        bump,
    )]
    pub config: Account<'info, IssuerConfig>,
}

// ==================== PROGRAM MODULE ====================

#[program]
pub mod credential_issuer {
    use super::*;

    /// Initialize the issuer configuration
    pub fn initialize_config(
        ctx: Context<InitializeConfig>,
        issuance_threshold: u8,
        default_expiration_days: u64,
        algorithm_version: String,
    ) -> Result<()> {
        let config = &mut ctx.accounts.config;
        config.admin = ctx.accounts.admin.key();
        config.issuance_threshold = issuance_threshold;
        config.default_expiration_days = default_expiration_days;
        config.default_algorithm_version = algorithm_version;
        config.issuance_paused = false;

        emit_credential!(CredentialIssuerInitialized {
            timestamp: Clock::get()?.unix_timestamp as u64,
            algorithm_version: config.default_algorithm_version.clone(),
        });

        Ok(())
    }

    /// Issue a new credential
    pub fn issue_credential(
        ctx: Context<IssueCredential>,
        params: IssueCredentialParams,
    ) -> Result<()> {
        let config = ctx.accounts.config.clone();
        require!(
            !config.issuance_paused,
            CredentialIssuerError::IssuancePaused
        );

        require!(
            params.algorithm_version.len() <= 32,
            CredentialIssuerError::AlgorithmVersionTooLong
        );

        let credential = &mut ctx.accounts.credential;
        credential.user_did = params.user_did;
        credential.credential_hash = params.credential_hash;
        credential.credential_type = params.credential_type;
        credential.status = CredentialStatus::Pending;
        credential.issued_at = Clock::get()?.unix_timestamp as u64;
        credential.expires_at = params.expires_at;
        credential.algorithm_version = params.algorithm_version;

        emit_credential_issued(ctx.accounts.credential.key(), &params);

        Ok(())
    }

    /// Verify a credential
    pub fn verify_credential(ctx: Context<VerifyCredential>) -> Result<()> {
        let credential = &mut ctx.accounts.credential;
        
        require!(
            credential.status == CredentialStatus::Pending,
            CredentialIssuerError::CredentialNotPending
        );

        credential.status = CredentialStatus::Verified;
        
        emit_credential_verified(credential.key(), credential.user_did);

        Ok(())
    }

    /// Revoke a credential
    pub fn revoke_credential(ctx: Context<RevokeCredential>) -> Result<()> {
        let credential = &mut ctx.accounts.credential;
        
        require!(
            credential.status == CredentialStatus::Verified,
            CredentialIssuerError::CredentialNotVerified
        );

        credential.status = CredentialStatus::Revoked;
        
        emit_credential_revoked(credential.key(), credential.user_did);

        Ok(())
    }

    /// Update algorithm version (admin only)
    pub fn update_algorithm_version(
        ctx: Context<UpdateAlgorithm>,
        new_version: String,
    ) -> Result<()> {
        let config = &mut ctx.accounts.config;
        
        require!(
            new_version.len() <= 32,
            CredentialIssuerError::AlgorithmVersionTooLong
        );
        
        config.default_algorithm_version = new_version;
        
        Ok(())
    }

    /// Pause credential issuance (admin only)
    pub fn pause_issuance(ctx: Context<Configure>, paused: bool) -> Result<()> {
        let config = &mut ctx.accounts.config;
        
        config.issuance_paused = paused;
        
        Ok(())
    }
}

// ==================== ERROR TYPE ====================

#[derive(Error, Debug, Clone)]
pub enum CredentialIssuerError {
    #[msg("Unauthorized to perform this action")]
    Unauthorized,
    #[msg("Algorithm version string too long")]
    AlgorithmVersionTooLong,
    #[msg("Credential is not in pending state")]
    CredentialNotPending,
    #[msg("Credential is not in verified state")]
    CredentialNotVerified,
    #[msg("Credential issuance is paused")]
    IssuancePaused,
}

// ==================== EVENTS ====================

#[event]
pub struct CredentialIssued {
    pub credential_id: Pubkey,
    pub user_did: [u8; 32],
    pub credential_type: CredentialType,
    pub timestamp: u64,
}

#[event]
pub struct CredentialVerified {
    pub credential_id: Pubkey,
    pub user_did: [u8; 32],
    pub timestamp: u64,
}

#[event]
pub struct CredentialRevoked {
    pub credential_id: Pubkey,
    pub user_did: [u8; 32],
    pub timestamp: u64,
}

#[event]
pub struct CredentialIssuerInitialized {
    pub timestamp: u64,
    pub algorithm_version: String,
}
