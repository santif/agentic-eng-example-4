//! The commercial model has no dependency on an HTTP, storage or messaging adapter.
use bigdecimal::RoundingMode;
use shop_kernel::*;
pub type Decision<T> = Result<T, Problem>;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    AlreadyResolved,
    BasketChanged,
    EmptyBasket,
    InvalidMeasurement,
    InvalidOffer,
    InvalidPack,
    InvalidQuantity,
    MissingLine,
    NotFound,
    OfferChanged,
    TermsChanged,
    Unavailable,
    UnexpectedLine,
    UnitChanged,
    UnknownProposal,
}

mod events;
mod orders;
pub mod workflows;
pub use events::Fact;
pub use orders::*;

#[derive(Clone, Debug)]
pub struct Offer {
    pub name: String,
    pub unit: Unit,
    pub price: Money,
    pub published: bool,
    pub version: u64,
    pub image: String,
    pub previous: Option<Money>,
}
#[derive(Clone, Default, Debug)]
pub struct Basket {
    pub lines: Lines<Terms>,
    pub version: u64,
}
pub fn amount(terms: &Terms, q: &Decimal) -> Decimal {
    let n = &terms.price * q;
    let n = if terms.unit == Unit::Kg {
        n / Decimal::from(1000)
    } else {
        n
    };
    n.with_scale_round(2, RoundingMode::HalfUp)
}
pub fn within(t: &Terms, q: &Decimal) -> bool {
    let percent = if t.advance && t.unit == Unit::Kg {
        105
    } else {
        100
    };
    q * 100 <= &t.requested * percent
}
/// The charge for the greatest whole gram that advance permission could cover. Pieces never exceed the request.
pub fn maximum(t: &Terms) -> Decimal {
    if t.unit != Unit::Kg {
        return amount(t, &t.requested);
    }
    let most = (&t.requested * Decimal::from(105) / Decimal::from(100))
        .with_scale_round(0, RoundingMode::Down)
        .min(Decimal::from(1_000_000));
    amount(t, &most)
}
pub fn key(line: &str, version: u64) -> String {
    format!("{line}:{version}")
}
pub fn deadline(now: i64, until: i64, asked: Outcome) -> Outcome {
    if now >= until {
        Outcome::Expired
    } else {
        asked
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn receipts() {
        let t = Terms {
            name: "Grapes".into(),
            price: "4.50".parse().unwrap(),
            unit: Unit::Kg,
            requested: 750.into(),
            advance: false,
        };
        for (q, total) in [(750, "5.38"), (735, "5.31"), (810, "5.65"), (0, "2.00")] {
            assert_eq!(
                (amount(&t, &q.into()) + Decimal::from(2)).to_string(),
                total
            )
        }
    }
    #[test]
    fn expiry_wins_at_equality() {
        assert_eq!(deadline(599, 600, Outcome::Approved), Outcome::Approved);
        for now in [600, 601] {
            assert_eq!(deadline(now, 600, Outcome::Approved), Outcome::Expired)
        }
    }
}
