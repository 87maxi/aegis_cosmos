//! # State management para AEGIS Governance

use cosmwasm_schema::cw_serde;
use cosmwasm_std::{Addr, Uint128};
use cw_storage_plus::{Item, Map};

/// Propuesta de gobernanza
#[cw_serde]
pub struct Proposal {
    /// ID único
    pub id: u64,
    /// Título
    pub title: String,
    /// Descripción
    pub description: String,
    /// Acciones de la propuesta (usar msg::ProposalAction)
    pub actions: Vec<crate::msg::ProposalAction>,
    /// Status de la propuesta
    pub status: ProposalStatus,
    /// Threshold requerido
    pub threshold_percent: u8,
    /// Tiempo final de votación
    pub voting_end_time: u64,
    /// Votos yes
    pub yes_votes: Uint128,
    /// Votos no
    pub no_votes: Uint128,
    /// Votos abstain
    pub abstain_votes: Uint128,
    /// Timestamp de creación
    pub created_at: u64,
    /// Timestamp de ejecución (si ejecutada)
    pub executed_at: Option<u64>,
}

/// Status de propuesta
#[cw_serde]
pub enum ProposalStatus {
    Pending,
    Passed,
    Rejected,
    Executed,
    Closed,
}

/// Voto de un miembro
#[cw_serde]
pub struct Vote {
    /// ID de la propuesta
    pub proposal_id: u64,
    /// Votante
    pub voter: String,
    /// Opción de voto
    pub vote: crate::msg::VoteOption,
    /// Timestamp del voto
    pub voted_at: u64,
}

/// Configuración del contrato
#[cw_serde]
pub struct Config {
    /// Nombre de la DAO
    pub name: String,
    /// Descripción
    pub description: String,
    /// Threshold percent (0-100)
    pub threshold_percent: u8,
    /// Voting period en segundos
    pub voting_period_seconds: u64,
    /// Admin
    pub admin: Addr,
}

/// Claves de almacenamiento
pub const CONFIG: Item<Config> = Item::new("config");
pub const PROPOSALS: Map<u64, Proposal> = Map::new("proposals");
pub const PROPOSAL_VOTES: Map<(u64, String), Vote> = Map::new("proposal_votes");
pub const MEMBER_WEIGHTS: Map<String, Uint128> = Map::new("member_weights");
pub const NEXT_PROPOSAL_ID: Item<u64> = Item::new("next_proposal_id");
