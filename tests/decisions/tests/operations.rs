//! Run the public services against deterministic, process-local transaction boundaries.
use fulfillment_domain::Task;
use messages::*;
use ports::{Envelope, Input, Receipt, ResultBody};
use sales_domain::{
    Basket, Offer, Order,
    workflows::{Change, Checkout, OfferLookup},
};
use std::sync::Mutex;
use uuid::Uuid;

fn event(kind: &str) -> Envelope {
    let event: Event =
        serde_json::from_value(samples().into_iter().find(|v| v["kind"] == kind).unwrap()).unwrap();
    Envelope {
        id: Uuid::nil(),
        source: event.source().into(),
        revision: 1,
        contract: 1,
        occurred_at: 0,
        correlation: Uuid::nil(),
        cause: None,
        event,
    }
}
fn samples() -> Vec<serde_json::Value> {
    serde_json::from_str(include_str!("../../../contracts/event-examples.json")).unwrap()
}
#[test]
fn integration_payloads_round_trip() {
    for payload in samples() {
        let event: Event = serde_json::from_value(payload.clone()).unwrap();
        assert!(event.valid_payload(), "{payload}");
        assert_eq!(serde_json::to_value(event).unwrap(), payload)
    }
    let mut incomplete = serde_json::to_value(event("OrderPlaced").event).unwrap();
    incomplete["lines"]["grapes"]
        .as_object_mut()
        .unwrap()
        .remove("advance");
    assert!(serde_json::from_value::<Event>(incomplete).is_err());
}

fn receipt(outcome: Option<Outcome>) -> Receipt {
    Receipt {
        id: Uuid::nil(),
        at: 1,
        outcome: outcome.map(|o| o.try_into().unwrap()),
    }
}

#[derive(Default)]
struct Commercial {
    offers: Mutex<Lines<Offer>>,
    basket: Mutex<Basket>,
    order: Mutex<Option<Order>>,
    published: Mutex<Vec<Event>>,
}
impl sales::CatalogueWrite for Commercial {
    async fn edit_offer(
        &self,
        _: Input<'_>,
        id: &str,
        decide: impl FnOnce(Option<Offer>, &str) -> Decision<Change<(String, Offer)>> + Send,
    ) -> ResultBody {
        let mut offers = self.offers.lock().unwrap();
        Ok(decide(offers.get(id).cloned(), "grapes").map(|change| {
            let (key, offer) = change.next;
            offers.insert(key, offer);
            receipt(None)
        }))
    }
}
impl sales::BasketWrite for Commercial {
    async fn update_basket(
        &self,
        _: Input<'_>,
        customer: &str,
        _: Option<&str>,
        decide: impl FnOnce(Basket, &dyn OfferLookup, DecisionTime, &str) -> Decision<Change<Checkout>>
        + Send,
    ) -> ResultBody {
        assert_eq!(customer, "customer-1");
        let mut basket = self.basket.lock().unwrap();
        let offers = self.offers.lock().unwrap();
        Ok(
            decide(basket.clone(), &*offers, DecisionTime(1), "order-1").map(|change| {
                *basket = change.next.basket;
                if let Some((_, order)) = change.next.order {
                    *self.order.lock().unwrap() = Some(order)
                }
                receipt(None)
            }),
        )
    }
}
impl sales::OrderWrite for Commercial {
    async fn update_order(
        &self,
        _: Input<'_>,
        id: &str,
        decide: impl FnOnce(Option<Order>, DecisionTime) -> Decision<Option<sales::OrderChange>> + Send,
    ) -> ResultBody {
        assert_eq!(id, "order-1");
        let mut order = self.order.lock().unwrap();
        Ok(decide(order.clone(), DecisionTime(10)).map(|change| {
            if let Some(change) = change {
                self.published
                    .lock()
                    .unwrap()
                    .extend(change.facts.into_iter().map(sales::integration::publish));
                *order = Some(change.order);
                receipt(change.receipt)
            } else {
                receipt(None)
            }
        }))
    }
}
#[tokio::test]
async fn answer_returns_only_the_committed_decision() {
    use sales::Command::*;
    let sales = sales::Service(Commercial::default());
    let excess = event("ExcessWeightMeasured");
    assert!(sales.receive(&excess).await.is_err());
    let mut foreign = excess.clone();
    foreign.source = "sales".into();
    assert!(sales.receive(&foreign).await.is_err());
    let actor = "customer-1";
    sales
        .execute(
            "merchant",
            Offer {
                product: String::new(),
                name: "Grapes".into(),
                unit: Unit::Kg,
                price: 450.into(),
                published: true,
                version: 0,
            },
            "edit",
        )
        .await
        .unwrap()
        .unwrap();
    sales
        .execute(
            actor,
            Set {
                product: "grapes".into(),
                quantity: 750.into(),
                version: 0,
            },
            "add",
        )
        .await
        .unwrap()
        .unwrap();
    sales
        .execute(actor, Refresh { version: 1 }, "refresh")
        .await
        .unwrap()
        .unwrap();
    sales
        .execute(
            actor,
            Place {
                version: 2,
                advance: false,
            },
            "buy",
        )
        .await
        .unwrap()
        .unwrap();
    sales.receive(&excess).await.unwrap();
    sales.receive(&excess).await.unwrap();
    let answer = || Answer {
        order: "order-1".into(),
        line: "grapes".into(),
        version: 1,
        approve: true,
    };
    assert_eq!(
        sales
            .execute("other", answer(), "x")
            .await
            .unwrap()
            .unwrap_err(),
        Refusal::NotFound
    );
    assert_eq!(
        sales
            .execute(actor, answer(), "first")
            .await
            .unwrap()
            .unwrap()
            .outcome,
        Some(ports::AnswerOutcome::Approved)
    );
    assert_eq!(
        sales
            .execute(actor, answer(), "again")
            .await
            .unwrap()
            .unwrap_err(),
        Refusal::AlreadyResolved
    );
    // A scheduler candidate selected before the answer must not reverse it.
    sales
        .expire(sales::queries::ProposalKey::new(
            "order-1".into(),
            "grapes".into(),
            1,
        ))
        .await
        .unwrap();
    let events = sales.0.published.lock().unwrap();
    assert!(matches!(
        events.as_slice(),
        [
            Event::WeightProposalOpened { .. },
            Event::WeightProposalResolved { .. }
        ]
    ));
    assert_eq!(
        serde_json::to_value(&events[1]).unwrap(),
        serde_json::to_value(event("WeightProposalResolved").event).unwrap()
    );
}

