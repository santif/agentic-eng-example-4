use messages::*;
#[path = "support/sales_store.rs"]
mod store;
use sales::Command;
use sales_domain::Order;
use store::Sales;
impl Sales {
    fn expire(&mut self, id: &str, line: &str, v: u64, now: i64) -> Vec<Event> {
        let Some(order) = self.orders.remove(id) else {
            return vec![];
        };
        let target = sales_domain::workflows::ProposalKey::new(id.into(), line.into(), v);
        let change =
            sales_domain::workflows::expire_weight_proposal(order, target, DecisionTime(now));
        self.orders.insert(id.into(), change.next);
        change
            .facts
            .into_iter()
            .map(sales::integration::publish)
            .collect()
    }
}

fn setup() -> Sales {
    let line = Terms {
        name: "Grapes".into(),
        unit: Unit::Kg,
        price: decimal("4.50", 2).unwrap(),
        requested: 750.into(),
        advance: false,
    };
    let o = Order {
        customer: "c".into(),
        lines: Lines::from([("g".into(), line)]),
        placed: 0,
        proposals: Lines::new(),
        packed: Lines::new(),
        stage: sales_domain::OrderStage::Preparing,
    };
    Sales {
        orders: Lines::from([("o".into(), o)]),
        ..Sales::default()
    }
}
fn measurement(version: u64) -> Event {
    Event::ExcessWeightMeasured {
        order: "o".into(),
        line: "g".into(),
        quantity: 810.into(),
        version,
    }
}
fn withdraw() -> Event {
    Event::WithdrawalRequested {
        order: "o".into(),
        line: "g".into(),
        version: 1,
    }
}
fn answer(approve: bool) -> Command {
    Command::Answer {
        order: "o".into(),
        line: "g".into(),
        version: 1,
        approve,
    }
}
fn submission(revision: u64, q: i32, v: u64) -> Event {
    Event::PickingSubmitted {
        order: "o".into(),
        revision,
        lines: Lines::from([(
            "g".into(),
            v1::Packed {
                quantity: q.into(),
                version: v,
                reason: String::new(),
            },
        )]),
    }
}

#[test]
fn withdrawal_before_opening_survives_redelivery() {
    let mut s = setup();
    let r = s.react(withdraw(), 20).unwrap();
    assert!(matches!(
        r[0],
        Event::WeightProposalResolved {
            outcome: v1::Outcome::Withdrawn,
            ..
        }
    ));
    assert!(s.react(measurement(1), 21).unwrap().is_empty());
    assert!(s.react(withdraw(), 22).unwrap().is_empty());
    assert_eq!(s.react(measurement(2), 23).unwrap().len(), 1);
    assert!(s.command("c", answer(true), 24, "x").is_err());
    assert_eq!(s.orders["o"].proposals["g:2"].outcome(), None);
}
#[test]
fn owner_and_exact_pack_are_required() {
    let mut s = setup();
    s.react(measurement(1), 0).unwrap();
    assert!(s.command("stranger", answer(true), 4, "x").is_err());
    s.command("c", answer(true), 5, "x").unwrap();
    for (i, q, v) in [(1, 809, 1), (2, 810, 2)] {
        assert!(matches!(
            s.react(submission(i, q, v), 7).unwrap()[0],
            Event::PickingCorrectionRequested { .. }
        ));
        assert!(s.orders["o"].stage.total().is_none());
    }
    assert!(matches!(
        s.react(submission(3, 810, 1), 8).unwrap()[0],
        Event::OrderReadyForPickup { .. }
    ));
    assert_eq!(s.orders["o"].stage.total().unwrap().to_string(), "3.65");
    assert!(s.react(submission(3, 810, 1), 9).unwrap().is_empty());
}
#[test]
fn first_resolution_is_final() {
    for now in [599999, 600000, 600001] {
        for first in [
            Outcome::Approved,
            Outcome::Declined,
            Outcome::Withdrawn,
            Outcome::Expired,
        ] {
            let mut s = setup();
            s.react(measurement(1), 0).unwrap();
            let mut events = match first {
                Outcome::Approved | Outcome::Declined => s
                    .command("c", answer(first == Outcome::Approved), now, "x")
                    .unwrap(),
                Outcome::Withdrawn => s.react(withdraw(), now).unwrap(),
                Outcome::Expired => s.expire("o", "g", 1, now),
            };
            events.extend(s.react(withdraw(), now + 1).unwrap());
            events.extend(s.expire("o", "g", 1, now + 1));
            assert_eq!(events.len(), 1);
            let expected = if now >= 600000 || first == Outcome::Expired {
                Outcome::Expired
            } else {
                first
            };
            assert_eq!(s.orders["o"].proposals["g:1"].outcome(), Some(expected));
        }
    }
}
#[test]
fn advance_preference_is_an_exact_bound() {
    for (q, allowed) in [(787, true), (788, false)] {
        let mut s = setup();
        s.orders
            .get_mut("o")
            .unwrap()
            .lines
            .get_mut("g")
            .unwrap()
            .advance = true;
        s.react(submission(1, q, 1), 1).unwrap();
        assert_eq!(s.orders["o"].stage.total().is_some(), allowed)
    }
}

