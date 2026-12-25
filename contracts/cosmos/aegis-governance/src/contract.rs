//! # Contract implementation para AEGIS Governance

use cosmwasm_std::{
    entry_point, to_json_binary, Binary, Deps, DepsMut, Env, MessageInfo, Response, StdResult,
    Uint128,
};
use cw2::set_contract_version;
use cw_storage_plus::{Bound, Item, Map};

use crate::error::ContractError;
use crate::msg::{
    ConfigResponse, ExecuteMsg, ExecuteResponse, InfoResponse, InstantiateMsg, MemberInfo,
    MembersResponse, ProposalAction, ProposalListResponse, ProposalResponse, QueryMsg,
    ThresholdResponse, VoteOption as MsgVoteOption, VoteSummaryResponse,
};
use crate::state::{
    Proposal, ProposalStatus, Vote, CONFIG, MEMBER_WEIGHTS, NEXT_PROPOSAL_ID, PROPOSALS,
    PROPOSAL_VOTES,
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
        voting_period_seconds: msg.voting_period_seconds,
        admin,
    };

    CONFIG.save(deps.storage, &config)?;
    NEXT_PROPOSAL_ID.save(deps.storage, &1)?;

    set_contract_version(deps.storage, CONTRACT_NAME, CONTRACT_VERSION)?;

    let name_copy = config.name.clone();
    Ok(Response::new()
        .add_attribute("action", "instantiate")
        .add_attribute("name", name_copy)
        .add_attribute("threshold_percent", msg.threshold_percent.to_string()))
}

/// Submit new proposal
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

    let proposal = Proposal {
        id: proposal_id,
        title: title.clone(),
        description: description.clone(),
        actions: actions.clone(),
        status: ProposalStatus::Pending,
        threshold_percent: config.threshold_percent,
        voting_end_time,
        yes_votes: Uint128::zero(),
        no_votes: Uint128::zero(),
        abstain_votes: Uint128::zero(),
        created_at: env.block.time.seconds(),
        executed_at: None,
    };

    PROPOSALS.save(deps.storage, proposal_id, &proposal)?;

    // Increment next proposal ID
    let next_id = proposal_id + 1;
    NEXT_PROPOSAL_ID.save(deps.storage, &next_id)?;

    Ok(Response::new()
        .add_attribute("action", "submit_proposal")
        .add_attribute("proposal_id", proposal_id.to_string())
        .add_attribute("title", title)
        .add_attribute("voting_end_time", voting_end_time.to_string()))
}

/// Vote on proposal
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

    // Record vote
    let state_vote = Vote {
        proposal_id,
        voter: info.sender.to_string(),
        vote: vote.clone(),
        voted_at: env.block.time.seconds(),
    };

    PROPOSAL_VOTES.save(
        deps.storage,
        (proposal_id, info.sender.to_string()),
        &state_vote,
    )?;

    // Update vote counts
    match vote {
        MsgVoteOption::Yes => proposal.yes_votes += Uint128::one(),
        MsgVoteOption::No => proposal.no_votes += Uint128::one(),
        MsgVoteOption::Abstain => proposal.abstain_votes += Uint128::one(),
    }

    // Update proposal status if voting period ended
    if env.block.time.seconds() >= proposal.voting_end_time {
        proposal.status = check_proposal_status(&proposal, config.threshold_percent);
    }

    PROPOSALS.save(deps.storage, proposal_id, &proposal)?;

    Ok(Response::new()
        .add_attribute("action", "vote")
        .add_attribute("proposal_id", proposal_id.to_string())
        .add_attribute("voter", info.sender.to_string())
        .add_attribute("vote", format!("{:?}", vote)))
}

/// Check proposal status based on votes
fn check_proposal_status(proposal: &Proposal, threshold_percent: u8) -> ProposalStatus {
    // Simple threshold check: yes votes must exceed threshold
    let total_votes = proposal.yes_votes + proposal.no_votes + proposal.abstain_votes;

    if total_votes == Uint128::zero() {
        return ProposalStatus::Pending;
    }

    let threshold_numeric = proposal.threshold_percent as u128;
    let yes_percentage = (proposal.yes_votes.u128() as f64 / total_votes.u128() as f64) * 100.0;

    if yes_percentage >= threshold_numeric as f64 {
        ProposalStatus::Passed
    } else {
        ProposalStatus::Rejected
    }
}

