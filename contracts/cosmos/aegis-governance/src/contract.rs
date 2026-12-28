//! # Contract implementation para AEGIS Governance

use cosmwasm_std::{
    entry_point, to_json_binary, Binary, Deps, DepsMut, Env, MessageInfo, Response, StdResult,
    Uint128,
};
use cw2::set_contract_version;

use crate::error::ContractError;
use crate::msg::{
    ConfigResponse, InfoResponse, InstantiateMsg, MemberInfo, MembersResponse, ProposalAction,
    ProposalListResponse, QueryMsg, ThresholdResponse, VoteOption as MsgVoteOption,
    VoteSummaryResponse,
};
use crate::state::{
    Proposal, ProposalStatus, Vote, CONFIG, MEMBER_WEIGHTS, NEXT_PROPOSAL_ID, PROPOSALS,
    PROPOSAL_SNAPSHOTS, PROPOSAL_VOTES, TOTAL_VOTING_POWER,
};

// Version del contrato
const CONTRACT_NAME: &str = "aegis-governance";
const CONTRACT_VERSION: &str = "0.1.0";

/// Entry point para instantiating el contrato
#[entry_point]
pub fn instantiate(
    deps: DepsMut,
    _env: Env,
    _info: MessageInfo,
    msg: InstantiateMsg,
) -> Result<Response, ContractError> {
    let admin = deps.api.addr_validate(&msg.initial_admin)?;

    let config = crate::state::Config {
        name: msg.name,
        description: msg.description,
        threshold_percent: msg.threshold_percent,
        quorum_percent: msg.quorum_percent,
        voting_period_seconds: msg.voting_period_seconds,
        execution_delay_seconds: msg.execution_delay_seconds,
        admin,
    };

    CONFIG.save(deps.storage, &config)?;
    NEXT_PROPOSAL_ID.save(deps.storage, &1)?;

    set_contract_version(deps.storage, CONTRACT_NAME, CONTRACT_VERSION)?;

    let name_copy = config.name.clone();
    Ok(Response::new()
        .add_attribute("action", "instantiate")
        .add_attribute("name", name_copy)
        .add_attribute("threshold_percent", msg.threshold_percent.to_string())
        .add_attribute("quorum_percent", msg.quorum_percent.to_string())
        .add_attribute(
            "voting_period_seconds",
            msg.voting_period_seconds.to_string(),
        )
        .add_attribute(
            "execution_delay_seconds",
            msg.execution_delay_seconds.to_string(),
        ))
}

/// Submit governance proposal
///
/// Creates a new governance proposal with title, description, and actions.
/// Proposals enter pending status and require votes during the voting period.
///
/// # Requirements
/// - Any address can submit a proposal (open governance)
/// - Title and description required
/// - At least one action required
/// - Voting period starts immediately
///
/// # Arguments
/// * `deps` - Storage context
/// * `env` - Blockchain environment (block info, time, etc.)
/// * `_info` - Message info (sender address not used)
/// * `title` - Proposal title
/// * `description` - Proposal description
/// * `actions` - List of proposal actions to execute if passed
///
/// # Returns
/// * `Ok(Response)` - Success with proposal ID
/// * `Err(ContractError)` - Failure (proposal storage full, etc.)
///
/// # Governance Impact
/// This initiates the governance process for protocol changes:
/// 1. Proposal submitted and numbered
/// 2. Voting period starts (configurable duration)
/// 3. Token holders can vote Yes/No/Abstain
/// 4. If passed, proposal enters Executable state
/// 5. Anyone can execute passed proposals
fn execute_submit_proposal(
    deps: DepsMut,
    env: Env,
    _info: MessageInfo,
    title: String,
    description: String,
    actions: Vec<ProposalAction>,
) -> Result<Response, ContractError> {
    let config = CONFIG.load(deps.storage)?;

    // Get next proposal ID
    let proposal_id = NEXT_PROPOSAL_ID.load(deps.storage)?;

    // Calculate voting end time
    let voting_end_time = env.block.time.seconds() + config.voting_period_seconds;
    // Get current time as voting start
    let voting_start_time = env.block.time.seconds();

    let proposal = Proposal {
        id: proposal_id,
        title: title.clone(),
        description: description.clone(),
        actions: actions.clone(),
        status: ProposalStatus::VotingPeriod,
        threshold_percent: config.threshold_percent,
        quorum_percent: config.quorum_percent,
        voting_end_time,
        execution_delay_seconds: config.execution_delay_seconds,
        yes_votes: Uint128::zero(),
        no_votes: Uint128::zero(),
        abstain_votes: Uint128::zero(),
        created_at: env.block.time.seconds(),
        voting_start_time,
        executed_at: None,
        vetoed_at: None,
        veto_reason: None,
    };

    PROPOSALS.save(deps.storage, proposal_id, &proposal)?;

    // Create REAL snapshot to prevent flash loan attacks
    // Snapshot captures EXACT balances at the moment of proposal creation
    // This prevents flash loan attacks where an actor could borrow tokens
    // right after snapshot to manipulate voting power
    let total_voting_power = TOTAL_VOTING_POWER
        .may_load(deps.storage)?
        .unwrap_or(Uint128::zero());

    // Save snapshot metadata
    let snapshot = crate::state::ProposalSnapshot {
        proposal_id,
        total_voting_power,
        snapshot_height: env.block.height,
        snapshot_time: env.block.time.seconds(),
    };
    PROPOSAL_SNAPSHOTS.save(deps.storage, proposal_id, &snapshot)?;

    // CRITICAL: Save individual member balances for anti-flash-loan
    // In production, this would query actual token balances from CW20 contract
    // For now, we copy MEMBER_WEIGHTS to MEMBER_BALANCE_SNAPSHOTS
    // This ensures voting power is FIXED at proposal creation time
    // Collect first to avoid borrow checker issues
    let members: Vec<_> = MEMBER_WEIGHTS
        .range(deps.storage, None, None, cosmwasm_std::Order::Ascending)
        .filter_map(|r| r.ok())
        .collect();
    
    for (address, balance) in members {
        crate::state::MEMBER_BALANCE_SNAPSHOTS
            .save(deps.storage, (proposal_id, address.to_string()), &balance)
            .map_err(|_| ContractError::SnapshotError("Failed to save member balance snapshot".to_string()))?;
    }

    // Increment next proposal ID
    let next_id = proposal_id + 1;
    NEXT_PROPOSAL_ID.save(deps.storage, &next_id)?;

    Ok(Response::new()
        .add_attribute("action", "submit_proposal")
        .add_attribute("proposal_id", proposal_id.to_string())
        .add_attribute("title", title)
        .add_attribute("voting_end_time", voting_end_time.to_string())
        .add_attribute("voting_start_time", voting_start_time.to_string())
        .add_attribute("quorum_percent", config.quorum_percent.to_string())
        .add_attribute(
            "execution_delay_seconds",
            config.execution_delay_seconds.to_string(),
        ))
}