fn selected() -> Sales {
    let mut s = setup();
    let t = s.orders["o"].lines["g"].clone();
    s.offers.insert(
        "g".into(),
        sales_domain::Offer {
            name: t.name,
            unit: t.unit,
            price: Money::price(t.price).unwrap(),
            published: true,
            version: 1,
            image: "g".into(),
            previous: None,
        },
    );
    s.command(
        "c",
        Command::Set {
            product: "g".into(),
            quantity: 750.into(),
            version: 0,
        },
        1,
        "request",
    )
    .unwrap();
    s
}
#[test]
fn terms_survive_edits() {
    let mut s = selected();
    let place = || Command::Place {
        version: 1,
        advance: false,
    };
    s.offers.get_mut("g").unwrap().name = "Different".into();
    assert_eq!(
        s.command("c", place(), 2, "next").unwrap_err(),
        Refusal::TermsChanged
    );
    assert_eq!(s.baskets["c"].lines["g"].requested, 750);
    let o = s.offers.get_mut("g").unwrap();
    o.name = "Grapes".into();
    o.version += 2;
    s.command("c", place(), 3, "next").unwrap();
    s.offers.get_mut("g").unwrap().price = Money::price(99.into()).unwrap();
    assert_eq!(s.orders["next"].lines["g"].price.to_string(), "4.50");
}
#[test]
fn stale_snapshot_cannot_overwrite_newer_pack() {
    let mut s = setup();
    s.react(
        Event::LineChanged {
            order: "o".into(),
            line: "g".into(),
            packed: v1::Packed {
                quantity: 725.into(),
                version: 3,
                reason: String::new(),
            },
        },
        1,
    )
    .unwrap();
    assert!(matches!(
        s.react(submission(1, 730, 2), 2).unwrap()[0],
        Event::PickingCorrectionRequested { .. }
    ));
    assert!(s.orders["o"].stage.total().is_none());
}
#[test]
fn a_new_version_cannot_bypass_a_terminal_decision() {
    let mut s = setup();
    s.react(measurement(1), 0).unwrap();
    s.command("c", answer(false), 10, "x").unwrap();
    assert!(matches!(
        s.react(submission(1, 740, 2), 12).unwrap()[0],
        Event::PickingCorrectionRequested { .. }
    ));
}
#[test]
fn flexible_order_cannot_open_an_unnecessary_proposal() {
    let mut s = setup();
    s.orders
        .get_mut("o")
        .unwrap()
        .lines
        .get_mut("g")
        .unwrap()
        .advance = true;
    let mut pack = measurement(1);
    if let Event::ExcessWeightMeasured { quantity, .. } = &mut pack {
        *quantity = 787.into()
    }
    assert!(s.react(pack, 1).is_err());
}
#[test]
fn later_order_does_not_inherit_advance_permission() {
    let mut s = selected();
    s.command(
        "c",
        Command::Place {
            version: 1,
            advance: true,
        },
        2,
        "first",
    )
    .unwrap();
    s.command(
        "c",
        Command::Set {
            product: "g".into(),
            quantity: 750.into(),
            version: 2,
        },
        3,
        "x",
    )
    .unwrap();
    s.command(
        "c",
        Command::Place {
            version: 3,
            advance: false,
        },
        4,
        "second",
    )
    .unwrap();
    assert!(s.orders["first"].lines["g"].advance);
    assert!(!s.orders["second"].lines["g"].advance);
}

