//! # AEGIS AML Screening
//!
//! Módulo para screening AML contra listas OFAC/UN/EU

#![allow(clippy::all)]

use anchor_lang::prelude::*;
use std::collections::BTreeMap;

declare_id!("AML_SCREENING_ID_PLACEHOLDER");

/// Nivel de riesgo
#[derive(Clone, Debug, PartialEq, Eq, AnchorSerialize, AnchorDeserialize)]
pub enum RiskLevel {
    Low,
    Medium,
    High,
    Critical,
}

impl Default for RiskLevel {
    fn default() -> Self {
        RiskLevel::Low
    }
}

/// Listas de screening
#[derive(Clone, Debug, PartialEq, Eq, AnchorSerialize, AnchorDeserialize)]
pub enum WatchListSource {
    Ofac,
    Un,
    Eu,
    Hlc,
    Custom,
}

impl Default for WatchListSource {
    fn default() -> Self {
        WatchListSource::Ofac
    }
}

/// Status de entry en watchlist
#[derive(Clone, Debug, PartialEq, Eq, AnchorSerialize, AnchorDeserialize)]
pub enum WatchlistStatus {
    Active,
    Reviewed,
    Removed,
}

impl Default for WatchlistStatus {
    fn default() -> Self {
        WatchlistStatus::Active
    }
}

/// Entry de watchlist
#[account]
#[derive(Debug)]
pub struct WatchlistEntry {
    /// Pubkey en la lista
    pub address: Pubkey,
    /// Fuente de la lista
    pub source: WatchListSource,
    /// Nivel de riesgo
    pub risk_level: RiskLevel,
    /// Fecha de adición
    pub added_at: u64,
    /// Razón de inclusión (opcional, hash)
    pub reason_hash: Option<[u8; 32]>,
    /// Estado (active, reviewed, removed)
    pub status: WatchlistStatus,
}

/// Watchlist principal (OFAC/UN/EU)
#[account]
#[derive(Debug)]
pub struct AmlWatchlist {
    /// Admin del módulo
    pub admin: Pubkey,
    /// Addresses en watchlist
    pub addresses: BTreeMap<Pubkey, WatchlistEntry>,
    /// Timestamp de última actualización
    pub last_updated: u64,
    /// Total de addresses
    pub total_count: u64,
    /// Count por fuente
    pub ofac_count: u64,
    pub un_count: u64,
    pub eu_count: u64,
    pub hlc_count: u64,
    pub custom_count: u64,
    /// Threshold para riesgo medio
    pub medium_risk_threshold: u8,
    /// Threshold para riesgo alto
    pub high_risk_threshold: u8,
}

/// Configuración del screening
#[account]
#[derive(Debug)]
pub struct ScreeningConfig {
    /// Admin
    pub admin: Pubkey,
    /// Habilitar screening
    pub screening_enabled: bool,
    /// Default risk level para nuevos
    pub default_risk_level: RiskLevel,
    /// Auto-flag addresses sospechosas
    pub auto_flag_suspicious: bool,
    /// Intervalo de actualización automática (horas)
    pub auto_update_interval_hours: u64,
}

/// Parámetros de screening
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug)]
pub struct ScreeningParams {
    pub address: Pubkey,
    pub check_sources: Vec<WatchListSource>,
    pub include_historical: bool,
}

/// Resultado de screening
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug)]
pub struct ScreeningResult {
    pub address: Pubkey,
    pub is_compliant: bool,
    pub risk_level: RiskLevel,
    pub matches: Vec<MatchInfo>,
    pub sources_checked: Vec<WatchListSource>,
    pub timestamp: u64,
}

/// Info de coincidencia
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug)]
pub struct MatchInfo {
    pub source: WatchListSource,
    pub risk_level: RiskLevel,
    pub added_at: u64,
    pub reason_hash: Option<[u8; 32]>,
}

// ==================== CONTEXT STRUCTURES ====================

#[derive(Accounts)]
pub struct InitializeWatchlist<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(
        init,
        payer = admin,
        space = 8 + 32 + BTreeMap::<Pubkey, WatchlistEntry>::space(10000),
        seeds = [b"watchlist"],
        bump,
    )]
    pub watchlist: Account<'info, AmlWatchlist>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct InitializeConfig<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(
        init,
        payer = admin,
        space = 8 + 32 + 1 + 1 + 1 + 1 + 8,
        seeds = [b"screening_config"],
        bump,
    )]
    pub config: Account<'info, ScreeningConfig>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct CheckAml<'info> {
    #[account(mut)]
    pub requester: Signer<'info>,
    #[account(mut)]
    pub watchlist: Account<'info, AmlWatchlist>,
    pub screening_config: Account<'info, ScreeningConfig>,
}

