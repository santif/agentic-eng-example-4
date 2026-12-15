//! Sales and Fulfillment exchange only wire events here. Each context keeps its own decision.
mod support;
use fulfillment::Command as Pick;
use fulfillment_domain::{Phase, needs_consent};
use sales::Command;
use support::{picking_store::Fulfillment, sales_store::Sales};
enum Action {
    Claim,
    Measure,
    Submit,
}
use messages::*;
use sales_domain::{Offer, Order, maximum};
use std::collections::VecDeque;

#[derive(Default)]
struct Shop {
    sales: Sales,
    fulfillment: Fulfillment,
    now: i64,
    seen: Vec<Event>,
}
impl Shop {
    fn open() -> Self {
        let mut shop = Shop::default();
        for (id, unit, price) in [("g", Unit::Kg, "4.50"), ("a", Unit::Each, "2.00")] {
            shop.sales.offers.insert(
                id.into(),
                Offer {
                    name: id.into(),
                    unit,
                    price: Money::price(decimal(price, 2).unwrap()).unwrap(),
                    published: true,
                    version: 1,
                    image: id.into(),
                    previous: None,
                },
            );
        }
        shop
    }
    /// Offer each fact to both contexts in order until no new fact appears.
    fn deliver(&mut self, events: Vec<Event>) {
        let mut queue = VecDeque::from(events);
        while let Some(event) = queue.pop_front() {
            self.now += 1;
            queue.extend(self.sales.react(event.clone(), self.now).unwrap());
            queue.extend(self.fulfillment.react(event.clone(), self.now).unwrap());
            self.seen.push(event);
        }
    }
    fn buy(&mut self, order: &str, advance: bool) {
        for (product, quantity) in [("g", 750), ("a", 1)] {
            let version = self.sales.baskets.get("c").map_or(0, |b| b.version);
            let set = Command::Set {
                product: product.into(),
                quantity: quantity.into(),
                version,
            };
            self.sales.command("c", set, self.now, "x").unwrap();
        }
        let version = self.sales.baskets["c"].version;
        let place = Command::Place { version, advance };
        let events = self.sales.command("c", place, self.now, order).unwrap();
        self.deliver(events);
    }
    fn pick(&mut self, order: &str, action: Action, line: &str, quantity: i32) -> Decision<()> {
        self.now += 1;
        let version = self.fulfillment.tasks[order].version;
        let order = order.into();
        let cmd = match action {
            Action::Claim => Pick::Claim { order, version },
            Action::Submit => Pick::Submit { order, version },
            Action::Measure => Pick::Measure {
                order,
                version,
                line: line.into(),
                quantity: quantity.into(),
                reason: String::new(),
            },
        };
        let events = self.fulfillment.command("p", cmd, self.now)?;
        self.deliver(events);
        Ok(())
    }
    fn asked(&self) -> usize {
        let opened = |e: &&Event| matches!(e, Event::WeightProposalOpened { .. });
        self.seen.iter().filter(opened).count()
    }
}

