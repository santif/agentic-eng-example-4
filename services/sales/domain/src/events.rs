//! Facts returned by successful decisions. Publication belongs to the adapter.
use shop_kernel::*;
#[derive(Debug, Clone)]
pub enum Fact {
    OfferChanged {
        product: String,
        published: bool,
    },
    BasketChanged {
        customer: String,
    },
    OrderPlaced {
        order: String,
        customer: String,
        lines: Lines<Terms>,
    },
    WeightProposalOpened {
        order: String,
        line: String,
        version: u64,
        customer: String,
        deadline: i64,
    },
    WeightProposalResolved {
        order: String,
        line: String,
        version: u64,
        customer: String,
        outcome: Outcome,
    },
    ProgressChanged {
        order: String,
        customer: String,
    },
    PickingCorrectionRequested {
        order: String,
        revision: u64,
        line: String,
    },
    OrderReadyForPickup {
        order: String,
        revision: u64,
        customer: String,
        total: Decimal,
    },
    OrderUnfulfilled {
        order: String,
        revision: u64,
        customer: String,
    },
}