#[derive(Accounts)]
pub struct AddAddress<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(
        mut,
        has_one = admin,
        seeds = [b"watchlist"],
        bump,
    )]
    pub watchlist: Account<'info, AmlWatchlist>,
}

#[derive(Accounts)]
pub struct UpdateWatchlist<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(
        mut,
        has_one = admin,
        seeds = [b"watchlist"],
        bump,
    )]
    pub watchlist: Account<'info, AmlWatchlist>,
}

#[derive(Accounts)]
pub struct UpdateConfig<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(
        mut,
        has_one = admin,
        seeds = [b"screening_config"],
        bump,
    )]
    pub config: Account<'info, ScreeningConfig>,
}

#[derive(Accounts)]
pub struct RemoveAddress<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(
        mut,
        has_one = admin,
        seeds = [b"watchlist"],
        bump,
    )]
    pub watchlist: Account<'info, AmlWatchlist>,
}

#[derive(Accounts)]
pub struct UpdateCounts<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(
        mut,
        has_one = admin,
        seeds = [b"watchlist"],
        bump,
    )]
    pub watchlist: Account<'info, AmlWatchlist>,
}

// ==================== PROGRAM MODULE ====================

#[program]
pub mod aml_screening {
    use super::*;

    /// Initialize the watchlist
    pub fn initialize_watchlist(
        ctx: Context<InitializeWatchlist>,
        medium_risk_threshold: u8,
        high_risk_threshold: u8,
    ) -> Result<()> {
        let watchlist = &mut ctx.accounts.watchlist;
        watchlist.admin = ctx.accounts.admin.key();
        watchlist.addresses = BTreeMap::new();
        watchlist.last_updated = Clock::get()?.unix_timestamp as u64;
        watchlist.total_count = 0;
        watchlist.ofac_count = 0;
        watchlist.un_count = 0;
        watchlist.eu_count = 0;
        watchlist.hlc_count = 0;
        watchlist.custom_count = 0;
        watchlist.medium_risk_threshold = medium_risk_threshold;
        watchlist.high_risk_threshold = high_risk_threshold;

        emit!(WatchlistInitialized {
            timestamp: Clock::get()?.unix_timestamp as u64,
        });

        Ok(())
    }

    /// Initialize screening configuration
    pub fn initialize_screening_config(
        ctx: Context<InitializeConfig>,
        default_risk_level: RiskLevel,
        auto_flag_suspicious: bool,
        auto_update_interval_hours: u64,
    ) -> Result<()> {
        let config = &mut ctx.accounts.config;
        config.admin = ctx.accounts.admin.key();
        config.screening_enabled = true;
        config.default_risk_level = default_risk_level;
        config.auto_flag_suspicious = auto_flag_suspicious;
        config.auto_update_interval_hours = auto_update_interval_hours;

        Ok(())
    }

    /// Check AML status for an address
    pub fn check_aml(
        ctx: Context<CheckAml>,
        address: Pubkey,
        check_sources: Vec<WatchListSource>,
    ) -> Result<AmlCheckResponse> {
        require!(
            ctx.accounts.screening_config.screening_enabled,
            AmlScreeningError::ScreeningDisabled
        );

        let watchlist = &ctx.accounts.watchlist;
        let matches = Vec::new();
        
        // Check against watchlist
        for source in &check_sources {
            if let Some(entry) = watchlist.addresses.get(&address) {
                if &entry.source == source && entry.status == WatchlistStatus::Active {
                    matches.push(MatchInfo {
                        source: entry.source.clone(),
                        risk_level: entry.risk_level.clone(),
                        added_at: entry.added_at,
                        reason_hash: entry.reason_hash,
                    });
                }
            }
        }

        // Determine compliance and risk level
        let is_compliant = matches.is_empty();
        let risk_level = if matches.is_empty() {
            ctx.accounts.screening_config.default_risk_level.clone()
        } else {
            let highest_risk = matches.iter()
                .max_by_key(|m| match m.risk_level {
                    RiskLevel::Low => 0,
                    RiskLevel::Medium => 1,
                    RiskLevel::High => 2,
                    RiskLevel::Critical => 3,
                })
                .map(|m| m.risk_level.clone())
                .unwrap_or(RiskLevel::Low);
            highest_risk
        };

        let result = AmlCheckResponse {
            address,
            is_compliant,
            risk_level,
            matches,
            sources_checked: check_sources,
            timestamp: Clock::get()?.unix_timestamp as u64,
        };

        emit!(AmlCheckPerformed {
            address,
            is_compliant: result.is_compliant,
            risk_level: result.risk_level.clone(),
            timestamp: result.timestamp,
        });

        Ok(result)
    }

