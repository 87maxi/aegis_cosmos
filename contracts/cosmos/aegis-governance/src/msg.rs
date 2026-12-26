//! # Messages para el contrato AEGIS Governance

use cosmwasm_schema::{cw_serde, QueryResponses};
use cosmwasm_std::{Binary, Uint128};

/// Inicialización del contrato
#[cw_serde]
pub struct InstantiateMsg {
    /// Nombre de la DAO
    pub name: String,
    /// Descripción de la DAO
    pub description: String,
    /// Threshold de aprobación (0-100)
    pub threshold_percent: u8,
    /// Quorum mínimo (0-100) - % participación requerida
    pub quorum_percent: u8,
    /// Duration de votación en segundos
    pub voting_period_seconds: u64,
    /// Execution delay/timelock en segundos
    pub execution_delay_seconds: u64,
    /// Admin inicial
    pub initial_admin: String,
}

/// Ejecución del contrato
#[cw_serde]
pub enum ExecuteMsg {
    /// Crear nueva propuesta
    SubmitProposal {
        /// Título de la propuesta
        title: String,
        /// Descripción de la propuesta
        description: String,
        /// Acciones a tomar
        actions: Vec<ProposalAction>,
    },
    /// Votar en una propuesta
    Vote {
        /// ID de la propuesta
        proposal_id: u64,
        /// Voto
        vote: VoteOption,
    },
    /// Ejecutar propuesta aprobada
    Execute {
        /// ID de la propuesta
        proposal_id: u64,
    },
    /// Cerrar propuesta
    Close {
        /// ID de la propuesta
        proposal_id: u64,
    },
    /// Veto propuesta aprobada (requiere multisig)
    Veto {
        /// ID de la propuesta
        proposal_id: u64,
        /// Razón del veto
        reason: String,
    },
    /// Cancelar propuesta (solo creator)
    CancelProposal {
        /// ID de la propuesta
        proposal_id: u64,
    },
    /// Actualizar threshold
    UpdateThreshold {
        /// Nuevo threshold
        threshold_percent: u8,
    },
    /// Actualizar quorum requerido
    UpdateQuorum {
        /// Nuevo quorum (0-100)
        quorum_percent: u8,
    },
    /// Actualizar período de votación
    UpdateVotingPeriod {
        /// Nuevo período en segundos
        voting_period_seconds: u64,
    },
    /// Actualizar execution delay (timelock)
    UpdateExecutionDelay {
        /// Nuevo delay en segundos
        execution_delay_seconds: u64,
    },
    /// Registrar nuevo algoritmo criptográfico
    RegisterAlgorithm {
        /// ID del algoritmo
        algorithm_id: String,
        /// Nombre
        name: String,
        /// Versión
        version: String,
        /// Clave de verificación (base64)
        verification_key: String,
        /// Metadata
        metadata: Option<String>,
    },
    /// Actualizar algoritmo activo
    UpdateActiveAlgorithm {
        /// ID del algoritmo a activar
        algorithm_id: String,
    },
    /// Deprecar algoritmo
    DeprecateAlgorithm {
        /// ID del algoritmo
        algorithm_id: String,
    },
    /// Retirar algoritmo
    RetireAlgorithm {
        /// ID del algoritmo
        algorithm_id: String,
    },
}

/// Acción en propuesta
#[cw_serde]
pub enum ProposalAction {
    /// Update verification key
    UpdateVerificationKey {
        algorithm_version: String,
        verification_key: String,
    },
    /// Pause contract
    PauseContract {
        contract_address: String,
        pause: bool,
    },
    /// Custom action
    Custom { msg: Binary },
}

/// Opciones de voto
#[cw_serde]
pub enum VoteOption {
    Yes,
    No,
    Abstain,
}

impl std::fmt::Display for VoteOption {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            VoteOption::Yes => write!(f, "Yes"),
            VoteOption::No => write!(f, "No"),
            VoteOption::Abstain => write!(f, "Abstain"),
        }
    }
}

/// Respuestas de ejecución
#[cw_serde]
pub enum ExecuteResponse {
    /// Propuesta creada
    ProposalCreated {
        /// ID de la propuesta
        proposal_id: u64,
        /// Timestamp de creación
        created_at: u64,
    },
    /// Voto registrado
    VoteCast {
        /// ID de la propuesta
        proposal_id: u64,
        /// Voter
        voter: String,
        /// Opción de voto
        vote: VoteOption,
    },
    /// Propuesta ejecutada
    ProposalExecuted {
        /// ID de la propuesta
        proposal_id: u64,
    },
}