#[test]
fn cents_match_the_integer_oracle_across_half_cent_ties() {
    let mut terms = setup().orders["o"].lines["g"].clone();
    for cents in [1_i64, 5, 99, 250, 450, 99999, 100000000] {
        terms.price = decimal(&format!("{}.{:02}", cents / 100, cents % 100), 2).unwrap();
        for grams in (1..=1000).chain([12345, 999999, 1000000]) {
            let expected = (grams * cents + 500) / 1000;
            let amount = sales_domain::amount(&terms, &grams.into());
            assert_eq!(
                format!("{amount:.2}"),
                format!("{}.{:02}", expected / 100, expected % 100)
            );
        }
    }
}
#[test]
fn corrections_notify_the_customer_and_keep_the_receipt_open() {
    let mut s = setup();
    let events = s.react(submission(1, 810, 1), 10).unwrap();
    assert!(
        matches!(events.as_slice(),[Event::PickingCorrectionRequested{..},Event::ProgressChanged{customer,..}] if customer=="c")
    );
    assert_eq!(s.orders["o"].stage.total().cloned(), None);
    assert!(s.react(submission(1, 735, 2), 11).unwrap().is_empty());
    assert!(matches!(
        s.react(submission(2, 735, 2), 12).unwrap()[0],
        Event::OrderReadyForPickup { .. }
    ));
}

