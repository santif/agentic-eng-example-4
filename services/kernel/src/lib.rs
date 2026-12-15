//! Jointly governed commercial values. No envelopes, subscriptions or aggregate state.
pub use bigdecimal::BigDecimal as Decimal;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
pub type Lines<T> = BTreeMap<String, T>;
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
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "Decimal")]
pub struct Money(Decimal);
impl TryFrom<Decimal> for Money {
    type Error = &'static str;
    fn try_from(n: Decimal) -> Result<Self, Self::Error> {
        Self::price(n).ok_or("invalid price")
    }
}
impl Money {
    pub fn as_decimal(&self) -> &Decimal {
        &self.0
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "Decimal")]
pub struct Weight(Decimal);
impl TryFrom<Decimal> for Weight {
    type Error = &'static str;
    fn try_from(n: Decimal) -> Result<Self, Self::Error> {
        Self::grams(n).ok_or("invalid weight")
    }
}
impl Weight {
    pub fn as_decimal(&self) -> &Decimal {
        &self.0
    }
    pub fn grams(n: Decimal) -> Option<Self> {
        whole_quantity(&n).then_some(Self(n))
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PieceCount(Decimal);
impl PieceCount {
    pub fn pieces(n: Decimal) -> Option<Self> {
        whole_quantity(&n).then_some(Self(n))
    }
    pub fn as_decimal(&self) -> &Decimal {
        &self.0
    }
}
fn whole_quantity(n: &Decimal) -> bool {
    n > &Decimal::from(0)
        && n <= &Decimal::from(1_000_000)
        && n.normalized().fractional_digit_count() <= 0
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Quantity {
    Grams(Weight),
    Pieces(PieceCount),
}

impl Money {
    pub fn price(n: Decimal) -> Option<Self> {
        if n <= 0 || n > 1_000_000 || n.normalized().fractional_digit_count() > 2 {
            return None;
        }
        Some(Self(n.with_scale(2)))
    }
    pub fn into_decimal(self) -> Decimal {
        self.0
    }
}
impl Quantity {
    pub fn measured(unit: Unit, n: Decimal) -> Option<Self> {
        match unit {
            Unit::Kg => Weight::grams(n).map(Self::Grams),
            Unit::Each => PieceCount::pieces(n).map(Self::Pieces),
        }
    }
    pub fn into_decimal(self) -> Decimal {
        match self {
            Self::Grams(Weight(n)) | Self::Pieces(PieceCount(n)) => n,
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrderId(pub String);
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineId(pub String);
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MeasurementVersion(pub u64);
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct DecisionTime(pub i64);

#[test]
fn commercial_quantities_and_prices_have_distinct_scales() {
    for (text, price, whole) in [
        ("-1", false, false),
        ("0", false, false),
        ("0.01", true, false),
        ("0.001", false, false),
        ("450.00", true, true),
        ("1000000", true, true),
        ("1000001", false, false),
    ] {
        let n: Decimal = text.parse().unwrap();
        assert_eq!(Money::price(n.clone()).is_some(), price);
        assert_eq!(Weight::grams(n.clone()).is_some(), whole);
        assert_eq!(PieceCount::pieces(n.clone()).is_some(), whole);
        for unit in [Unit::Each, Unit::Kg] {
            assert_eq!(Quantity::measured(unit, n.clone()).is_some(), whole);
        }
    }
}
