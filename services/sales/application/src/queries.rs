//! Read models are scoped to the authenticated subject before any rendering.
use anyhow::Result;
use messages::*;
use sales_domain::{amount, estimate_line, maximum};
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
pub struct ProposalInfo {
    pub line: String,
    pub quantity: Decimal,
    pub deadline: i64,
    pub version: u64,
    pub outcome: Option<Outcome>,
}
pub struct GetShop<'a> {
    pub customer: &'a str,
}
pub struct ListMyOrders<'a> {
    pub customer: &'a str,
}
pub struct ListOffers;
pub trait ShopReads: Sync {
    fn get_shop(&self, q: GetShop<'_>) -> impl Future<Output = Result<ShopView>> + Send;
    fn list_my_orders(
        &self,
        q: ListMyOrders<'_>,
    ) -> impl Future<Output = Result<Vec<OrderDetails>>> + Send;
    fn list_offers(&self, q: ListOffers) -> impl Future<Output = Result<Catalogue>> + Send;
}
pub use sales_domain::workflows::ProposalKey;
pub struct ListDueProposals;
pub struct GetProposal<'a> {
    pub target: &'a ProposalKey,
}
pub trait Deadlines: Sync {
    fn list_due_proposals(
        &self,
        query: ListDueProposals,
    ) -> impl Future<Output = Result<Vec<ProposalKey>>> + Send;
    fn get_proposal(
        &self,
        query: GetProposal<'_>,
    ) -> impl Future<Output = Result<Option<ProposalView>>> + Send;
}
#[derive(Deserialize, Debug)]
pub struct ProposalView {
    pub deadline: i64,
    pub outcome: Option<Outcome>,
}
#[derive(Deserialize, Serialize, Clone)]
pub struct OfferView {
    pub name: String,
    pub unit: Unit,
    pub price: Decimal,
    pub published: bool,
    pub version: u64,
    pub image: String,
    pub previous: Option<Decimal>,
}
#[derive(Serialize)]
pub struct Catalogue {
    pub offers: Lines<OfferView>,
}
#[derive(Default, Deserialize)]
pub struct BasketRows {
    pub version: u64,
    pub lines: Lines<Terms>,
}
#[derive(Deserialize)]
pub struct OrderRows {
    pub placed: i64,
    pub proposals: Lines<ProposalInfo>,
    pub packed: Lines<Packed>,
    pub lines: Lines<Terms>,
    pub total: Option<Decimal>,
    pub revision: u64,
}
#[derive(Serialize)]
pub struct ShopView {
    pub offers: Lines<OfferView>,
    pub basket: Vec<BasketLine>,
    pub has_weight: bool,
    pub version: u64,
    pub changed: bool,
    pub estimate: String,
    pub orders: Vec<OrderDetails>,
}
#[derive(Serialize)]
pub struct BasketLine {
    pub id: String,
    pub terms: Terms,
    pub cost: String,
    pub maximum: String,
    pub changed: bool,
    pub offer: Option<OfferView>,
}
#[derive(Serialize)]
pub struct OrderDetails {
    pub id: String,
    pub placed: i64,
    pub status: &'static str,
    pub total: Option<String>,
    pub estimate: String,
    pub items: Vec<OrderLine>,
    pub history: Lines<ProposalInfo>,
}
#[derive(Serialize)]
pub struct OrderLine {
    pub id: String,
    pub terms: Terms,
    pub packed: Option<Packed>,
    pub amount: String,
    pub maximum: String,
    pub proposal: Option<Choice>,
}
#[derive(Serialize)]
pub struct Choice {
    pub info: ProposalInfo,
    pub proposed: String,
    pub difference: String,
    pub omitted: String,
    pub accepted: String,
}