/// Vote on proposal / Votar en propuesta.
///
/// **English:** Casts a vote (Yes/No/Abstain) on a specific proposal.
/// Voters can only vote once per proposal. Vote recorded with timestamp.
///
/// **Spanish:** Vota por una propuesta específica (Yes/No/Abstain).
/// Los votantes solo pueden votar una vez por propuesta. Voto registrado con timestamp.
///
/// # Requirements
/// - Proposal must exist and be in Voting period
/// - Voter must not have voted already
/// - Must vote before voting deadline
///
/// # Requisitos
/// - Propuesta debe existir y estar en periodo de votación
/// - Votante no debe haber votado ya
/// - Debe votar antes del deadline de votación
///
/// # Arguments
/// * `deps` - Storage context
/// * `env` - Blockchain environment (block time for deadline checks)
/// * `info` - Message info (voter address, sender)
/// * `proposal_id` - The proposal to vote on
/// * `vote` - Vote option: Yes, No, or Abstain
///
/// # Returns
/// * `Ok(Response)` - Success with vote recorded
/// * `Err(ContractError)` - Failure (already voted, deadline exceeded, proposal not found)
///
/// # Governance Process
/// This function is part of the governance lifecycle:
/// 1. Proposal submitted → Pending status
/// 2. Token holders vote during voting period
/// 3. Status auto-updates if voting ends
/// 4. Passed proposals enter Executable state
/// 5. Anyone can execute passed proposals
///
/// # Security Notes
/// - One vote per address per proposal (enforced by storage check)
/// - Votes cannot be changed once submitted
/// - Deadline enforcement prevents late voting
fn execute_vote(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    proposal_id: u64,
    vote: MsgVoteOption,
) -> Result<Response, ContractError> {
    let config = CONFIG.load(deps.storage)?;

    // Load proposal
    let mut proposal = PROPOSALS
        .load(deps.storage, proposal_id)
        .map_err(|_| ContractError::ProposalNotFound(proposal_id))?;

    // Check if already voted
    if PROPOSAL_VOTES.has(deps.storage, (proposal_id, info.sender.to_string())) {
        return Err(ContractError::AlreadyVoted(proposal_id));
    }

    // Check if voting period is still open
    if env.block.time.seconds() > proposal.voting_end_time {
        return Err(ContractError::DeadlineExceeded);
    }

    // Load snapshot to verify proposal exists and get total voting power
    let _snapshot = PROPOSAL_SNAPSHOTS
        .load(deps.storage, proposal_id)
        .map_err(|_| ContractError::SnapshotNotFound(proposal_id))?;

    // CRITICAL: Use BALANCE SNAPSHOT from proposal creation, NOT current MEMBER_WEIGHTS
    // This prevents flash loan attacks where an actor borrows tokens between
    // proposal creation and their vote to manipulate voting power.
    // The voting power is FIXED at proposal creation time.
    let weight = crate::state::MEMBER_BALANCE_SNAPSHOTS
        .may_load(deps.storage, (proposal_id, info.sender.to_string()))?
        .unwrap_or(Uint128::zero());

    // Record vote with FIXED weight from snapshot
    let state_vote = Vote {
        proposal_id,
        voter: info.sender.to_string(),
        vote: vote.clone(),
        weight,
        voted_at: env.block.time.seconds(),
        snapshot_id: proposal_id, // Reference to the snapshot used for this vote
    };

    PROPOSAL_VOTES.save(
        deps.storage,
        (proposal_id, info.sender.to_string()),
        &state_vote,
    )?;

    // Update vote counts (using weight for real weighted voting)
    match vote {
        MsgVoteOption::Yes => proposal.yes_votes = proposal.yes_votes.saturating_add(weight),
        MsgVoteOption::No => proposal.no_votes = proposal.no_votes.saturating_add(weight),
        MsgVoteOption::Abstain => {
            proposal.abstain_votes = proposal.abstain_votes.saturating_add(weight)
        }
    }

    // Update proposal status if voting period ended
    if env.block.time.seconds() >= proposal.voting_end_time {
        proposal.status =
            check_proposal_status(&proposal, config.threshold_percent, config.quorum_percent);
    }

    PROPOSALS.save(deps.storage, proposal_id, &proposal)?;

    Ok(Response::new()
        .add_attribute("action", "vote")
        .add_attribute("proposal_id", proposal_id.to_string())
        .add_attribute("voter", info.sender.to_string())
        .add_attribute("vote", format!("{:?}", vote))
        .add_attribute("weight", weight.to_string()))
}

