//! Exercise the production pure functions with exactly one sanctioned sample.
use fulfillment_domain::{Fulfillment, needs_consent};
use messages::*;
use sales_domain::{amount, deadline};
fn main() {
    let mut args = std::env::args().skip(1);
    let operation = args.next().expect("computation");
    let value = args.next().expect("input");
    assert!(args.next().is_none());
    let terms = Terms {
        name: "Grapes".into(),
        unit: Unit::Kg,
        price: decimal("4.50", 2).unwrap(),
        requested: 750.into(),
        advance: operation == "AC-005",
    };
    let output = match operation.as_str() {
        "AC-001" => format!(
            "{:?}",
            deadline(value.parse().unwrap(), 600000, Outcome::Approved)
        ),
        "AC-002" => {
            let mut state = Fulfillment::default();
            state
                .react(
                    Event::OrderPlaced {
                        order: "o".into(),
                        customer: "c".into(),
                        lines: Lines::from([("g".into(), terms)]),
                    },
                    0,
                )
                .unwrap();
            let task = state.tasks.get_mut("o").unwrap();
            task.picker = Some("a".into());
            if task.eligible(value.parse().unwrap()) {
                "eligible"
            } else {
                "denied"
            }
            .to_owned()
        }
        "AC-005" if value == "maximum" => format!("{:.2}", sales_domain::maximum(&terms)),
        "AC-003" | "AC-005" => {
            let q = decimal(&value, 0).unwrap();
            match needs_consent(&terms, &q) {
                Ok(ask) => {
                    assert_eq!(ask, !sales_domain::within(&terms, &q));
                    if ask { "ask" } else { "pack" }
                }
                Err(_) => "reject",
            }
            .to_owned()
        }
        "AC-004" => (amount(&terms, &decimal(&value, 0).unwrap()) + Decimal::from(2)).to_string(),
        "AC-006" => decimal(&value, 0)
            .map(|q| q.to_string())
            .unwrap_or_else(|_| "reject".into()),
        _ => panic!("Unknown computation"),
    };
    println!("{output}");
}