#[derive(Default)]
struct Preparations {
    task: Mutex<Option<Task>>,
    published: Mutex<Vec<Event>>,
}
impl fulfillment::PreparationWrite for Preparations {
    async fn update_preparation(
        &self,
        _: Input<'_>,
        id: &str,
        decide: impl FnOnce(
            Option<Task>,
            DecisionTime,
        ) -> Decision<fulfillment_domain::workflows::Change>
        + Send,
    ) -> ResultBody {
        assert_eq!(id, "order-1");
        let mut task = self.task.lock().unwrap();
        Ok(decide(task.clone(), DecisionTime(2)).map(|change| {
            self.published.lock().unwrap().extend(
                change
                    .facts
                    .into_iter()
                    .map(fulfillment::integration::publish),
            );
            *task = Some(change.next);
            receipt(None)
        }))
    }
}
#[tokio::test]
async fn translated_commands_preserve_an_existing_claim() {
    let picking = fulfillment::Service(Preparations::default());
    let mut other = event("OfferChanged");
    picking.receive(&other).await.unwrap();
    other.contract = 2;
    assert!(picking.receive(&other).await.is_err());
    let mut wrong_source = event("OrderPlaced");
    wrong_source.source = "fulfillment".into();
    assert!(picking.receive(&wrong_source).await.is_err());
    assert!(picking.0.published.lock().unwrap().is_empty());
    let mut order = event("OrderPlaced");
    picking.receive(&order).await.unwrap();
    let claim = || fulfillment::Command::Claim {
        order: "order-1".into(),
        version: 0,
    };
    picking
        .execute("picker", claim(), "claim")
        .await
        .unwrap()
        .unwrap();
    // A second placement envelope for the same order is a semantic duplicate.
    order.id = Uuid::from_u128(2);
    picking.receive(&order).await.unwrap();
    assert_eq!(
        picking
            .execute("other", claim(), "again")
            .await
            .unwrap()
            .unwrap_err(),
        Refusal::StaleTask
    );
    let events = picking.0.published.lock().unwrap();
    assert!(matches!(
        events.as_slice(),
        [
            Event::AssignmentChanged { .. },
            Event::AssignmentChanged { .. }
        ]
    ));
    assert_eq!(
        picking
            .0
            .task
            .lock()
            .unwrap()
            .as_ref()
            .unwrap()
            .picker
            .as_deref(),
        Some("picker")
    );
}

