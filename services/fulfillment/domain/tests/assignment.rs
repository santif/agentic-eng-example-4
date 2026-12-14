use fulfillment_domain::*;
use messages::*;
fn setup() -> Fulfillment {
    let mut state = Fulfillment::default();
    let item = Terms {
        name: "Fruit".into(),
        requested: 750.into(),
        price: decimal("4.50", 2).unwrap(),
        unit: Unit::Kg,
        advance: false,
    };
    state
        .react(
            Event::OrderPlaced {
                order: "o".into(),
                customer: "c".into(),
                lines: Lines::from([("a".into(), item.clone()), ("b".into(), item)]),
            },
            0,
        )
        .unwrap();
    state
}
fn action(action: Action, v: u64, line: &str, weight: i64) -> Command {
    Command {
        action,
        version: v,
        line: line.into(),
        quantity: weight.into(),
        reason: String::new(),
        order: "o".into(),
    }
}
fn resolve(line: &str, outcome: Outcome) -> Event {
    Event::WeightProposalResolved {
        order: "o".into(),
        customer: "c".into(),
        line: line.into(),
        version: 1,
        outcome,
    }
}
#[test]
fn overlapping_waits_and_release_preserve_work() {
    use Action::*;
    let mut f = setup();
    f.command("a", action(Claim, 0, "", 0), 1).unwrap();
    f.command("a", action(Measure, 1, "a", 810), 2).unwrap();
    f.command("a", action(Measure, 2, "b", 825), 3).unwrap();
    f.react(resolve("a", Outcome::Approved), 60_000).unwrap();
    assert!(!f.tasks["o"].eligible(1_500_000));
    f.command("a", action(Measure, 4, "a", 810), 62_000)
        .unwrap();
    f.command("a", action(Release, 5, "", 0), 63_000).unwrap();
    f.command("b", action(Claim, 6, "", 0), 64_000).unwrap();
    f.react(resolve("b", Outcome::Expired), 150_000).unwrap();
    let t = &f.tasks["o"];
    assert_eq!(t.items["a"].packed.as_ref().unwrap().quantity, 810);
    assert_eq!(t.items["b"].packed.as_ref().unwrap().reason, "Expired");
    assert!(!t.eligible(1_049_999));
    assert!(t.eligible(1_050_000));
    assert!(f.command("a", action(Submit, 8, "", 0), 150_001).is_err());
}
#[test]
fn correction_reopens_only_the_flagged_line_and_late_replies_cannot_close() {
    use Action::*;
    let mut f = setup();
    f.command("a", action(Claim, 0, "", 0), 1).unwrap();
    f.command("a", action(Measure, 1, "a", 710), 2).unwrap();
    f.command("a", action(Measure, 2, "b", 725), 3).unwrap();
    f.command("a", action(Submit, 3, "", 0), 4).unwrap();
    f.react(
        Event::PickingCorrectionRequested {
            order: "o".into(),
            line: "b".into(),
            revision: 1,
        },
        5,
    )
    .unwrap();
    assert!(f.tasks["o"].items["a"].packed.is_some());
    assert_eq!(f.tasks["o"].items["b"].replaced[0].quantity, 725);
    f.command("a", action(Measure, 5, "b", 735), 6).unwrap();
    f.command("a", action(Submit, 6, "", 0), 7).unwrap();
    for revision in [1, 2] {
        f.react(
            Event::OrderReadyForPickup {
                order: "o".into(),
                revision,
                customer: "c".into(),
                total: decimal("6.51", 2).unwrap(),
            },
            8,
        )
        .unwrap();
        assert_eq!(f.tasks["o"].done, revision == 2);
    }
}

#[test]
fn whole_grams_are_never_rounded_up_at_the_cap() {
    let mut t = setup().tasks["o"].items["a"].terms.clone();
    for requested in (1_i64..=1000).chain([49999, 900001, 952380]) {
        t.requested = requested.into();
        let low = (requested * 90 + 99) / 100;
        for advance in [true, false] {
            t.advance = advance;
            let high = requested * if advance { 105 } else { 100 } / 100;
            for q in [low - 1, low, requested, high, high + 1] {
                let result = needs_consent(&t, &q.into());
                if q != 0 && q < low {
                    assert_eq!(result, Err(Refusal::TooLight))
                } else {
                    assert_eq!(result, Ok(q > high))
                }
            }
        }
    }
}

#[test]
fn advance_permission_is_applied_per_line_from_the_placed_terms() {
    use Action::*;
    let line = |unit, requested: i32, advance| Terms {
        name: "Fruit".into(),
        requested: requested.into(),
        price: decimal("4.50", 2).unwrap(),
        unit,
        advance,
    };
    let mut f = Fulfillment::default();
    f.react(
        Event::OrderPlaced {
            order: "o".into(),
            customer: "c".into(),
            lines: Lines::from([
                ("a".into(), line(Unit::Kg, 750, true)),
                ("b".into(), line(Unit::Kg, 750, false)),
                ("c".into(), line(Unit::Kg, 750, true)),
                ("p".into(), line(Unit::Each, 2, true)),
            ]),
        },
        0,
    )
    .unwrap();
    f.command("a", action(Claim, 0, "", 0), 1).unwrap();
    let events = f.command("a", action(Measure, 1, "a", 787), 2).unwrap();
    assert!(matches!(
        &events[0],
        Event::LineChanged { packed, .. } if packed.quantity == 787 && packed.version == 1
    ));
    assert!(f.tasks["o"].paused.is_none());
    assert!(matches!(
        f.command("a", action(Measure, 2, "b", 787), 3).unwrap()[0],
        Event::ExcessWeightMeasured { .. }
    ));
    assert!(matches!(
        &f.command("a", action(Measure, 3, "c", 788), 4).unwrap()[0],
        Event::ExcessWeightMeasured { quantity, version: 1, .. } if *quantity == 788
    ));
    assert_eq!(
        f.command("a", action(Measure, 4, "c", 787), 5).unwrap_err(),
        Refusal::Waiting
    );
    assert_eq!(
        f.command("a", action(Measure, 4, "p", 3), 5).unwrap_err(),
        Refusal::TooMany
    );
    let item = &f.tasks["o"].items["c"];
    assert_eq!(item.frozen, Some(788.into()));
    assert!(!item.approved && f.tasks["o"].paused.is_some());
}