fn flexible() -> Sales {
    let mut s = setup();
    s.orders
        .get_mut("o")
        .unwrap()
        .lines
        .get_mut("g")
        .unwrap()
        .advance = true;
    s
}
fn weighed(quantity: i32, version: u64) -> Event {
    Event::ExcessWeightMeasured {
        order: "o".into(),
        line: "g".into(),
        quantity: quantity.into(),
        version,
    }
}
fn packed(quantity: i32, version: u64) -> Event {
    Event::LineChanged {
        order: "o".into(),
        line: "g".into(),
        packed: v1::Packed {
            quantity: quantity.into(),
            version,
            reason: String::new(),
        },
    }
}
#[test]
fn missing_preference_asks_first() {
    let place: Command = serde_json::from_str(r#"{"action":"place","version":1}"#).unwrap();
    assert!(matches!(place, Command::Place { advance: false, .. }));
    for raw in ["\"on\"", "1", "null"] {
        let body = format!(r#"{{"action":"place","version":1,"advance":{raw}}}"#);
        assert!(serde_json::from_str::<Command>(&body).is_err());
    }
    let mut s = selected();
    s.command("c", place, 2, "plain").unwrap();
    assert!(!s.orders["plain"].lines["g"].advance);
    let mut s = setup();
    assert_eq!(
        s.react(packed(751, 1), 1).unwrap_err(),
        Refusal::InvalidPack
    );
    assert!(matches!(
        s.react(weighed(751, 1), 2).unwrap()[0],
        Event::WeightProposalOpened { .. }
    ));
}
#[test]
fn checkout_permission_reaches_weighed_lines_only() {
    let mut s = selected();
    s.offers.insert(
        "a".into(),
        sales_domain::Offer {
            name: "Avocado".into(),
            unit: Unit::Each,
            price: Money::price(2.into()).unwrap(),
            published: true,
            version: 1,
            image: "a".into(),
            previous: None,
        },
    );
    s.command(
        "c",
        Command::Set {
            product: "a".into(),
            quantity: 2.into(),
            version: 1,
        },
        2,
        "x",
    )
    .unwrap();
    assert!(s.baskets["c"].lines.values().all(|t| !t.advance));
    let events = s
        .command(
            "c",
            Command::Place {
                version: 2,
                advance: true,
            },
            3,
            "flex",
        )
        .unwrap();
    let Event::OrderPlaced { lines, .. } = &events[0] else {
        panic!("expected a placement")
    };
    assert_eq!(lines, &v1::map_lines(s.orders["flex"].lines.clone()));
    assert!(lines["g"].advance && !lines["a"].advance);
    let wire = serde_json::to_value(&events[0]).unwrap();
    assert_eq!(wire["lines"]["g"]["advance"], true);
    assert_eq!(wire["lines"]["a"]["advance"], false);
    let pack = |q: i32| v1::Packed {
        quantity: q.into(),
        version: 1,
        reason: String::new(),
    };
    let submit = |revision, pieces| Event::PickingSubmitted {
        order: "flex".into(),
        revision,
        lines: Lines::from([("g".into(), pack(787)), ("a".into(), pack(pieces))]),
    };
    assert!(matches!(
        &s.react(submit(1, 3), 4).unwrap()[0],
        Event::PickingCorrectionRequested { line, .. } if line == "a"
    ));
    assert!(matches!(
        s.react(submit(2, 2), 5).unwrap()[0],
        Event::OrderReadyForPickup { .. }
    ));
    assert_eq!(s.orders["flex"].stage.total().unwrap().to_string(), "7.54");
}
#[test]
fn maximum_charge_stops_at_the_greatest_whole_gram() {
    let grapes = |requested: i32, advance| Terms {
        requested: requested.into(),
        advance,
        ..setup().orders["o"].lines["g"].clone()
    };
    assert_eq!(
        sales_domain::maximum(&grapes(750, false)).to_string(),
        "3.54"
    );
    assert_eq!(
        sales_domain::amount(&grapes(750, false), &788.into()).to_string(),
        "3.55"
    );
    for requested in [1, 19, 20, 333, 750, 1000, 20_000] {
        let most = (requested..requested + requested / 10 + 2)
            .take_while(|q| sales_domain::within(&grapes(requested, true), &(*q).into()))
            .last()
            .unwrap();
        assert_eq!(most, requested * 105 / 100);
        assert_eq!(
            sales_domain::maximum(&grapes(requested, false)),
            sales_domain::amount(&grapes(requested, false), &most.into())
        );
        assert!(!sales_domain::within(
            &grapes(requested, false),
            &(requested + 1).into()
        ));
    }
    let pieces = Terms {
        unit: Unit::Each,
        requested: 3.into(),
        advance: true,
        ..grapes(1, true)
    };
    assert!(!sales_domain::within(&pieces, &4.into()));
    assert_eq!(sales_domain::maximum(&pieces).to_string(), "13.50");
    let most = grapes(1_000_000, false);
    assert_eq!(
        sales_domain::maximum(&most),
        sales_domain::amount(&most, &1_000_000.into())
    );
}
#[test]
fn a_pack_beyond_the_allowance_needs_consent_for_that_exact_pack() {
    let mut s = flexible();
    assert!(matches!(
        s.react(weighed(788, 1), 1).unwrap()[0],
        Event::WeightProposalOpened { .. }
    ));
    assert!(matches!(
        s.react(submission(1, 787, 1), 2).unwrap()[0],
        Event::PickingCorrectionRequested { .. }
    ));
    s.command("c", answer(true), 3, "x").unwrap();
    for (revision, q, v) in [(2, 787, 1), (3, 789, 1), (4, 788, 2)] {
        assert!(matches!(
            s.react(submission(revision, q, v), 4).unwrap()[0],
            Event::PickingCorrectionRequested { .. }
        ));
        assert!(s.orders["o"].stage.total().is_none());
    }
    assert!(matches!(
        s.react(submission(5, 788, 1), 5).unwrap()[0],
        Event::OrderReadyForPickup { .. }
    ));
    assert_eq!(s.orders["o"].stage.total().unwrap().to_string(), "3.55");
}
#[test]
fn a_withdrawn_request_cannot_authorize_but_the_allowance_still_applies() {
    let mut s = flexible();
    s.react(weighed(810, 1), 1).unwrap();
    s.react(withdraw(), 2).unwrap();
    assert_eq!(
        s.command("c", answer(true), 3, "x").unwrap_err(),
        Refusal::AlreadyResolved
    );
    assert_eq!(
        s.react(packed(810, 1), 4).unwrap_err(),
        Refusal::InvalidPack
    );
    assert_eq!(
        s.react(packed(788, 2), 5).unwrap_err(),
        Refusal::InvalidPack
    );
    assert!(matches!(
        s.react(packed(787, 2), 6).unwrap()[0],
        Event::ProgressChanged { .. }
    ));
    assert!(matches!(
        s.react(submission(1, 787, 2), 7).unwrap()[0],
        Event::OrderReadyForPickup { .. }
    ));
    assert_eq!(s.orders["o"].stage.total().unwrap().to_string(), "3.54");
}

#[test]
fn estimates_follow_the_decision_before_the_packing_update() {
    for (approved, when, expected) in [
        (true, 10, "3.65"),
        (false, 10, "0.00"),
        (true, 600_000, "0.00"),
    ] {
        let mut s = setup();
        s.react(measurement(1), 0).unwrap();
        assert_eq!(s.orders["o"].estimate().to_string(), "3.38");
        s.command("c", answer(approved), when, "x").unwrap();
        let order = &s.orders["o"];
        assert_eq!(format!("{:.2}", order.estimate()), expected);
        assert!(order.stage.total().is_none() && order.packed.is_empty());
    }
}

#[test]
fn catalogue_edits_and_refresh_respect_frozen_units() {
    let mut s = Sales::default();
    let edit = |product: &str, version, unit, price: i32, published| Command::Offer {
        product: product.into(),
        version,
        unit,
        price: price.into(),
        published,
        name: " Grapes ".into(),
    };
    for (cmd, why) in [
        (edit("", 0, Unit::Kg, 0, true), Refusal::InvalidOffer),
        (edit("missing", 0, Unit::Kg, 2, true), Refusal::OfferChanged),
        (
            edit("", 0, Unit::Kg, 1_000_001, true),
            Refusal::InvalidOffer,
        ),
    ] {
        assert_eq!(s.command("m", cmd, 0, "g").unwrap_err(), why);
        assert!(s.offers.is_empty());
    }
    s.command("m", edit("", 0, Unit::Kg, 2, true), 0, "g")
        .unwrap();
    assert_eq!(s.offers["g"].name, "Grapes");
    s.command(
        "c",
        Command::Set {
            product: "g".into(),
            quantity: 450.into(),
            version: 0,
        },
        0,
        "x",
    )
    .unwrap();
    s.command("m", edit("g", 1, Unit::Kg, 3, false), 0, "x")
        .unwrap();
    assert_eq!(
        s.offers["g"].previous.as_ref().unwrap().as_decimal(),
        &Decimal::from(2)
    );
    let refresh = || Command::Refresh { version: 1 };
    assert_eq!(
        s.command("c", refresh(), 0, "x").unwrap_err(),
        Refusal::Unavailable
    );
    assert_eq!(
        s.command("m", edit("g", 1, Unit::Kg, 4, true), 0, "x")
            .unwrap_err(),
        Refusal::OfferChanged
    );
    s.command("m", edit("g", 2, Unit::Each, 5, true), 0, "x")
        .unwrap();
    assert_eq!(
        s.command("c", refresh(), 0, "x").unwrap_err(),
        Refusal::UnitChanged
    );
    assert_eq!(s.baskets["c"].lines["g"].price, 2);
    s.command("m", edit("g", 3, Unit::Kg, 6, true), 0, "x")
        .unwrap();
    s.command("c", refresh(), 0, "x").unwrap();
    assert_eq!(s.baskets["c"].lines["g"].price, 6);
    assert_eq!(s.baskets["c"].version, 2);
}

#[test]
fn withdrawals_require_a_weighed_line_and_positive_version() {
    let mut s = setup();
    let invalid = Event::WithdrawalRequested {
        order: "o".into(),
        line: "g".into(),
        version: 0,
    };
    assert_eq!(
        s.react(invalid, 20).unwrap_err(),
        Refusal::InvalidMeasurement
    );
    s.orders
        .get_mut("o")
        .unwrap()
        .lines
        .get_mut("g")
        .unwrap()
        .unit = Unit::Each;
    assert_eq!(
        s.react(withdraw(), 21).unwrap_err(),
        Refusal::InvalidMeasurement
    );
    assert!(s.orders["o"].proposals.is_empty());
}