#[test]
fn reject_blank_targets_before_dispatch() {
    for blank in ["", "  "] {
        for invalid in [
            serde_json::json!({"action":"set","product":blank,"quantity":"450","version":1}),
            serde_json::json!({"action":"answer","order":"o","line":blank,"version":1,"approve":true}),
            serde_json::json!({"action":"answer","order":blank,"line":"g","version":1,"approve":true}),
        ] {
            assert!(serde_json::from_value::<sales::Command>(invalid).is_err());
        }
        assert!(
            serde_json::from_value::<fulfillment::Command>(
                serde_json::json!({"action":"claim","order":blank,"version":1})
            )
            .is_err()
        );
        assert!(
            serde_json::from_value::<fulfillment::Command>(
                serde_json::json!({"action":"withdraw","order":"o","line":blank,"version":1})
            )
            .is_err()
        );
    }
}

#[tokio::test]
async fn malformed_placements_never_reach_preparation() {
    for (path, value) in [
        ("/order", serde_json::json!("")),
        ("/lines", serde_json::json!({})),
        ("/lines/grapes/price", serde_json::json!("0")),
        ("/lines/grapes/requested", serde_json::json!("1.5")),
        ("/lines/grapes/unit", serde_json::json!("each")),
    ] {
        let picking = fulfillment::Service(Preparations::default());
        let mut envelope = event("OrderPlaced");
        let mut payload = serde_json::to_value(envelope.event).unwrap();
        payload["lines"]["grapes"]["advance"] = true.into();
        *payload.pointer_mut(path).unwrap() = value;
        envelope.event = serde_json::from_value(payload).unwrap();
        assert!(picking.receive(&envelope).await.is_err(), "{path}");
        assert!(picking.0.task.lock().unwrap().is_none());
    }
}

#[test]
fn customer_command_examples_cover_all_wire_actions() {
    let examples: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("../../../contracts/examples.json")).unwrap();
    let mut actions = std::collections::BTreeSet::new();
    for sample in examples {
        let command: sales::Command = serde_json::from_value(sample.clone()).unwrap();
        assert_eq!(command.role(), "customer");
        assert_eq!(serde_json::to_value(command).unwrap(), sample);
        actions.insert(sample["action"].as_str().unwrap().to_owned());
    }
    assert_eq!(
        actions,
        ["set", "refresh", "place", "answer"]
            .map(String::from)
            .into()
    );
}

#[test]
fn invalid_measurements_and_packs_fail_event_admission() {
    for (kind, path, value) in [
        ("WithdrawalRequested", "/version", serde_json::json!(0)),
        (
            "ExcessWeightMeasured",
            "/quantity",
            serde_json::json!("0.9"),
        ),
        ("WeightProposalResolved", "/line", serde_json::json!(" ")),
        (
            "LineChanged",
            "/packed/reason",
            serde_json::json!("Unavailable"),
        ),
        (
            "PickingSubmitted",
            "/lines/grapes/quantity",
            serde_json::json!("0"),
        ),
        ("PickingSubmitted", "/revision", serde_json::json!(0)),
        ("OrderReadyForPickup", "/total", serde_json::json!("-0.01")),
    ] {
        let mut envelope = event(kind);
        let mut wire = serde_json::to_value(envelope.event).unwrap();
        *wire.pointer_mut(path).unwrap() = value;
        envelope.event = serde_json::from_value(wire).unwrap();
        assert!(envelope.validate().is_err(), "{kind} {path}");
    }
}

#[test]
fn customer_orders_and_shop_use_the_same_latest_visible_measurement() {
    use sales::queries::*;
    let row = |placed| {
        let proposal = |version, quantity: i32, deadline, outcome| ProposalInfo {
            line: "g".into(),
            version,
            quantity: quantity.into(),
            deadline,
            outcome: Some(outcome),
        };
        OrderRows {
            placed,
            revision: 0,
            total: None,
            packed: Lines::new(),
            lines: Lines::from([(
                "g".into(),
                Terms {
                    name: "Fruit".into(),
                    unit: Unit::Kg,
                    price: "4.50".parse().unwrap(),
                    requested: 750.into(),
                    advance: false,
                },
            )]),
            proposals: Lines::from([
                ("g:9".into(), proposal(9, 800, 30, Outcome::Withdrawn)),
                ("g:10".into(), proposal(10, 810, 90, Outcome::Approved)),
            ]),
        }
    };
    let rows = || Lines::from([("old".into(), row(10)), ("recent".into(), row(20))]);
    let visible = list_my_orders(rows());
    let full = get_shop(Lines::default(), BasketRows::default(), rows());
    assert_eq!(visible[0].id, "recent");
    assert_eq!(
        visible[0].items[0].proposal.as_ref().unwrap().info.version,
        10
    );
    assert_eq!(visible[0].estimate, "3.65");
    assert_eq!(
        serde_json::to_value(&visible).unwrap(),
        serde_json::to_value(full.orders).unwrap()
    );
}