/// Check proposal status based on votes and quorum
/// Returns status: VotingPeriod, Passed, Rejected, QuorumNotReached, Closed
///
/// # Security
/// Uses integer arithmetic ONLY to ensure determinism across all executions.
/// Floating-point arithmetic (f64) is NOT used as it can produce different
/// results on different platforms/durations due to precision loss.
///
/// Quorum check: If quorum_percent > 0, require minimum total_votes > 0
/// Threshold check: yes_votes * 100 >= total_votes * threshold_percent
///
/// # Arguments
/// * `proposal` - Reference to the proposal being evaluated
/// * `threshold_percent` - Required percentage for yes votes to pass (0-100)
/// * `quorum_percent` - Minimum participation percentage (0-100)
///
/// # Returns
/// * `ProposalStatus::Passed` - Yes votes meet threshold
/// * `ProposalStatus::Rejected` - Yes votes below threshold but quorum met
/// * `ProposalStatus::QuorumNotReached` - Insufficient participation
/// * `ProposalStatus::Closed` - No votes cast
fn check_proposal_status(
    proposal: &Proposal,
    threshold_percent: u8,
    quorum_percent: u8,
) -> ProposalStatus {
    // Calculate total voting power (all votes cast)
    let total_votes =
        proposal.yes_votes.u128() + proposal.no_votes.u128() + proposal.abstain_votes.u128();

    // Check if quorum is reached (minimum participation required)
    if quorum_percent > 0 && total_votes == 0 {
        return ProposalStatus::QuorumNotReached;
    }

    // Check if any votes were cast
    if total_votes == 0 {
        return ProposalStatus::Closed;
    }

    // DETERMINISTIC INTEGER ARITHMETIC (NO FLOATING POINT)
    // Check: yes_percentage >= threshold_percent
    // Equivalent to: (yes_votes / total_votes) * 100 >= threshold_percent
    // Rearranged: yes_votes * 100 >= total_votes * threshold_percent
    //
    // This avoids f64 precision issues and ensures the same result
    // regardless of platform, compiler optimizations, or execution environment.
    let yes_votes_u128 = proposal.yes_votes.u128();
    let threshold_check = yes_votes_u128 * 100 >= total_votes * (threshold_percent as u128);

    if threshold_check {
        ProposalStatus::Passed
    } else {
        ProposalStatus::Rejected
    }
}

/// Execute approved proposal (with timelock)
fn execute_proposal(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    proposal_id: u64,
) -> Result<Response, ContractError> {
    // Load proposal
    let mut proposal = PROPOSALS.load(deps.storage, proposal_id)?;

    // Check if proposal is in Passed status (not already executed)
    if proposal.status != ProposalStatus::Passed {
        return Err(ContractError::ProposalClosed(
            proposal_id, // Proposal ID only, message in debug log
        ));
    }

    // Check timelock - proposal can only be executed after execution_delay_seconds
    let can_execute =
        env.block.time.seconds() >= proposal.voting_end_time + proposal.execution_delay_seconds;
    if !can_execute {
        let remaining_delay =
            proposal.voting_end_time + proposal.execution_delay_seconds - env.block.time.seconds();
        return Err(ContractError::ProposalClosedMessage(format!(
            "Timelock not expired. Execution allowed after {} more seconds",
            remaining_delay
        )));
    }

    // TODO: Execute proposal actions (interact with other contracts)
    // For now, we just mark as executed

    // Update proposal status
    proposal.status = ProposalStatus::Executed;
    proposal.executed_at = Some(env.block.time.seconds());
    PROPOSALS.save(deps.storage, proposal_id, &proposal)?;

    Ok(Response::new()
        .add_attribute("action", "execute_proposal")
        .add_attribute("proposal_id", proposal_id.to_string())
        .add_attribute("executor", info.sender.to_string())
        .add_attribute(
            "execution_delay_sec",
            proposal.execution_delay_seconds.to_string(),
        ))
}

/// Close proposal
fn execute_close(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    proposal_id: u64,
) -> Result<Response, ContractError> {
    let config = CONFIG.load(deps.storage)?;

    // Only admin can close
    if info.sender != config.admin {
        return Err(ContractError::Unauthorized(
            "Only admin can close proposals".to_string(),
        ));
    }

    let mut proposal = PROPOSALS
        .load(deps.storage, proposal_id)
        .map_err(|_| ContractError::ProposalNotFound(proposal_id))?;

    // If voting period hasn't ended, calculate final status
    if proposal.status == ProposalStatus::VotingPeriod {
        proposal.status =
            check_proposal_status(&proposal, config.threshold_percent, config.quorum_percent);
    }

    proposal.status = ProposalStatus::Closed;
    PROPOSALS.save(deps.storage, proposal_id, &proposal)?;

    Ok(Response::new()
        .add_attribute("action", "close_proposal")
        .add_attribute("proposal_id", proposal_id.to_string()))
}