pub fn get_shop(
    mut offers: Lines<OfferView>,
    basket: BasketRows,
    orders: Lines<OrderRows>,
) -> ShopView {
    offers.retain(|_, o| o.published);
    for o in offers.values_mut() {
        o.previous = None
    }
    let mut estimate = Decimal::from(0);
    let mut lines = Vec::new();
    for (id, terms) in basket.lines {
        let offer = offers.get(&id).cloned();
        let changed = !offer.as_ref().is_some_and(|o| {
            o.price == terms.price && o.unit == terms.unit && o.name == terms.name
        });
        let cost = amount(&terms, &terms.requested);
        estimate += &cost;
        lines.push(BasketLine {
            id,
            offer,
            changed,
            cost: format!("{cost:.2}"),
            maximum: format!("{:.2}", maximum(&terms)),
            terms,
        })
    }
    ShopView {
        offers,
        has_weight: lines.iter().any(|x| x.terms.unit == Unit::Kg),
        changed: lines.iter().any(|x| x.changed),
        basket: lines,
        version: basket.version,
        estimate: format!("{estimate:.2}"),
        orders: list_my_orders(orders),
    }
}
pub fn list_my_orders(rows: Lines<OrderRows>) -> Vec<OrderDetails> {
    let mut orders: Vec<_> = rows
        .into_iter()
        .map(|(id, row)| order_details(id, row))
        .collect();
    orders.sort_by_key(|o| std::cmp::Reverse(o.placed));
    orders
}
fn order_details(id: String, mut o: OrderRows) -> OrderDetails {
    // A withdrawal received before measurement never opened a customer request.
    o.proposals.retain(|_, p| p.quantity > 0);
    let mut latest = Lines::<&ProposalInfo>::new();
    for proposal in o.proposals.values() {
        if latest
            .get(&proposal.line)
            .is_none_or(|p| p.version < proposal.version)
        {
            latest.insert(proposal.line.clone(), proposal);
        }
    }
    let costs: Lines<_> = o
        .lines
        .iter()
        .map(|(l, t)| {
            (
                l.clone(),
                estimate_line(
                    o.packed.get(l),
                    latest
                        .get(l)
                        .and_then(|p| p.outcome.map(|r| (r, &p.quantity))),
                    t,
                ),
            )
        })
        .collect();
    let sum: Decimal = costs.values().cloned().sum();
    let status = match &o.total {
        None if o.revision > 0 => "Delayed · checking packed items",
        None => "Preparing",
        Some(_)
            if sales_domain::Settlement::for_packs(&o.packed)
                == sales_domain::Settlement::Unfulfilled =>
        {
            "Unfulfilled"
        }
        Some(_) => "Ready for pickup",
    };
    let items = o
        .lines
        .into_iter()
        .map(|(id, terms)| {
            let cost = &costs[&id];
            let proposal = latest.get(&id).copied().map(|p| {
                let proposed = amount(&terms, &p.quantity);
                Choice {
                    info: p.clone(),
                    proposed: format!("{proposed:.2}"),
                    difference: format!("{:.2}", &proposed - amount(&terms, &terms.requested)),
                    omitted: format!("{:.2}", (&sum - cost).with_scale(2)),
                    accepted: format!("{:.2}", &sum - cost + &proposed),
                }
            });
            OrderLine {
                packed: o.packed.get(&id).cloned(),
                id,
                amount: format!("{cost:.2}"),
                maximum: format!("{:.2}", maximum(&terms)),
                terms,
                proposal,
            }
        })
        .collect();
    OrderDetails {
        id,
        placed: o.placed,
        status,
        total: o.total.map(|v| format!("{v:.2}")),
        estimate: format!("{sum:.2}"),
        items,
        history: o.proposals,
    }
}

impl<R: ShopReads> ShopReads for super::Service<R> {
    async fn get_shop(&self, q: GetShop<'_>) -> Result<ShopView> {
        self.0.get_shop(q).await
    }
    async fn list_my_orders(&self, q: ListMyOrders<'_>) -> Result<Vec<OrderDetails>> {
        self.0.list_my_orders(q).await
    }
    async fn list_offers(&self, q: ListOffers) -> Result<Catalogue> {
        self.0.list_offers(q).await
    }
}
