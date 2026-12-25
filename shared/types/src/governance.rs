//! # Types for Governance

use cosmwasm_std::Uint128;
use serde::{Deserialize, Serialize};

/// Opción de voto
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum VoteOption {
    Yes,
    No,
    Abstain,
}

/// Status de propuesta
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProposalStatus {
    Pending,
    Passed,
    Rejected,
    Executed,
    Closed,
}

/// Propuesta de gobernanza
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Proposal {
    /// ID de la propuesta
    pub id: u64,
    /// Título
    pub title: String,
    /// Descripción
    pub description: String,
    /// Acciones
    pub actions: Vec<ProposalAction>,
    /// Status
    pub status: ProposalStatus,
    /// Threshold requerido
    pub threshold_percent: u8,
    /// Votos yes
    pub yes_votes: Uint128,
    /// Votos no
    pub no_votes: Uint128,
    /// Votos abstain
    pub abstain_votes: Uint128,
    /// Total de votos
    pub total_votes: Uint128,
}

/// Acción de propuesta
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ProposalAction {
    UpdateVerificationKey {
        algorithm_version: String,
        verification_key: String,
    },
    PauseContract {
        contract_address: String,
        pause: bool,
    },
}
