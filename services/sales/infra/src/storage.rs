//! Snapshot format from the first release. Storage annotations stay outside Sales.
use super::*;
#[derive(Serialize, Deserialize)]
#[serde(remote = "Offer")]
struct OfferFields {
    name: String,
    unit: Unit,
    price: Money,
    published: bool,
    version: u64,
    image: String,
    previous: Option<Money>,
}
#[derive(Serialize, Deserialize)]
pub(super) struct StoredOffer(#[serde(with = "OfferFields")] pub Offer);
#[derive(Serialize, Deserialize)]
#[serde(remote = "Basket")]
struct BasketFields {
    lines: Lines<Terms>,
    version: u64,
}
#[derive(Serialize, Deserialize, Default)]
pub(super) struct StoredBasket(#[serde(with = "BasketFields")] pub Basket);

#[derive(Serialize, Deserialize)]
struct StoredProposal {
    line: String,
    version: u64,
    quantity: Decimal,
    deadline: i64,
    outcome: Option<Outcome>,
}
impl From<StoredProposal> for Proposal {
    fn from(p: StoredProposal) -> Self {
        let state = match p.outcome {
            Some(Outcome::Withdrawn) if p.quantity == 0 => ProposalState::WithdrawnBeforeOpening,
            outcome => {
                let m = Measurement {
                    quantity: p.quantity,
                    deadline: p.deadline,
                };
                match outcome {
                    Some(outcome) => ProposalState::Resolved(m, outcome),
                    None => ProposalState::Pending(m),
                }
            }
        };
        Self {
            line: p.line,
            version: p.version,
            state,
        }
    }
}
impl From<Proposal> for StoredProposal {
    fn from(p: Proposal) -> Self {
        let outcome = p.outcome();
        // Only the legacy storage format uses zero for an absent measurement.
        let (quantity, deadline) = match p.state {
            ProposalState::Pending(m) | ProposalState::Resolved(m, _) => (m.quantity, m.deadline),
            ProposalState::WithdrawnBeforeOpening => (0.into(), 0),
        };
        Self {
            outcome,
            line: p.line,
            version: p.version,
            quantity,
            deadline,
        }
    }
}
#[derive(Serialize, Deserialize, Default)]
pub(super) struct Board(pub StoredSales);
#[derive(Default, Serialize, Deserialize)]
pub(super) struct StoredSales {
    pub offers: Lines<StoredOffer>,
    pub baskets: Lines<StoredBasket>,
    pub orders: Lines<StoredOrder>,
}
#[derive(Serialize, Deserialize)]
pub(super) struct StoredOrder {
    customer: String,
    lines: Lines<Terms>,
    placed: i64,
    proposals: Lines<StoredProposal>,
    packed: Lines<Packed>,
    pub total: Option<Decimal>,
    revision: u64,
}
impl From<StoredOrder> for Order {
    fn from(o: StoredOrder) -> Self {
        let stage = match (o.total, o.revision) {
            (Some(total), revision) => OrderStage::Confirmed {
                revision,
                total,
                settlement: Settlement::for_packs(&o.packed),
            },
            (None, 0) => OrderStage::Preparing,
            (None, revision) => OrderStage::Checking(revision),
        };
        Self {
            customer: o.customer,
            lines: o.lines,
            placed: o.placed,
            proposals: o
                .proposals
                .into_iter()
                .map(|(key, value)| (key, value.into()))
                .collect(),
            packed: o.packed,
            stage,
        }
    }
}
impl From<Order> for StoredOrder {
    fn from(o: Order) -> Self {
        Self {
            customer: o.customer,
            lines: o.lines,
            placed: o.placed,
            proposals: o
                .proposals
                .into_iter()
                .map(|(key, value)| (key, value.into()))
                .collect(),
            packed: o.packed,
            total: o.stage.total().cloned(),
            revision: o.stage.revision(),
        }
    }
}

impl OfferLookup for StoredSales {
    fn find(&self, id: &str) -> Option<&Offer> {
        self.offers.get(id).map(|entry| &entry.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sales::queries::{BasketRows, OrderRows, get_shop};
    use serde_json::json;

    #[test]
    fn stored_orders_feed_both_models_without_changing_the_snapshot() {
        for (revision, total, status) in [
            (0, None, "Preparing"),
            (1, None, "Delayed · checking packed items"),
            (2, Some("3.65"), "Ready for pickup"),
        ] {
            let mut row = json!({"customer":"c","placed":5,"revision":revision,"total":total,"packed":{},
                "lines":{"g":{"name":"Fruit","unit":"kg","price":"4.50","requested":"750","advance":false}},
                "proposals":{"g:1":{"version":1,"line":"g","quantity":"810","deadline":100,"outcome":"Approved"}}});
            if total.is_some() {
                row["packed"]["g"] = json!({"version":1,"quantity":"810","reason":""});
            }
            let order = Order::from(serde_json::from_value::<StoredOrder>(row.clone()).unwrap());
            assert_eq!(order.stage.is_final(), total.is_some());
            assert_eq!(order.stage.revision(), revision);
            let canonical = serde_json::to_value(StoredOrder::from(order)).unwrap();
            assert_eq!(canonical, row);
            let data = serde_json::from_value::<OrderRows>(canonical).unwrap();
            let shop = get_shop(
                Lines::new(),
                BasketRows::default(),
                Lines::from([("o".into(), data)]),
            );
            assert_eq!(shop.orders[0].estimate, "3.65");
            assert_eq!(shop.orders[0].status, status);
        }
    }
}

#[test]
fn withdrawn_before_opening_is_never_a_customer_measurement() {
    let raw = serde_json::json!({"customer":"c","placed":10,"revision":0,"total":null,"packed":{},
        "lines":{"g":{"name":"Fruit","unit":"kg","price":"4.50","requested":"750"}},
        "proposals":{"g:1":{"version":1,"line":"g","quantity":"0","deadline":600001,"outcome":"Withdrawn"}}});
    let order = Order::from(serde_json::from_value::<StoredOrder>(raw.clone()).unwrap());
    assert_eq!(order.estimate().to_string(), "3.38");
    for row in [raw, serde_json::to_value(StoredOrder::from(order)).unwrap()] {
        let view = sales::queries::get_shop(
            Lines::new(),
            Default::default(),
            Lines::from([("o".into(), serde_json::from_value(row).unwrap())]),
        );
        let order = &view.orders[0];
        assert_eq!(order.estimate, "3.38");
        assert!(order.history.is_empty());
        assert!(order.items[0].proposal.is_none());
    }
}