    /// Add address to watchlist
    pub fn add_address(
        ctx: Context<AddAddress>,
        address: Pubkey,
        source: WatchListSource,
        risk_level: RiskLevel,
        reason_hash: Option<[u8; 32]>,
    ) -> Result<()> {
        let watchlist = &mut ctx.accounts.watchlist;
        let now = Clock::get()?.unix_timestamp as u64;

        if watchlist.addresses.contains_key(&address) {
            return Err(AmlScreeningError::AddressAlreadyExists.into());
        }

        let entry = WatchlistEntry {
            address,
            source: source.clone(),
            risk_level: risk_level.clone(),
            added_at: now,
            reason_hash,
            status: WatchlistStatus::Active,
        };

        watchlist.addresses.insert(address, entry);
        watchlist.total_count += 1;
        
        match source {
            WatchListSource::Ofac => watchlist.ofac_count += 1,
            WatchListSource::Un => watchlist.un_count += 1,
            WatchListSource::Eu => watchlist.eu_count += 1,
            WatchListSource::Hlc => watchlist.hlc_count += 1,
            WatchListSource::Custom => watchlist.custom_count += 1,
        }

        watchlist.last_updated = now;

        emit!(AddressAddedToWatchlist {
            address,
            source: source.clone(),
            risk_level: risk_level.clone(),
            timestamp: now,
        });

        Ok(())
    }

    /// Update watchlist entries
    pub fn update_watchlist(
        ctx: Context<UpdateWatchlist>,
        addresses: Vec<Pubkey>,
        action: WatchlistAction,
    ) -> Result<()> {
        let watchlist = &mut ctx.accounts.watchlist;
        let now = Clock::get()?.unix_timestamp as u64;

        for address in addresses {
            if let Some(entry) = watchlist.addresses.get_mut(&address) {
                match action {
                    WatchlistAction::FlagForReview => {
                        entry.status = WatchlistStatus::Reviewed;
                    }
                    WatchlistAction::Remove => {
                        watchlist.addresses.remove(&address);
                        watchlist.total_count = watchlist.addresses.len() as u64;
                        match entry.source {
                            WatchListSource::Ofac => watchlist.ofac_count -= 1,
                            WatchListSource::Un => watchlist.un_count -= 1,
                            WatchListSource::Eu => watchlist.eu_count -= 1,
                            WatchListSource::Hlc => watchlist.hlc_count -= 1,
                            WatchListSource::Custom => watchlist.custom_count -= 1,
                        }
                    }
                }
            }
        }

        watchlist.last_updated = now;

        Ok(())
    }

    /// Remove address from watchlist
    pub fn remove_address(
        ctx: Context<RemoveAddress>,
        address: Pubkey,
    ) -> Result<()> {
        let watchlist = &mut ctx.accounts.watchlist;

        if let Some(entry) = watchlist.addresses.remove(&address) {
            watchlist.total_count -= 1;
            let now = Clock::get()?.unix_timestamp as u64;

            match entry.source {
                WatchListSource::Ofac => watchlist.ofac_count -= 1,
                WatchListSource::Un => watchlist.un_count -= 1,
                WatchListSource::Eu => watchlist.eu_count -= 1,
                WatchListSource::Hlc => watchlist.hlc_count -= 1,
                WatchListSource::Custom => watchlist.custom_count -= 1,
            }

            watchlist.last_updated = now;

            emit!(AddressRemovedFromWatchlist {
                address,
                timestamp: now,
            });
        }

        Ok(())
    }

    /// Update screening configuration
    pub fn update_screening_config(
        ctx: Context<UpdateConfig>,
        screening_enabled: bool,
        default_risk_level: RiskLevel,
        auto_flag_suspicious: bool,
    ) -> Result<()> {
        let config = &mut ctx.accounts.config;
        config.screening_enabled = screening_enabled;
        config.default_risk_level = default_risk_level;
        config.auto_flag_suspicious = auto_flag_suspicious;

        Ok(())
    }

