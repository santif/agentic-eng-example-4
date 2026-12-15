//! Reject malformed integration events before applying a local workflow.
use super::Event;
use shop_kernel::{Decimal, Money, Packed, Quantity, Terms, Unit, Weight};

fn present(id: &str) -> bool {
    !id.trim().is_empty()
}
fn valid_terms(terms: &Terms) -> bool {
    present(&terms.name)
        && terms.name.len() <= 80
        && Money::price(terms.price.clone()).is_some()
        && Quantity::measured(terms.unit, terms.requested.clone()).is_some()
        && (!terms.advance || terms.unit == Unit::Kg)
}

fn valid_pack(pack: &Packed) -> bool {
    pack.version > 0
        && if pack.quantity == 0 {
            present(&pack.reason) && pack.reason.len() <= 128
        } else {
            pack.reason.is_empty()
                && Quantity::measured(Unit::Each, pack.quantity.clone()).is_some()
        }
}

/// Check the shape and units before a subscriber translates a decoded payload.
/// Ownership, line membership and the commercial limits still require local state.
impl Event {
    pub fn valid_payload(&self) -> bool {
        use Event::*;
        match self {
            OfferChanged { product, .. } => present(product),
            BasketChanged { customer } => present(customer),
            AssignmentChanged { order } => present(order),
            OrderPlaced {
                order,
                customer,
                lines,
            } => {
                present(order)
                    && present(customer)
                    && !lines.is_empty()
                    && lines.iter().all(|(id, t)| present(id) && valid_terms(t))
            }
            ExcessWeightMeasured {
                order,
                line,
                version,
                quantity,
            } => {
                present(order)
                    && present(line)
                    && *version > 0
                    && Weight::grams(quantity.clone()).is_some()
            }
            WithdrawalRequested {
                order,
                line,
                version,
            } => present(order) && present(line) && *version > 0,
            WeightProposalOpened {
                order,
                line,
                version,
                customer,
                ..
            }
            | WeightProposalResolved {
                order,
                line,
                version,
                customer,
                ..
            } => present(order) && present(line) && *version > 0 && present(customer),
            LineChanged {
                order,
                line,
                packed,
            } => present(order) && present(line) && valid_pack(packed),
            ProgressChanged { order, customer } => present(order) && present(customer),
            PickingSubmitted {
                order,
                revision,
                lines,
            } => {
                present(order)
                    && *revision > 0
                    && !lines.is_empty()
                    && lines.iter().all(|(id, p)| present(id) && valid_pack(p))
            }
            PickingCorrectionRequested {
                order,
                line,
                revision,
            } => present(order) && present(line) && *revision > 0,
            OrderReadyForPickup {
                order,
                customer,
                revision,
                total,
            } => {
                present(order)
                    && present(customer)
                    && *revision > 0
                    && total >= &Decimal::from(0)
                    && total.normalized().fractional_digit_count() <= 2
            }
            OrderUnfulfilled {
                order,
                customer,
                revision,
            } => present(order) && present(customer) && *revision > 0,
        }
    }
}