/// Consultas al contrato
#[cw_serde]
#[derive(QueryResponses)]
pub enum QueryMsg {
    /// Info del contrato
    #[returns(InfoResponse)]
    Info {},
    /// Propuesta por ID
    #[returns(Option<ProposalResponse>)]
    Proposal { proposal_id: u64 },
    /// Lista de propuestas
    #[returns(ProposalListResponse)]
    Proposals {
        start_after: Option<u64>,
        limit: Option<u64>,
    },
    /// Votos por propuesta
    #[returns(Option<VoteSummaryResponse>)]
    VoteSummary { proposal_id: u64 },
    /// Miembros de la DAO
    #[returns(MembersResponse)]
    Members {},
    /// Threshold actual
    #[returns(ThresholdResponse)]
    Threshold {},
    /// Configuración
    #[returns(ConfigResponse)]
    Config {},
    /// Algoritmo por ID
    #[returns(Option<AlgorithmEntryResponse>)]
    Algorithm { algorithm_id: String },
    /// Algoritmo activo actual
    #[returns(Option<AlgorithmEntryResponse>)]
    ActiveAlgorithm {},
    /// Lista de todos los algoritmos
    #[returns(AlgorithmListResponse)]
    Algorithms {
        status: Option<crate::algorithm_registry::AlgorithmStatus>,
        start_after: Option<String>,
        limit: Option<u64>,
    },
}

/// Info del contrato
#[cw_serde]
pub struct InfoResponse {
    /// Nombre de la DAO
    pub name: String,
    /// Total de propuestas
    pub total_proposals: u64,
}

/// Propuesta
#[cw_serde]
pub struct ProposalResponse {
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
    /// Threshold required
    pub threshold_percent: u8,
    /// Quorum required
    pub quorum_percent: u8,
    /// Voting end time
    pub voting_end_time: u64,
    /// Execution delay (timelock)
    pub execution_delay_seconds: u64,
    /// Yes votes
    pub yes_votes: Uint128,
    /// No votes
    pub no_votes: Uint128,
    /// Abstain votes
    pub abstain_votes: Uint128,
    /// Total de votos
    pub total_votes: Uint128,
    /// Timestamp de creación
    pub created_at: u64,
    /// Timestamp de inicio de votación
    pub voting_start_time: u64,
}

/// Status de propuesta
#[cw_serde]
pub enum ProposalStatus {
    /// Propuesta en periodo de votación
    VotingPeriod,
    /// Propuesta aprobada, espera timelock
    Passed,
    /// Propuesta ejecutada
    Executed,
    /// Propuesta rechazada por votación
    Rejected,
    /// Propuesta sin quorum mínimo
    QuorumNotReached,
    /// Propuesta cancelada por creator
    Cancelled,
    /// Propuesta vetada por multisig
    Vetoed,
    /// Propuesta cerrada sin ejecutar
    Closed,
}

/// Lista de propuestas
#[cw_serde]
pub struct ProposalListResponse {
    /// Total de propuestas
    pub total: u64,
    /// Lista de IDs
    pub proposal_ids: Vec<u64>,
}

/// Resumen de votos
#[cw_serde]
pub struct VoteSummaryResponse {
    /// ID de la propuesta
    pub proposal_id: u64,
    /// Total de votos
    pub total_votes: Uint128,
    /// Votos Yes
    pub yes_votes: Uint128,
    /// Votos No
    pub no_votes: Uint128,
    /// Votos Abstain
    pub abstain_votes: Uint128,
    /// Status
    pub status: ProposalStatus,
    /// Quorum alcanzado
    pub quorum_reached: bool,
}

/// Miembros de la DAO
#[cw_serde]
pub struct MembersResponse {
    /// Miembros
    pub members: Vec<MemberInfo>,
    /// Total de miembros
    pub total_members: u64,
}

/// Info de miembro
#[cw_serde]
pub struct MemberInfo {
    /// Dirección
    pub address: String,
    /// Votos ponderados
    pub weight: Uint128,
}

/// Response de algoritmo
#[cw_serde]
pub struct AlgorithmEntryResponse {
    /// ID
    pub id: String,
    /// Nombre
    pub name: String,
    /// Versión
    pub version: String,
    /// Status
    pub status: crate::algorithm_registry::AlgorithmStatus,
    /// Activated at
    pub activated_at: u64,
    /// Deprecated at
    pub deprecated_at: Option<u64>,
    /// Metadata
    pub metadata: Option<String>,
}

/// Lista de algoritmos
#[cw_serde]
pub struct AlgorithmListResponse {
    /// Total de algoritmos
    pub total: u64,
    /// Lista de algoritmos
    pub algorithms: Vec<AlgorithmEntryResponse>,
}

/// Threshold
#[cw_serde]
pub struct ThresholdResponse {
    /// Threshold percent
    pub threshold_percent: u8,
}

/// Configuracion
#[cw_serde]
pub struct ConfigResponse {
    /// Description
    pub description: String,
    /// Voting period
    pub voting_period_seconds: u64,
    /// Threshold percent
    pub threshold_percent: u8,
    /// Quorum percent
    pub quorum_percent: u8,
    /// Execution delay
    pub execution_delay_seconds: u64,
}

/// Mensaje de migración para upgrades del contrato
#[cw_serde]
pub struct MigrateMsg {
    /// Nueva versión del contrato
    pub new_version: String,
}