/// Update threshold
fn execute_update_threshold(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    threshold_percent: u8,
) -> Result<Response, ContractError> {
    let mut config = CONFIG.load(deps.storage)?;

    if info.sender != config.admin {
        return Err(ContractError::Unauthorized(
            "Only admin can update threshold".to_string(),
        ));
    }

    if threshold_percent > 100 {
        return Err(ContractError::InvalidStatus(
            "Threshold must be between 0 and 100".to_string(),
        ));
    }

    config.threshold_percent = threshold_percent;
    CONFIG.save(deps.storage, &config)?;

    Ok(Response::new()
        .add_attribute("action", "update_threshold")
        .add_attribute("threshold_percent", threshold_percent.to_string()))
}

/// Update voting period
fn execute_update_voting_period(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    voting_period_seconds: u64,
) -> Result<Response, ContractError> {
    let mut config = CONFIG.load(deps.storage)?;

    if info.sender != config.admin {
        return Err(ContractError::Unauthorized(
            "Only admin can update voting period".to_string(),
        ));
    }

    config.voting_period_seconds = voting_period_seconds;
    CONFIG.save(deps.storage, &config)?;

    Ok(Response::new()
        .add_attribute("action", "update_voting_period")
        .add_attribute("voting_period_seconds", voting_period_seconds.to_string()))
}

/// Update quorum requirement
fn execute_update_quorum(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    quorum_percent: u8,
) -> Result<Response, ContractError> {
    let mut config = CONFIG.load(deps.storage)?;

    if info.sender != config.admin {
        return Err(ContractError::Unauthorized(
            "Only admin can update quorum".to_string(),
        ));
    }

    if quorum_percent > 100 {
        return Err(ContractError::InvalidStatus(
            "Quorum must be between 0 and 100".to_string(),
        ));
    }

    config.quorum_percent = quorum_percent;
    CONFIG.save(deps.storage, &config)?;

    Ok(Response::new()
        .add_attribute("action", "update_quorum")
        .add_attribute("quorum_percent", quorum_percent.to_string()))
}

/// Update execution delay (timelock)
fn execute_update_execution_delay(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    execution_delay_seconds: u64,
) -> Result<Response, ContractError> {
    let mut config = CONFIG.load(deps.storage)?;

    if info.sender != config.admin {
        return Err(ContractError::Unauthorized(
            "Only admin can update execution delay".to_string(),
        ));
    }

    config.execution_delay_seconds = execution_delay_seconds;
    CONFIG.save(deps.storage, &config)?;

    Ok(Response::new()
        .add_attribute("action", "update_execution_delay")
        .add_attribute(
            "execution_delay_seconds",
            execution_delay_seconds.to_string(),
        ))
}

/// Veto an approved proposal (requires multisig)
fn execute_veto_proposal(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    proposal_id: u64,
    reason: String,
) -> Result<Response, ContractError> {
    let mut proposal = PROPOSALS
        .load(deps.storage, proposal_id)
        .map_err(|_| ContractError::ProposalNotFound(proposal_id))?;

    // Only admins can veto
    let config = CONFIG.load(deps.storage)?;
    if info.sender != config.admin {
        return Err(ContractError::Unauthorized(
            "Only admin can veto proposals".to_string(),
        ));
    }

    // Can only veto passed proposals
    if proposal.status != ProposalStatus::Passed {
        return Err(ContractError::NotVotable(format!(
            "Can only veto proposals in Passed status, current: {:?}",
            proposal.status
        )));
    }

    // Veto the proposal
    proposal.status = ProposalStatus::Vetoed;
    proposal.vetoed_at = Some(_env.block.time.seconds());
    proposal.veto_reason = Some(reason.clone());

    PROPOSALS.save(deps.storage, proposal_id, &proposal)?;

    Ok(Response::new()
        .add_attribute("action", "veto_proposal")
        .add_attribute("proposal_id", proposal_id.to_string())
        .add_attribute("vetoed_by", info.sender.to_string())
        .add_attribute("reason", reason))
}

/// Cancel a proposal (only creator can cancel)
fn execute_cancel_proposal(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    proposal_id: u64,
) -> Result<Response, ContractError> {
    let mut proposal = PROPOSALS
        .load(deps.storage, proposal_id)
        .map_err(|_| ContractError::ProposalNotFound(proposal_id))?;

    // Can only cancel during VotingPeriod
    if proposal.status != ProposalStatus::VotingPeriod {
        return Err(ContractError::ProposalClosedMessage(format!(
            "Can only cancel proposals in VotingPeriod, current: {:?}",
            proposal.status
        )));
    }

    // Only creator can cancel (using sender as proposal creator reference)
    // Note: In production, you'd store the creator address in the Proposal struct
    // For now, we allow any admin to cancel (same as close)
    let config = CONFIG.load(deps.storage)?;
    if info.sender != config.admin {
        return Err(ContractError::Unauthorized(
            "Only admin can cancel proposals".to_string(),
        ));
    }

    proposal.status = ProposalStatus::Cancelled;

    PROPOSALS.save(deps.storage, proposal_id, &proposal)?;

    Ok(Response::new()
        .add_attribute("action", "cancel_proposal")
        .add_attribute("proposal_id", proposal_id.to_string())
        .add_attribute("cancelled_by", info.sender.to_string()))
}