    /// Bulk update watchlist
    pub fn bulk_update_watchlist(
        ctx: Context<UpdateWatchlist>,
        entries: Vec<WatchlistUpdateEntry>,
    ) -> Result<u64> {
        let watchlist = &mut ctx.accounts.watchlist;
        let mut updated_count = 0;
        let now = Clock::get()?.unix_timestamp as u64;

        for entry in entries {
            if watchlist.addresses.contains_key(&entry.address) {
                if let Some(entry_mut) = watchlist.addresses.get_mut(&entry.address) {
                    if let Some(ref reason) = entry.reason_hash {
                        entry_mut.reason_hash = Some(*reason);
                    }
                    entry_mut.status = entry.new_status;
                    updated_count += 1;
                }
            } else {
                let watchlist_entry = WatchlistEntry {
                    address: entry.address,
                    source: entry.source,
                    risk_level: entry.risk_level,
                    added_at: now,
                    reason_hash: entry.reason_hash,
                    status: entry.new_status,
                };
                watchlist.addresses.insert(entry.address, watchlist_entry);
                watchlist.total_count += 1;
                updated_count += 1;
            }
        }

        watchlist.last_updated = now;
        Ok(updated_count)
    }

    /// Get watchlist statistics
    pub fn get_watchlist_stats(
        ctx: Context<ReadWatchlist>,
    ) -> Result<WatchlistStats> {
        let watchlist = &ctx.accounts.watchlist;

        Ok(WatchlistStats {
            total_addresses: watchlist.total_count,
            ofac_count: watchlist.ofac_count,
            un_count: watchlist.un_count,
            eu_count: watchlist.eu_count,
            hlc_count: watchlist.hlc_count,
            custom_count: watchlist.custom_count,
            last_updated: watchlist.last_updated,
        })
    }
}

// ==================== ERROR TYPE ====================

#[derive(Error, Debug, Clone)]
pub enum AmlScreeningError {
    #[msg("Screening is currently disabled")]
    ScreeningDisabled,
    #[msg("Address already exists in watchlist")]
    AddressAlreadyExists,
    #[msg("Address not found in watchlist")]
    AddressNotFound,
    #[msg("Admin authorization required")]
    Unauthorized,
    #[msg("Invalid risk level")]
    InvalidRiskLevel,
    #[msg("Watchlist is full")]
    WatchlistFull,
}

// ==================== ACTION ENUMS ====================

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug)]
pub enum WatchlistAction {
    FlagForReview,
    Remove,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug)]
pub struct WatchlistUpdateEntry {
    pub address: Pubkey,
    pub source: WatchListSource,
    pub risk_level: RiskLevel,
    pub reason_hash: Option<[u8; 32]>,
    pub new_status: WatchlistStatus,
}

// ==================== CONTEXT STRUCTURES (READ-ONLY) ====================

#[derive(Accounts)]
pub struct ReadWatchlist<'info> {
    #[account(constraints = watchlist.key() == Pubkey::find_program_address(&[b"watchlist"], &program_id).0)]
    pub watchlist: Account<'info, AmlWatchlist>,
}

#[derive(Accounts)]
pub struct ReadConfig<'info> {
    #[account(constraints = config.key() == Pubkey::find_program_address(&[b"screening_config"], &program_id).0)]
    pub config: Account<'info, ScreeningConfig>,
}

// ==================== RESPONSES ====================

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug)]
pub struct AmlCheckResponse {
    pub address: Pubkey,
    pub is_compliant: bool,
    pub risk_level: RiskLevel,
    pub matches: Vec<MatchInfo>,
    pub sources_checked: Vec<WatchListSource>,
    pub timestamp: u64,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug)]
pub struct WatchlistStats {
    pub total_addresses: u64,
    pub ofac_count: u64,
    pub un_count: u64,
    pub eu_count: u64,
    pub hlc_count: u64,
    pub custom_count: u64,
    pub last_updated: u64,
}

// ==================== EVENTS ====================

#[event]
pub struct WatchlistInitialized {
    pub timestamp: u64,
}

#[event]
pub struct AmlCheckPerformed {
    pub address: Pubkey,
    pub is_compliant: bool,
    pub risk_level: RiskLevel,
    pub timestamp: u64,
}

#[event]
pub struct AddressAddedToWatchlist {
    pub address: Pubkey,
    pub source: WatchListSource,
    pub risk_level: RiskLevel,
    pub timestamp: u64,
}

#[event]
pub struct AddressRemovedFromWatchlist {
    pub address: Pubkey,
    pub timestamp: u64,
}