#[test]
fn a_pack_inside_the_allowance_settles_without_a_question() {
    let mut shop = Shop::open();
    shop.buy("o", true);
    let ceiling = maximum(&shop.sales.orders["o"].lines["g"]);
    assert_eq!(ceiling.to_string(), "3.54");
    assert!(shop.fulfillment.tasks["o"].items["g"].terms.advance);
    assert!(!shop.fulfillment.tasks["o"].items["a"].terms.advance);
    shop.pick("o", Action::Claim, "", 0).unwrap();
    shop.pick("o", Action::Measure, "g", 787).unwrap();
    assert_eq!(shop.asked(), 0);
    assert!(shop.fulfillment.tasks["o"].paused.is_none());
    assert_eq!(shop.sales.orders["o"].packed["g"].quantity, 787);
    shop.pick("o", Action::Measure, "a", 1).unwrap();
    shop.pick("o", Action::Submit, "", 0).unwrap();
    assert!(shop.fulfillment.tasks["o"].phase == Phase::Done);
    assert_eq!(
        shop.sales.orders["o"].stage.total().cloned(),
        Some(ceiling + Decimal::from(2))
    );
}
#[test]
fn a_pack_beyond_the_allowance_waits_for_its_own_answer() {
    let mut shop = Shop::open();
    shop.buy("o", true);
    shop.pick("o", Action::Claim, "", 0).unwrap();
    shop.pick("o", Action::Measure, "g", 788).unwrap();
    assert_eq!(shop.asked(), 1);
    assert!(shop.fulfillment.tasks["o"].paused.is_some());
    assert_eq!(
        shop.pick("o", Action::Measure, "g", 787).unwrap_err(),
        Refusal::Waiting
    );
    let answer = Command::Answer {
        order: "o".into(),
        line: "g".into(),
        version: 1,
        approve: true,
    };
    let events = shop.sales.command("c", answer, shop.now, "x").unwrap();
    shop.deliver(events);
    assert_eq!(
        shop.pick("o", Action::Measure, "g", 787).unwrap_err(),
        Refusal::WrongPack
    );
    shop.pick("o", Action::Measure, "g", 788).unwrap();
    shop.pick("o", Action::Measure, "a", 1).unwrap();
    shop.pick("o", Action::Submit, "", 0).unwrap();
    assert!(shop.fulfillment.tasks["o"].phase == Phase::Done);
    assert_eq!(
        shop.sales.orders["o"].stage.total().unwrap().to_string(),
        "5.55"
    );
}
#[test]
fn a_later_order_asks_again_and_the_earlier_one_keeps_its_terms() {
    let mut shop = Shop::open();
    shop.buy("first", true);
    shop.buy("second", false);
    shop.sales.offers.get_mut("g").unwrap().price = Money::price(9.into()).unwrap();
    shop.pick("second", Action::Claim, "", 0).unwrap();
    shop.pick("second", Action::Measure, "g", 751).unwrap();
    assert_eq!(shop.asked(), 1);
    shop.pick("first", Action::Claim, "", 0).unwrap();
    shop.pick("first", Action::Measure, "g", 787).unwrap();
    assert_eq!(shop.asked(), 1);
    let first = &shop.sales.orders["first"];
    assert!(first.lines["g"].advance && first.lines["g"].price.to_string() == "4.50");
    assert!(!shop.sales.orders["second"].lines["g"].advance);
}
#[test]
fn both_contexts_draw_the_same_line_at_every_gram() {
    for advance in [false, true] {
        let terms = Terms {
            name: "g".into(),
            unit: Unit::Kg,
            price: decimal("4.50", 2).unwrap(),
            requested: 750.into(),
            advance,
        };
        let sales = || Sales {
            orders: Lines::from([(
                "o".into(),
                Order {
                    customer: "c".into(),
                    lines: Lines::from([("g".into(), terms.clone())]),
                    placed: 0,
                    proposals: Lines::new(),
                    packed: Lines::new(),
                    stage: sales_domain::OrderStage::Preparing,
                },
            )]),
            ..Sales::default()
        };
        for grams in 600..=900 {
            let quantity = Decimal::from(grams);
            let measured = sales().react(
                Event::ExcessWeightMeasured {
                    order: "o".into(),
                    line: "g".into(),
                    version: 1,
                    quantity: quantity.clone(),
                },
                1,
            );
            let packed = sales().react(
                Event::LineChanged {
                    order: "o".into(),
                    line: "g".into(),
                    packed: v1::Packed {
                        quantity: quantity.clone(),
                        version: 1,
                        reason: String::new(),
                    },
                },
                1,
            );
            let (asks, packs) = match needs_consent(&terms, &quantity) {
                Ok(true) => (true, false),
                Ok(false) => (false, true),
                Err(_) => (false, false),
            };
            assert_eq!(packed.is_ok(), packs, "{grams} g with advance {advance}");
            if grams > 750 {
                assert_eq!(measured.is_ok(), asks, "{grams} g with advance {advance}");
            }
        }
    }
}