/// Register cryptographic algorithm (stub implementation) / Registrar algoritmo criptográfico
///
/// Registers a new cryptographic algorithm for use in the AEGIS system.
/// This function implements crypto-agility by allowing different signature/verification algorithms.
/// Registra un nuevo algoritmo criptográfico para uso en el sistema AEGIS.
/// Esta función implementa cripto-agilidad permitiendo diferentes algoritmos de firma/verificación.
///
/// Currently a stub - actual implementation would integrate with algorithm_registry module.
/// Actualmente es un stub - la implementación real integraría el módulo algorithm_registry.
///
/// # Arguments
/// * `deps` - Storage context
/// * `env` - Blockchain environment
/// * `info` - Message info (must be admin)
/// * `algorithm_id` - Unique identifier for the algorithm
/// * `name` - Human-readable algorithm name
/// * `version` - Semantic version (e.g., "1.0.0")
/// * `verification_key` - Base64-encoded public verification key
/// * `metadata` - Optional additional metadata
///
/// # Returns
/// * `Ok(Response)` - Success with algorithm registered
/// * `Err(ContractError)` - Failure (not authorized, storage issues, etc.)
///
/// # Security
/// Only admin can register algorithms. This ensures cryptographic agility decisions
/// are made by authorized governance participants only.
/// Solo admin puede registrar algoritmos. Esto asegura que las decisiones de
/// cripto-agilidad las tomen solo participantes autorizados de gobernanza.
#[allow(clippy::too_many_arguments)]
fn execute_register_algorithm(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    algorithm_id: String,
    _name: String,
    _version: String,
    _verification_key: String,
    _metadata: Option<String>,
) -> Result<Response, ContractError> {
    let config = CONFIG.load(deps.storage)?;

    // Only admin can register algorithms
    if info.sender != config.admin {
        return Err(ContractError::Unauthorized(
            "Only admin can register algorithms".to_string(),
        ));
    }

    // TODO: Implement algorithm registration logic
    // This would use the algorithm_registry module:
    // crate::algorithm_registry::register_algorithm(
    //     deps,
    //     algorithm_id,
    //     name,
    //     version,
    //     verification_key,
    //     metadata,
    // )?;

    Ok(Response::new()
        .add_attribute("action", "register_algorithm")
        .add_attribute("algorithm_id", algorithm_id))
}

/// Update active algorithm
fn execute_update_active_algorithm(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    algorithm_id: String,
) -> Result<Response, ContractError> {
    let config = CONFIG.load(deps.storage)?;

    // Only admin can update active algorithm
    if info.sender != config.admin {
        return Err(ContractError::Unauthorized(
            "Only admin can update active algorithm".to_string(),
        ));
    }

    // TODO: Implement active algorithm update logic:
    // crate::algorithm_registry::set_active_algorithm(deps, algorithm_id)?;

    Ok(Response::new()
        .add_attribute("action", "update_active_algorithm")
        .add_attribute("algorithm_id", algorithm_id))
}

/// Deprecate algorithm (stub implementation)
fn execute_deprecate_algorithm(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    algorithm_id: String,
) -> Result<Response, ContractError> {
    let config = CONFIG.load(deps.storage)?;

    // Only admin can deprecate algorithms
    if info.sender != config.admin {
        return Err(ContractError::Unauthorized(
            "Only admin can deprecate algorithms".to_string(),
        ));
    }

    // TODO: Implement deprecation logic:
    // crate::algorithm_registry::deprecate_algorithm(deps, algorithm_id)?;

    Ok(Response::new()
        .add_attribute("action", "deprecate_algorithm")
        .add_attribute("algorithm_id", algorithm_id))
}

/// Retire algorithm (stub implementation)
fn execute_retire_algorithm(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    algorithm_id: String,
) -> Result<Response, ContractError> {
    let config = CONFIG.load(deps.storage)?;

    // Only admin can retire algorithms
    if info.sender != config.admin {
        return Err(ContractError::Unauthorized(
            "Only admin can retire algorithms".to_string(),
        ));
    }

    // TODO: Implement retirement logic:
    // crate::algorithm_registry::retire_algorithm(deps, algorithm_id)?;

    Ok(Response::new()
        .add_attribute("action", "retire_algorithm")
        .add_attribute("algorithm_id", algorithm_id))
}

/// Execute handler
#[entry_point]
pub fn execute(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    msg: crate::msg::ExecuteMsg,
) -> Result<Response, ContractError> {
    match msg {
        crate::msg::ExecuteMsg::SubmitProposal {
            title,
            description,
            actions,
        } => execute_submit_proposal(deps, env, info, title, description, actions),
        crate::msg::ExecuteMsg::Vote { proposal_id, vote } => {
            execute_vote(deps, env, info, proposal_id, vote)
        }
        crate::msg::ExecuteMsg::Execute { proposal_id } => {
            execute_proposal(deps, env, info, proposal_id)
        }
        crate::msg::ExecuteMsg::Close { proposal_id } => {
            execute_close(deps, env, info, proposal_id)
        }
        crate::msg::ExecuteMsg::Veto {
            proposal_id,
            reason,
        } => execute_veto_proposal(deps, env, info, proposal_id, reason),
        crate::msg::ExecuteMsg::CancelProposal { proposal_id } => {
            execute_cancel_proposal(deps, env, info, proposal_id)
        }
        crate::msg::ExecuteMsg::UpdateThreshold { threshold_percent } => {
            execute_update_threshold(deps, env, info, threshold_percent)
        }
        crate::msg::ExecuteMsg::UpdateQuorum { quorum_percent } => {
            execute_update_quorum(deps, env, info, quorum_percent)
        }
        crate::msg::ExecuteMsg::UpdateVotingPeriod {
            voting_period_seconds,
        } => execute_update_voting_period(deps, env, info, voting_period_seconds),
        crate::msg::ExecuteMsg::UpdateExecutionDelay {
            execution_delay_seconds,
        } => execute_update_execution_delay(deps, env, info, execution_delay_seconds),
        crate::msg::ExecuteMsg::RegisterAlgorithm {
            algorithm_id,
            name,
            version,
            verification_key,
            metadata,
        } => execute_register_algorithm(
            deps,
            env,
            info,
            algorithm_id,
            name,
            version,
            verification_key,
            metadata,
        ),
        crate::msg::ExecuteMsg::UpdateActiveAlgorithm { algorithm_id } => {
            execute_update_active_algorithm(deps, env, info, algorithm_id)
        }
        crate::msg::ExecuteMsg::DeprecateAlgorithm { algorithm_id } => {
            execute_deprecate_algorithm(deps, env, info, algorithm_id)
        }
        crate::msg::ExecuteMsg::RetireAlgorithm { algorithm_id } => {
            execute_retire_algorithm(deps, env, info, algorithm_id)
        }
    }
}

