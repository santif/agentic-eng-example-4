use messages::Event;
use sales_domain::Fact;

/// Keep version 1 stable as local vocabulary evolves.
pub fn publish(fact: Fact) -> Event {
    match fact {
        Fact::OfferChanged { product, published } => Event::OfferChanged { product, published },
        Fact::BasketChanged { customer } => Event::BasketChanged { customer },
        Fact::OrderPlaced {
            order,
            customer,
            lines,
        } => Event::OrderPlaced {
            order,
            customer,
            lines: messages::v1::map_lines(lines),
        },
        Fact::WeightProposalOpened {
            order,
            line,
            version,
            customer,
            deadline,
        } => Event::WeightProposalOpened {
            order,
            line,
            version,
            customer,
            deadline,
        },
        Fact::WeightProposalResolved {
            order,
            line,
            version,
            customer,
            outcome,
        } => Event::WeightProposalResolved {
            order,
            line,
            version,
            customer,
            outcome: outcome.into(),
        },
        Fact::ProgressChanged { order, customer } => Event::ProgressChanged { order, customer },
        Fact::PickingCorrectionRequested {
            order,
            revision,
            line,
        } => Event::PickingCorrectionRequested {
            order,
            revision,
            line,
        },
        Fact::OrderReadyForPickup {
            order,
            revision,
            customer,
            total,
        } => Event::OrderReadyForPickup {
            order,
            revision,
            customer,
            total,
        },
        Fact::OrderUnfulfilled {
            order,
            revision,
            customer,
        } => Event::OrderUnfulfilled {
            order,
            revision,
            customer,
        },
    }
}

use messages::{LineId, OrderId};
use sales_domain::workflows::{PreparationCommand, ProposalKey};
pub fn translate(event: Event) -> Option<PreparationCommand> {
    use PreparationCommand::*;
    Some(match event {
        Event::ExcessWeightMeasured {
            order,
            line,
            version,
            quantity,
        } => OpenWeightProposal {
            target: ProposalKey::new(order, line, version),
            quantity,
        },
        Event::WithdrawalRequested {
            order,
            line,
            version,
        } => WithdrawProposal {
            target: ProposalKey::new(order, line, version),
        },
        Event::LineChanged {
            order,
            line,
            packed,
        } => RecordProgress {
            order: OrderId(order),
            line: LineId(line),
            packed: packed.into(),
        },
        Event::PickingSubmitted {
            order,
            revision,
            lines,
        } => ConfirmOrder {
            order: OrderId(order),
            revision,
            lines: messages::v1::map_lines(lines),
        },
        _ => return None,
    })
}

/// Translate expected local failures to stable public refusal codes.
pub fn refusal(problem: sales_domain::Problem) -> messages::Refusal {
    use messages::Refusal;
    use sales_domain::Problem;
    match problem {
        Problem::AlreadyResolved => Refusal::AlreadyResolved,
        Problem::BasketChanged => Refusal::BasketChanged,
        Problem::EmptyBasket => Refusal::EmptyBasket,
        Problem::InvalidMeasurement => Refusal::InvalidMeasurement,
        Problem::InvalidOffer => Refusal::InvalidOffer,
        Problem::InvalidPack => Refusal::InvalidPack,
        Problem::InvalidQuantity => Refusal::InvalidQuantity,
        Problem::MissingLine => Refusal::MissingLine,
        Problem::NotFound => Refusal::NotFound,
        Problem::OfferChanged => Refusal::OfferChanged,
        Problem::TermsChanged => Refusal::TermsChanged,
        Problem::Unavailable => Refusal::Unavailable,
        Problem::UnexpectedLine => Refusal::UnexpectedLine,
        Problem::UnitChanged => Refusal::UnitChanged,
        Problem::UnknownProposal => Refusal::UnknownProposal,
    }
}
