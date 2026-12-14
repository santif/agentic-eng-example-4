//! Wire values shared at the integration boundary. No I/O or context state.
pub use bigdecimal::BigDecimal as Decimal;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
pub type Lines<T> = BTreeMap<String, T>;
pub type Decision<T> = Result<T, Refusal>;

/// Stable domain and transaction refusals. Adapter validation errors stay at the HTTP boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    AlreadyClaimed,
    AlreadyResolved,
    BasketChanged,
    EmptyBasket,
    InvalidDecimal,
    InvalidKey,
    InvalidMeasurement,
    InvalidOffer,
    InvalidPack,
    InvalidQuantity,
    KeyReused,
    LineSettled,
    MissingLine,
    MissingOrder,
    NotAssigned,
    NotFound,
    NotWaiting,
    OfferChanged,
    ReasonRequired,
    StaleTask,
    TermsChanged,
    TooLight,
    TooMany,
    Unavailable,
    UnexpectedLine,
    Unfinished,
    UnitChanged,
    UnknownProposal,
    Waiting,
    WrongPack,
}

impl Refusal {
    pub const fn code(self) -> &'static str {
        match self {
            Self::AlreadyClaimed => "already_claimed",
            Self::AlreadyResolved => "already_resolved",
            Self::BasketChanged => "basket_changed",
            Self::EmptyBasket => "empty_basket",
            Self::InvalidDecimal => "invalid_decimal",
            Self::InvalidKey => "invalid_key",
            Self::InvalidMeasurement => "invalid_measurement",
            Self::InvalidOffer => "invalid_offer",
            Self::InvalidPack => "invalid_pack",
            Self::InvalidQuantity => "invalid_quantity",
            Self::KeyReused => "key_reused",
            Self::LineSettled => "line_settled",
            Self::MissingLine => "missing_line",
            Self::MissingOrder => "missing_order",
            Self::NotAssigned => "not_assigned",
            Self::NotFound => "not_found",
            Self::NotWaiting => "not_waiting",
            Self::OfferChanged => "offer_changed",
            Self::ReasonRequired => "reason_required",
            Self::StaleTask => "stale_task",
            Self::TermsChanged => "terms_changed",
            Self::TooLight => "too_light",
            Self::TooMany => "too_many",
            Self::Unavailable => "unavailable",
            Self::UnexpectedLine => "unexpected_line",
            Self::Unfinished => "unfinished",
            Self::UnitChanged => "unit_changed",
            Self::UnknownProposal => "unknown_proposal",
            Self::Waiting => "waiting",
            Self::WrongPack => "wrong_pack",
        }
    }
}
impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.code())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Unit {
    Kg,
    Each,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Terms {
    pub name: String,
    pub unit: Unit,
    pub price: Decimal,
    pub requested: Decimal,
    #[serde(default)]
    pub advance: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Packed {
    pub quantity: Decimal,
    pub version: u64,
    pub reason: String,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Outcome {
    Approved,
    Declined,
    Expired,
    Withdrawn,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum Event {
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
    AssignmentChanged {
        order: String,
    },
    ExcessWeightMeasured {
        order: String,
        line: String,
        version: u64,
        quantity: Decimal,
    },
    WithdrawalRequested {
        order: String,
        line: String,
        version: u64,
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
    LineChanged {
        order: String,
        line: String,
        packed: Packed,
    },
    ProgressChanged {
        order: String,
        customer: String,
    },
    PickingSubmitted {
        order: String,
        revision: u64,
        lines: Lines<Packed>,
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
impl Event {
    pub fn source(&self) -> &'static str {
        match self {
            Self::OfferChanged { .. } => "sales",
            Self::BasketChanged { .. } => "sales",
            Self::OrderPlaced { .. } => "sales",
            Self::AssignmentChanged { .. } => "fulfillment",
            Self::ExcessWeightMeasured { .. } => "fulfillment",
            Self::WithdrawalRequested { .. } => "fulfillment",
            Self::WeightProposalOpened { .. } => "sales",
            Self::WeightProposalResolved { .. } => "sales",
            Self::LineChanged { .. } => "fulfillment",
            Self::ProgressChanged { .. } => "sales",
            Self::PickingSubmitted { .. } => "fulfillment",
            Self::PickingCorrectionRequested { .. } => "sales",
            Self::OrderReadyForPickup { .. } => "sales",
            Self::OrderUnfulfilled { .. } => "sales",
        }
    }
    pub fn audience(&self) -> (&'static str, Option<&str>) {
        use Event::*;
        match self {
            OfferChanged { .. } => ("catalogue", None),
            OrderPlaced { customer, .. }
            | WeightProposalResolved { customer, .. }
            | OrderReadyForPickup { customer, .. }
            | OrderUnfulfilled { customer, .. } => ("both", Some(customer)),
            ProgressChanged { customer, .. }
            | WeightProposalOpened { customer, .. }
            | BasketChanged { customer } => ("customer", Some(customer)),
            _ => ("picker", None),
        }
    }
}

pub fn decimal(raw: &str, scale: i64) -> Decision<Decimal> {
    if raw.len() > 40
        || raw.is_empty()
        || !raw
            .bytes()
            .all(|b| b.is_ascii_digit() || b".-+eE".contains(&b))
    {
        return Err(Refusal::InvalidDecimal);
    }
    if let Some((_, e)) = raw.split_once(['e', 'E'])
        && !matches!(e.parse::<i32>(), Ok(-12..=12))
    {
        return Err(Refusal::InvalidDecimal);
    }
    let n = raw
        .parse::<Decimal>()
        .map_err(|_| Refusal::InvalidDecimal)?
        .normalized();
    if !(Decimal::from(0)..=Decimal::from(1_000_000)).contains(&n)
        || n.fractional_digit_count() > scale
    {
        return Err(Refusal::InvalidDecimal);
    }
    Ok(n.with_scale(scale))
}
pub fn input<'de, D: serde::Deserializer<'de>>(de: D) -> Result<String, D::Error> {
    let v = serde_json::Value::deserialize(de)?;
    match v {
        serde_json::Value::String(s) => Ok(s),
        serde_json::Value::Number(n) => Ok(n.to_string()),
        _ => Err(serde::de::Error::custom("expected a decimal")),
    }
}
pub fn quantity<'de, D: serde::Deserializer<'de>>(de: D) -> Result<Decimal, D::Error> {
    decimal(&input(de)?, 0).map_err(serde::de::Error::custom)
}
pub fn price<'de, D: serde::Deserializer<'de>>(de: D) -> Result<Decimal, D::Error> {
    decimal(&input(de)?, 2).map_err(serde::de::Error::custom)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn equivalent_inputs() {
        for v in ["450", "450.0", "0450.00", "45e1"] {
            assert_eq!(decimal(v, 0).unwrap().to_string(), "450")
        }
        for v in ["0.1", "-1", "5e100000000000", "1e-99", "NaN"] {
            assert!(decimal(v, 0).is_err())
        }
    }
    #[test]
    fn terms_recorded_without_a_preference_ask_first() {
        let old = r#"{"name":"Grapes","unit":"kg","price":"4.50","requested":"750"}"#;
        let terms: Terms = serde_json::from_str(old).unwrap();
        assert!(!terms.advance);
        let wire = serde_json::to_value(&terms).unwrap();
        assert_eq!(wire["advance"], false);
        let invalid = old.replace('}', r#","advance":"on"}"#);
        assert!(serde_json::from_str::<Terms>(&invalid).is_err());
    }
}