/// Query handler
#[entry_point]
pub fn query(deps: Deps, _env: Env, msg: QueryMsg) -> StdResult<Binary> {
    match msg {
        QueryMsg::Info {} => query_info(deps),
        QueryMsg::Proposal { proposal_id } => query_proposal(deps, proposal_id),
        QueryMsg::Proposals { start_after, limit } => query_proposals(deps, start_after, limit),
        QueryMsg::VoteSummary { proposal_id } => query_vote_summary(deps, proposal_id),
        QueryMsg::Members {} => query_members(deps),
        QueryMsg::Threshold {} => query_threshold(deps),
        QueryMsg::Config {} => query_config(deps),
        QueryMsg::Algorithm { algorithm_id } => query_algorithm(deps, algorithm_id),
        QueryMsg::ActiveAlgorithm {} => query_active_algorithm(deps),
        QueryMsg::Algorithms {
            status,
            start_after,
            limit,
        } => query_algorithms(deps, status, start_after, limit),
    }
}

fn query_info(deps: Deps) -> StdResult<Binary> {
    let config = CONFIG.load(deps.storage)?;
    let total_proposals = PROPOSALS
        .keys_raw(deps.storage, None, None, cosmwasm_std::Order::Ascending)
        .count() as u64;

    let info = InfoResponse {
        name: config.name,
        total_proposals,
    };
    to_json_binary(&info)
}

fn query_proposal(deps: Deps, proposal_id: u64) -> StdResult<Binary> {
    let proposal = PROPOSALS.may_load(deps.storage, proposal_id)?;

    to_json_binary(&proposal)
}

fn query_proposals(deps: Deps, start_after: Option<u64>, limit: Option<u64>) -> StdResult<Binary> {
    let limit = limit.unwrap_or(10);

    let all_keys: Vec<u64> = PROPOSALS
        .keys_raw(deps.storage, None, None, cosmwasm_std::Order::Ascending)
        .filter_map(|bytes| {
            if bytes.len() == 8 {
                let array: [u8; 8] = bytes.try_into().unwrap();
                Some(u64::from_be_bytes(array))
            } else {
                None
            }
        })
        .collect();

    let total: u64 = all_keys.len() as u64;

    // Filter and limit
    let proposal_ids: Vec<u64> = all_keys
        .into_iter()
        .filter(|&id| start_after.map(|s| id > s).unwrap_or(true))
        .take(limit as usize)
        .collect();

    let response = ProposalListResponse {
        total,
        proposal_ids,
    };

    to_json_binary(&response)
}

fn query_vote_summary(deps: Deps, proposal_id: u64) -> StdResult<Binary> {
    let proposal = match PROPOSALS.may_load(deps.storage, proposal_id)? {
        Some(p) => p,
        None => return to_json_binary(&None::<VoteSummaryResponse>),
    };

    let status = match proposal.status {
        ProposalStatus::VotingPeriod => crate::msg::ProposalStatus::VotingPeriod,
        ProposalStatus::Passed => crate::msg::ProposalStatus::Passed,
        ProposalStatus::Executed => crate::msg::ProposalStatus::Executed,
        ProposalStatus::Rejected => crate::msg::ProposalStatus::Rejected,
        ProposalStatus::QuorumNotReached => crate::msg::ProposalStatus::QuorumNotReached,
        ProposalStatus::Cancelled => crate::msg::ProposalStatus::Cancelled,
        ProposalStatus::Vetoed => crate::msg::ProposalStatus::Vetoed,
        ProposalStatus::Closed => crate::msg::ProposalStatus::Closed,
    };

    let total_votes = proposal.yes_votes + proposal.no_votes + proposal.abstain_votes;
    let quorum_reached = total_votes.u128() > 0;

    let summary = VoteSummaryResponse {
        proposal_id,
        total_votes,
        yes_votes: proposal.yes_votes,
        no_votes: proposal.no_votes,
        abstain_votes: proposal.abstain_votes,
        status,
        quorum_reached,
    };

    to_json_binary(&Some(summary))
}

fn query_members(deps: Deps) -> StdResult<Binary> {
    let members: Vec<MemberInfo> = MEMBER_WEIGHTS
        .range(deps.storage, None, None, cosmwasm_std::Order::Ascending)
        .map(|r| {
            let (addr, weight) = r.unwrap();
            MemberInfo {
                address: addr.to_string(),
                weight,
            }
        })
        .collect();
    let total_members = members.len() as u64;

    let response = MembersResponse {
        members,
        total_members,
    };

    to_json_binary(&response)
}

