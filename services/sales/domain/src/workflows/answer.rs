use super::*;

#[derive(Clone, Debug)]
pub struct ProposalKey {
    pub order: OrderId,
    pub line: LineId,
    pub version: MeasurementVersion,
}
impl ProposalKey {
    pub fn new(order: String, line: String, version: u64) -> Self {
        Self {
            order: OrderId(order),
            line: LineId(line),
            version: MeasurementVersion(version),
        }
    }
    fn index(&self) -> String {
        key(&self.line.0, self.version.0)
    }
}
#[derive(Debug, Clone, Copy)]
pub enum CustomerDecision {
    Approve,
    Decline,
}
pub struct AnswerWeightProposal {
    pub target: ProposalKey,
    pub decision: CustomerDecision,
}
#[derive(Debug, PartialEq, Eq)]
pub enum AnswerError {
    OrderNotFound,
    UnknownProposal,
    AlreadyResolved,
}
impl From<AnswerError> for Problem {
    fn from(e: AnswerError) -> Self {
        match e {
            AnswerError::OrderNotFound => Self::NotFound,
            AnswerError::UnknownProposal => Self::UnknownProposal,
            AnswerError::AlreadyResolved => Self::AlreadyResolved,
        }
    }
}

struct PendingProposal {
    key: ProposalKey,
    measurement: Measurement,
}
fn find_pending(order: &Order, target: ProposalKey) -> Result<PendingProposal, AnswerError> {
    let proposal = order
        .proposals
        .get(&target.index())
        .ok_or(AnswerError::UnknownProposal)?;
    match &proposal.state {
        ProposalState::Pending(measurement) => Ok(PendingProposal {
            key: target,
            measurement: measurement.clone(),
        }),
        ProposalState::Resolved(..) | ProposalState::WithdrawnBeforeOpening => {
            Err(AnswerError::AlreadyResolved)
        }
    }
}
struct Resolution {
    pending: PendingProposal,
    outcome: Outcome,
}
fn resolve_proposal(
    pending: PendingProposal,
    decision: CustomerDecision,
    now: DecisionTime,
) -> Resolution {
    let requested = match decision {
        CustomerDecision::Approve => Outcome::Approved,
        CustomerDecision::Decline => Outcome::Declined,
    };
    Resolution {
        outcome: deadline(now.0, pending.measurement.deadline, requested),
        pending,
    }
}
pub struct Answered {
    pub order: Order,
    pub fact: Fact,
    pub outcome: Outcome,
}
fn apply_resolution(mut order: Order, resolution: Resolution) -> Answered {
    let Resolution {
        pending: PendingProposal { key, measurement },
        outcome,
    } = resolution;
    order
        .proposals
        .get_mut(&key.index())
        .expect("pending proposal in this order")
        .state = ProposalState::Resolved(measurement, outcome);
    let fact = Fact::WeightProposalResolved {
        order: key.order.0,
        line: key.line.0,
        version: key.version.0,
        customer: order.customer.clone(),
        outcome,
    };
    Answered {
        order,
        fact,
        outcome,
    }
}
pub fn answer_weight_proposal(
    order: Option<Order>,
    actor: &str,
    cmd: AnswerWeightProposal,
    now: DecisionTime,
) -> Result<Answered, AnswerError> {
    let owned = order
        .filter(|o| o.customer == actor)
        .ok_or(AnswerError::OrderNotFound)?;
    let pending = find_pending(&owned, cmd.target)?;
    Ok(apply_resolution(
        owned,
        resolve_proposal(pending, cmd.decision, now),
    ))
}
pub fn expire_weight_proposal(
    order: Order,
    target: ProposalKey,
    now: DecisionTime,
) -> Change<Order> {
    if let Ok(pending) = find_pending(&order, target)
        && now.0 >= pending.measurement.deadline
    {
        let result = apply_resolution(
            order,
            Resolution {
                outcome: Outcome::Expired,
                pending,
            },
        );
        return Change {
            next: result.order,
            facts: vec![result.fact],
        };
    }
    Change {
        next: order,
        facts: vec![],
    }
}
pub(super) fn withdraw(order: Order, target: ProposalKey, now: DecisionTime) -> Change<Order> {
    let Ok(pending) = find_pending(&order, target) else {
        return Change {
            next: order,
            facts: vec![],
        };
    };
    let result = apply_resolution(
        order,
        Resolution {
            outcome: deadline(now.0, pending.measurement.deadline, Outcome::Withdrawn),
            pending,
        },
    );
    Change {
        next: result.order,
        facts: vec![result.fact],
    }
}
