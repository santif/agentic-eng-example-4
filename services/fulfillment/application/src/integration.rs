use fulfillment_domain::Fact;
use messages::Event;

/// Keep version 1 stable as local vocabulary evolves.
pub fn publish(fact: Fact) -> Event {
    match fact {
        Fact::AssignmentChanged { order } => Event::AssignmentChanged { order },
        Fact::ExcessWeightMeasured {
            order,
            line,
            version,
            quantity,
        } => Event::ExcessWeightMeasured {
            order,
            line,
            version,
            quantity,
        },
        Fact::WithdrawalRequested {
            order,
            line,
            version,
        } => Event::WithdrawalRequested {
            order,
            line,
            version,
        },
        Fact::LineChanged {
            order,
            line,
            packed,
        } => Event::LineChanged {
            order,
            line,
            packed: packed.into(),
        },
        Fact::PickingSubmitted {
            order,
            revision,
            lines,
        } => Event::PickingSubmitted {
            order,
            revision,
            lines: messages::v1::map_lines(lines),
        },
    }
}

use fulfillment_domain::workflows::SalesCommand;
use messages::{LineId, MeasurementVersion, OrderId};

pub fn translate(event: Event) -> Option<(OrderId, SalesCommand)> {
    use SalesCommand::*;
    let (order, command) = match event {
        Event::OrderPlaced { order, lines, .. } => (
            order,
            StartPreparation {
                lines: messages::v1::map_lines(lines),
            },
        ),
        Event::WeightProposalResolved {
            order,
            line,
            version,
            outcome,
            ..
        } => (
            order,
            ApplyWeightDecision {
                line: LineId(line),
                version: MeasurementVersion(version),
                outcome: outcome.into(),
            },
        ),
        Event::PickingCorrectionRequested {
            order,
            line,
            revision,
        } => (
            order,
            ReopenLine {
                revision,
                line: LineId(line),
            },
        ),
        Event::OrderReadyForPickup {
            order, revision, ..
        }
        | Event::OrderUnfulfilled {
            order, revision, ..
        } => (order, ClosePreparation { revision }),
        _ => return None,
    };
    Some((OrderId(order), command))
}

/// Translate expected local failures to stable public refusal codes.
pub fn refusal(problem: fulfillment_domain::Problem) -> messages::Refusal {
    use fulfillment_domain::Problem;
    use messages::Refusal;
    match problem {
        Problem::AlreadyClaimed => Refusal::AlreadyClaimed,
        Problem::InvalidQuantity => Refusal::InvalidQuantity,
        Problem::LineSettled => Refusal::LineSettled,
        Problem::MissingLine => Refusal::MissingLine,
        Problem::MissingOrder => Refusal::MissingOrder,
        Problem::NotAssigned => Refusal::NotAssigned,
        Problem::NotFound => Refusal::NotFound,
        Problem::NotWaiting => Refusal::NotWaiting,
        Problem::ReasonRequired => Refusal::ReasonRequired,
        Problem::StaleTask => Refusal::StaleTask,
        Problem::TooLight => Refusal::TooLight,
        Problem::TooMany => Refusal::TooMany,
        Problem::Unfinished => Refusal::Unfinished,
        Problem::Waiting => Refusal::Waiting,
        Problem::WrongPack => Refusal::WrongPack,
    }
}
