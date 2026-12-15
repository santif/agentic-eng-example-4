//! Version 1 nested payloads have their own field names, defaults and variants.
use serde::{Deserialize, Serialize};
use shop_kernel as kernel;
use shop_kernel::{Decimal, Lines};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Terms {
    pub name: String,
    pub unit: Unit,
    pub price: Decimal,
    pub requested: Decimal,
    #[serde(default)]
    pub advance: bool,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Packed {
    pub quantity: Decimal,
    pub version: u64,
    pub reason: String,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Unit {
    Kg,
    Each,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Outcome {
    Approved,
    Declined,
    Expired,
    Withdrawn,
}
pub fn map_lines<A, B: From<A>>(lines: Lines<A>) -> Lines<B> {
    lines
        .into_iter()
        .map(|(key, value)| (key, value.into()))
        .collect()
}
impl From<Unit> for kernel::Unit {
    fn from(value: Unit) -> Self {
        match value {
            Unit::Kg => Self::Kg,
            Unit::Each => Self::Each,
        }
    }
}
impl From<kernel::Unit> for Unit {
    fn from(value: kernel::Unit) -> Self {
        match value {
            kernel::Unit::Kg => Self::Kg,
            kernel::Unit::Each => Self::Each,
        }
    }
}
impl From<Outcome> for kernel::Outcome {
    fn from(value: Outcome) -> Self {
        match value {
            Outcome::Approved => Self::Approved,
            Outcome::Declined => Self::Declined,
            Outcome::Expired => Self::Expired,
            Outcome::Withdrawn => Self::Withdrawn,
        }
    }
}
impl From<kernel::Outcome> for Outcome {
    fn from(value: kernel::Outcome) -> Self {
        match value {
            kernel::Outcome::Approved => Self::Approved,
            kernel::Outcome::Declined => Self::Declined,
            kernel::Outcome::Expired => Self::Expired,
            kernel::Outcome::Withdrawn => Self::Withdrawn,
        }
    }
}
impl From<Terms> for kernel::Terms {
    fn from(value: Terms) -> Self {
        Self {
            name: value.name,
            unit: value.unit.into(),
            price: value.price,
            requested: value.requested,
            advance: value.advance,
        }
    }
}
impl From<kernel::Terms> for Terms {
    fn from(value: kernel::Terms) -> Self {
        Self {
            name: value.name,
            unit: value.unit.into(),
            price: value.price,
            requested: value.requested,
            advance: value.advance,
        }
    }
}
impl From<Packed> for kernel::Packed {
    fn from(value: Packed) -> Self {
        Self {
            quantity: value.quantity,
            version: value.version,
            reason: value.reason,
        }
    }
}
impl From<kernel::Packed> for Packed {
    fn from(value: kernel::Packed) -> Self {
        Self {
            quantity: value.quantity,
            version: value.version,
            reason: value.reason,
        }
    }
}

fn present(id: &str) -> bool {
    !id.trim().is_empty()
}
impl Terms {
    fn valid(&self) -> bool {
        present(&self.name)
            && self.name.len() <= 80
            && kernel::Money::price(self.price.clone()).is_some()
            && kernel::Quantity::measured(self.unit.into(), self.requested.clone()).is_some()
            && (!self.advance || self.unit == Unit::Kg)
    }
}
impl Packed {
    fn valid(&self) -> bool {
        self.version > 0
            && if self.quantity == 0 {
                present(&self.reason) && self.reason.len() <= 128
            } else {
                self.reason.is_empty()
                    && kernel::Quantity::measured(kernel::Unit::Each, self.quantity.clone())
                        .is_some()
            }
    }
}
/// Check the shape and units before a subscriber translates a decoded payload.
/// Ownership, line membership and the commercial limits still require local state.
impl super::Event {
    pub fn valid_payload(&self) -> bool {
        use super::Event::*;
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
                    && lines.iter().all(|(id, t)| present(id) && t.valid())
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
                    && kernel::Weight::grams(quantity.clone()).is_some()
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
            } => present(order) && present(line) && packed.valid(),
            ProgressChanged { order, customer } => present(order) && present(customer),
            PickingSubmitted {
                order,
                revision,
                lines,
            } => {
                present(order)
                    && *revision > 0
                    && !lines.is_empty()
                    && lines.iter().all(|(id, p)| present(id) && p.valid())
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