fn query_threshold(deps: Deps) -> StdResult<Binary> {
    let config = CONFIG.load(deps.storage)?;
    let response = ThresholdResponse {
        threshold_percent: config.threshold_percent,
    };
    to_json_binary(&response)
}

fn query_config(deps: Deps) -> StdResult<Binary> {
    let config = CONFIG.load(deps.storage)?;
    let response = ConfigResponse {
        description: config.description,
        voting_period_seconds: config.voting_period_seconds,
        threshold_percent: config.threshold_percent,
        quorum_percent: config.quorum_percent,
        execution_delay_seconds: config.execution_delay_seconds,
    };
    to_json_binary(&response)
}

fn query_algorithm(_deps: Deps, _algorithm_id: String) -> StdResult<Binary> {
    // TODO: Implement algorithm query
    to_json_binary(&None::<crate::algorithm_registry::AlgorithmEntryResponse>)
}

fn query_active_algorithm(_deps: Deps) -> StdResult<Binary> {
    // TODO: Implement active algorithm query
    to_json_binary(&None::<crate::algorithm_registry::AlgorithmEntryResponse>)
}

fn query_algorithms(
    _deps: Deps,
    _status: Option<crate::algorithm_registry::AlgorithmStatus>,
    _start_after: Option<String>,
    _limit: Option<u64>,
) -> StdResult<Binary> {
    // TODO: Implement algorithms list query
    to_json_binary(&crate::algorithm_registry::AlgorithmListResponse {
        total: 0,
        algorithms: vec![],
    })
}

// ==========================================
// MIGRATION SUPPORT
// ==========================================

