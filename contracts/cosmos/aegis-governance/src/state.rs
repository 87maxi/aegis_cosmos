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
    /// Threshold requerido (0-100)
    pub threshold_percent: u8,
    /// Quorum requerido (0-100) - mínimo de votos necesarios
    pub quorum_percent: u8,
    /// Tiempo final de votación
    pub voting_end_time: u64,
    /// Tiempo de ejecución delay (timelock) en segundos
    pub execution_delay_seconds: u64,
    /// Votos yes
    pub yes_votes: Uint128,
    /// Votos no
    pub no_votes: Uint128,
    /// Votos abstain
    pub abstain_votes: Uint128,
    /// Timestamp de creación
    pub created_at: u64,
    /// Timestamp de inicio de votación
    pub voting_start_time: u64,
    /// Timestamp de ejecución (si ejecutada)
    pub executed_at: Option<u64>,
    /// Timestamp de veto (si vetada)
    pub vetoed_at: Option<u64>,
    /// Veto reason
    pub veto_reason: Option<String>,
}

/// Status de propuesta con más granularidad
#[cw_serde]
pub enum ProposalStatus {
    /// Propuesta creada, periodo de votación abierto
    VotingPeriod,
    /// Propuesta aprobada, espera de ejecución
    Passed,
    /// Propuesta aprobada pero ejecutada
    Executed,
    /// Propuesta rechazada por votación
    Rejected,
    /// Propuesta rechazada por no alcanzar quorum
    QuorumNotReached,
    /// Propuesta cancelada por creator
    Cancelled,
    /// Propuesta vetada por multisig
    Vetoed,
    /// Propuesta cerrada (deadline alcanzado)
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
    /// Peso del voto (basado en snapshot del balance)
    pub weight: Uint128,
    /// Timestamp del voto
    pub voted_at: u64,
    /// ID del snapshot usado para este voto
    pub snapshot_id: u64,
}

/// Configuración del contrato
#[cw_serde]
pub struct Config {
    /// Nombre de la DAO
    pub name: String,
    /// Descripción
    pub description: String,
    /// Threshold percent (0-100) - % de votos YES necesarios
    pub threshold_percent: u8,
    /// Quorum percent (0-100) - % mínimo de participación
    pub quorum_percent: u8,
    /// Voting period en segundos
    pub voting_period_seconds: u64,
    /// Execution delay en segundos (timelock)
    pub execution_delay_seconds: u64,
    /// Admin
    pub admin: Addr,
}

/// Claves de almacenamiento
pub const CONFIG: Item<Config> = Item::new("config");
pub const PROPOSALS: Map<u64, Proposal> = Map::new("proposals");
pub const PROPOSAL_VOTES: Map<(u64, String), Vote> = Map::new("proposal_votes");
pub const MEMBER_WEIGHTS: Map<String, Uint128> = Map::new("member_weights");
pub const NEXT_PROPOSAL_ID: Item<u64> = Item::new("next_proposal_id");
pub const TOTAL_VOTING_POWER: Item<Uint128> = Item::new("total_voting_power");

/// Clave de almacenamiento para snapshots de propuestas
pub const PROPOSAL_SNAPSHOTS: Map<u64, ProposalSnapshot> = Map::new("proposal_snapshots");

/// Snapshot de una propuesta para prevenir flash loan attacks
#[cw_serde]
pub struct ProposalSnapshot {
    /// ID de la propuesta
    pub proposal_id: u64,
    /// Total de voting power en el momento del snapshot
    pub total_voting_power: Uint128,
    /// Altura del bloque del snapshot
    pub snapshot_height: u64,
    /// Timestamp del snapshot
    pub snapshot_time: u64,
}

/// Snapshot completo de balances por miembro para anti-flash-loan
/// Este mapa captura el balance EXACTO de cada miembro al momento de crear
/// la propuesta, previniendo manipulación mediante flash loans.
pub const MEMBER_BALANCE_SNAPSHOTS: Map<(u64, String), Uint128> = Map::new("member_balance_snapshots");