/// Execute approved proposal
fn execute_proposal(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    proposal_id: u64,
) -> Result<Response, ContractError> {
    // Load proposal
    let proposal = PROPOSALS.load(deps.storage, proposal_id)?;

    // Check if proposal is passed
    if proposal.status != ProposalStatus::Passed {
        return Err(ContractError::ProposalClosed(proposal_id));
    }

    // Execute actions
    // TODO: Implement action execution logic

    // Update proposal status
    let mut proposal = proposal;
    proposal.status = ProposalStatus::Executed;
    proposal.executed_at = Some(env.block.time.seconds());
    PROPOSALS.save(deps.storage, proposal_id, &proposal)?;

    Ok(Response::new()
        .add_attribute("action", "execute_proposal")
        .add_attribute("proposal_id", proposal_id.to_string())
        .add_attribute("executor", info.sender.to_string()))
}

/// Close proposal
fn execute_close(
    deps: DepsMut,
    env: Env,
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
    if proposal.status == ProposalStatus::Pending {
        proposal.status = check_proposal_status(&proposal, config.threshold_percent);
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

/// Register cryptographic algorithm
fn execute_register_algorithm(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    algorithm_id: String,
    name: String,
    version: String,
    verification_key: String,
    metadata: Option<String>,
) -> Result<Response, ContractError> {
    let config = CONFIG.load(deps.storage)?;

    // Only admin can register algorithms
    if info.sender != config.admin {
        return Err(ContractError::Unauthorized(
            "Only admin can register algorithms".to_string(),
        ));
    }

    // TODO: Implement algorithm registration logic
    // This would use the algorithm_registry module

    Ok(Response::new()
        .add_attribute("action", "register_algorithm")
        .add_attribute("algorithm_id", algorithm_id)
        .add_attribute("name", name)
        .add_attribute("version", version))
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

    // TODO: Implement active algorithm update logic

    Ok(Response::new()
        .add_attribute("action", "update_active_algorithm")
        .add_attribute("algorithm_id", algorithm_id))
}

/// Deprecate algorithm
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

    // TODO: Implement deprecation logic

    Ok(Response::new()
        .add_attribute("action", "deprecate_algorithm")
        .add_attribute("algorithm_id", algorithm_id))
}

/// Retire algorithm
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

    // TODO: Implement retirement logic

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
        crate::msg::ExecuteMsg::Vote {
            proposal_id,
            vote,
        } => execute_vote(deps, env, info, proposal_id, vote),
        crate::msg::ExecuteMsg::Execute { proposal_id } => {
            execute_proposal(deps, env, info, proposal_id)
        }
        crate::msg::ExecuteMsg::Close { proposal_id } => {
            execute_close(deps, env, info, proposal_id)
        }
        crate::msg::ExecuteMsg::UpdateThreshold { threshold_percent } => {
            execute_update_threshold(deps, env, info, threshold_percent)
        }
        crate::msg::ExecuteMsg::UpdateVotingPeriod {
            voting_period_seconds,
        } => execute_update_voting_period(deps, env, info, voting_period_seconds),
        crate::msg::ExecuteMsg::RegisterAlgorithm {
            algorithm_id,
            name,
            version,
            verification_key,
            metadata,
        } => execute_register_algorithm(deps, env, info, algorithm_id, name, version, verification_key, metadata),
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
        ProposalStatus::Pending => crate::msg::ProposalStatus::Pending,
        ProposalStatus::Passed => crate::msg::ProposalStatus::Passed,
        ProposalStatus::Rejected => crate::msg::ProposalStatus::Rejected,
        ProposalStatus::Executed => crate::msg::ProposalStatus::Executed,
        ProposalStatus::Closed => crate::msg::ProposalStatus::Closed,
    };

    let summary = VoteSummaryResponse {
        proposal_id,
        total_votes: proposal.yes_votes + proposal.no_votes + proposal.abstain_votes,
        yes_votes: proposal.yes_votes,
        no_votes: proposal.no_votes,
        abstain_votes: proposal.abstain_votes,
        status,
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

#[cfg(test)]
mod tests {
    use super::*;
    use cosmwasm_std::{testing::mock_dependencies, Uint128};

    #[test]
    fn test_instantiate() {
        let mut deps = mock_dependencies();
        let msg = InstantiateMsg {
            name: "AEGIS DAO".to_string(),
            description: "AEGIS Governance DAO".to_string(),
            threshold_percent: 50,
            voting_period_seconds: 86400, // 1 day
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
}