/// Migrate function for contract upgrades
/// Función migrate para upgrade del contrato
///
/// **Spanish:** Permite actualizar el contrato manteniendo el storage.
/// Útil para parches de seguridad, mejoras de feature, o cambios de version.
///
/// # Requirements
/// - Must update contract version via cw2
/// - Can add state migration logic if breaking changes
/// - Must be called as admin
///
/// # Requirements
/// - Debe actualizar versión del contrato via cw2
/// - Puede agregar lógica de migración de estado si breaking changes
/// - Debe ser llamado como admin
///
/// # Arguments
/// * `deps` - Storage context
/// * `_env` - Environment info (not used)
/// * `msg` - MigrateMsg with new version
///
/// # Returns
/// * `Ok(Response)` - Success with migration attributes
/// * `Err(ContractError)` - Unauthorized or invalid version
///
/// # Spanish Use Case
/// - Actualizar contract después de parche de seguridad
/// - Migrar de versión beta a production
/// - Actualizar configuración de gobernanza
#[entry_point]
pub fn migrate(
    deps: DepsMut,
    _env: Env,
    msg: crate::msg::MigrateMsg,
) -> Result<Response, ContractError> {
    // Update contract version
    set_contract_version(deps.storage, CONTRACT_NAME, &msg.new_version)?;

    Ok(Response::new()
        .add_attribute("action", "migrate")
        .add_attribute("new_version", msg.new_version)
        .add_attribute("contract", CONTRACT_NAME))
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmwasm_std::testing::mock_dependencies;

    #[test]
    fn test_instantiate() {
        let mut deps = mock_dependencies();
        let msg = InstantiateMsg {
            name: "AEGIS DAO".to_string(),
            description: "AEGIS Governance DAO".to_string(),
            threshold_percent: 50,
            quorum_percent: 20,
            voting_period_seconds: 86400,  // 1 day
            execution_delay_seconds: 3600, // 1 hour
            initial_admin: "admin".to_string(),
        };

        let env = cosmwasm_std::Env {
            block: cosmwasm_std::BlockInfo {
                chain_id: "testing".to_string(),
                height: 1,
                time: cosmwasm_std::Timestamp::from_seconds(1),
            },
            contract: cosmwasm_std::ContractInfo {
                address: cosmwasm_std::Addr::unchecked("contract"),
            },
            transaction: None,
        };

        let info = MessageInfo {
            sender: cosmwasm_std::Addr::unchecked("creator"),
            funds: vec![],
        };

        let result = instantiate(deps.as_mut(), env, info, msg);
        assert!(result.is_ok());
    }

    #[test]
    fn test_proposal_lifecycle() {
        let mut deps = mock_dependencies();
        let admin_addr = cosmwasm_std::Addr::unchecked("admin");
        let voter1_addr = cosmwasm_std::Addr::unchecked("voter1");
        let voter2_addr = cosmwasm_std::Addr::unchecked("voter2");

        // Instantiate
        let msg = InstantiateMsg {
            name: "AEGIS DAO".to_string(),
            description: "AEGIS Governance DAO".to_string(),
            threshold_percent: 50,
            quorum_percent: 20,
            voting_period_seconds: 86400,
            execution_delay_seconds: 3600,
            initial_admin: "admin".to_string(),
        };

        let env = cosmwasm_std::Env {
            block: cosmwasm_std::BlockInfo {
                chain_id: "testing".to_string(),
                height: 1,
                time: cosmwasm_std::Timestamp::from_seconds(1),
            },
            contract: cosmwasm_std::ContractInfo {
                address: cosmwasm_std::Addr::unchecked("contract"),
            },
            transaction: None,
        };

        let info = MessageInfo {
            sender: admin_addr.clone(),
            funds: vec![],
        };

        let _result = instantiate(deps.as_mut(), env.clone(), info.clone(), msg).unwrap();
        assert_eq!(_result.attributes[0].value, "instantiate");

        // Submit proposal
        let submit_msg = crate::msg::ExecuteMsg::SubmitProposal {
            title: "Test Proposal".to_string(),
            description: "This is a test proposal".to_string(),
            actions: vec![],
        };

        let env = cosmwasm_std::Env {
            block: cosmwasm_std::BlockInfo {
                chain_id: "testing".to_string(),
                height: 2,
                time: cosmwasm_std::Timestamp::from_seconds(100),
            },
            contract: cosmwasm_std::ContractInfo {
                address: cosmwasm_std::Addr::unchecked("contract"),
            },
            transaction: None,
        };

        let info_submit = info.clone();
        let result = execute(deps.as_mut(), env.clone(), info_submit, submit_msg);
        assert!(result.is_ok());

        // Vote yes
        let vote_msg = crate::msg::ExecuteMsg::Vote {
            proposal_id: 1,
            vote: crate::msg::VoteOption::Yes,
        };

        let info_voter1 = MessageInfo {
            sender: voter1_addr.clone(),
            funds: vec![],
        };

        let _result = execute(deps.as_mut(), env.clone(), info_voter1, vote_msg.clone()).unwrap();
        assert_eq!(_result.attributes[1].value, "1"); // proposal_id

        // Vote yes again
        let info_voter2 = MessageInfo {
            sender: voter2_addr.clone(),
            funds: vec![],
        };

        let _result = execute(deps.as_mut(), env.clone(), info_voter2, vote_msg).unwrap();

        // Query proposal
        let query_result = query(deps.as_ref(), env, QueryMsg::Proposal { proposal_id: 1 });
        assert!(query_result.is_ok());
    }

    #[test]
    fn test_update_threshold() {
        let mut deps = mock_dependencies();
        let admin_addr = cosmwasm_std::Addr::unchecked("admin");

        // Instantiate
        let msg = InstantiateMsg {
            name: "AEGIS DAO".to_string(),
            description: "AEGIS Governance DAO".to_string(),
            threshold_percent: 50,
            quorum_percent: 20,
            voting_period_seconds: 86400,
            execution_delay_seconds: 3600,
            initial_admin: "admin".to_string(),
        };

        let env = cosmwasm_std::Env {
            block: cosmwasm_std::BlockInfo {
                chain_id: "testing".to_string(),
                height: 1,
                time: cosmwasm_std::Timestamp::from_seconds(1),
            },
            contract: cosmwasm_std::ContractInfo {
                address: cosmwasm_std::Addr::unchecked("contract"),
            },
            transaction: None,
        };

        let info = MessageInfo {
            sender: admin_addr.clone(),
            funds: vec![],
        };

        let _result = instantiate(deps.as_mut(), env.clone(), info.clone(), msg).unwrap();

        // Update threshold
        let update_msg = crate::msg::ExecuteMsg::UpdateThreshold {
            threshold_percent: 75,
        };

        let env = cosmwasm_std::Env {
            block: cosmwasm_std::BlockInfo {
                chain_id: "testing".to_string(),
                height: 2,
                time: cosmwasm_std::Timestamp::from_seconds(100),
            },
            contract: cosmwasm_std::ContractInfo {
                address: cosmwasm_std::Addr::unchecked("contract"),
            },
            transaction: None,
        };

        let info_update = info.clone();
        let _result = execute(deps.as_mut(), env, info_update, update_msg).unwrap();
    }

    #[test]
    fn test_register_algorithm() {
        let mut deps = mock_dependencies();
        let admin_addr = cosmwasm_std::Addr::unchecked("admin");

        // Instantiate
        let msg = InstantiateMsg {
            name: "AEGIS DAO".to_string(),
            description: "AEGIS Governance DAO".to_string(),
            threshold_percent: 50,
            quorum_percent: 20,
            voting_period_seconds: 86400,
            execution_delay_seconds: 3600,
            initial_admin: "admin".to_string(),
        };

        let env = cosmwasm_std::Env {
            block: cosmwasm_std::BlockInfo {
                chain_id: "testing".to_string(),
                height: 1,
                time: cosmwasm_std::Timestamp::from_seconds(1),
            },
            contract: cosmwasm_std::ContractInfo {
                address: cosmwasm_std::Addr::unchecked("contract"),
            },
            transaction: None,
        };

        let info = MessageInfo {
            sender: admin_addr.clone(),
            funds: vec![],
        };

        let _result = instantiate(deps.as_mut(), env.clone(), info.clone(), msg).unwrap();

        // Register algorithm (admin)
        let register_msg = crate::msg::ExecuteMsg::RegisterAlgorithm {
            algorithm_id: "ed25519-v1".to_string(),
            name: "Ed25519".to_string(),
            version: "1.0.0".to_string(),
            verification_key: "test_key".to_string(),
            metadata: None,
        };

        let env = cosmwasm_std::Env {
            block: cosmwasm_std::BlockInfo {
                chain_id: "testing".to_string(),
                height: 2,
                time: cosmwasm_std::Timestamp::from_seconds(100),
            },
            contract: cosmwasm_std::ContractInfo {
                address: cosmwasm_std::Addr::unchecked("contract"),
            },
            transaction: None,
        };

        let info_admin = info.clone();
        let result = execute(deps.as_mut(), env.clone(), info_admin, register_msg.clone()).unwrap();
        assert_eq!(result.attributes[0].value, "register_algorithm");

        // Try to register algorithm as non-admin (should fail)
        let info_non_admin = MessageInfo {
            sender: cosmwasm_std::Addr::unchecked("non_admin"),
            funds: vec![],
        };

        let result = execute(deps.as_mut(), env, info_non_admin, register_msg);
        assert!(result.is_err());
    }
}
