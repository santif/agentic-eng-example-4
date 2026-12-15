use messages::*;
use sales::{
    Command, Intent,
    integration::{publish, translate},
};
use sales_domain::{Basket, Offer, Order, workflows::*};

#[derive(Default)]
pub struct Sales {
    pub offers: Lines<Offer>,
    pub baskets: Lines<Basket>,
    pub orders: Lines<Order>,
}
impl Sales {
    pub fn command(
        &mut self,
        actor: &str,
        cmd: Command,
        time: i64,
        id: &str,
    ) -> Decision<Vec<Event>> {
        let now = DecisionTime(time);
        let facts = match cmd.intent() {
            Intent::Basket(cmd) => {
                let current = self.baskets.get(actor).cloned().unwrap_or_default();
                let c = change_basket(current, &self.offers, actor, cmd, now, id)
                    .map_err(sales::integration::refusal)?;
                self.baskets.insert(actor.into(), c.next.basket);
                if let Some((key, order)) = c.next.order {
                    self.orders.insert(key.0, order);
                }
                c.facts
            }
            Intent::Answer(cmd) => {
                let id = cmd.target.order.0.clone();
                let c = answer_weight_proposal(self.orders.get(&id).cloned(), actor, cmd, now)
                    .map_err(|e| sales::integration::refusal(e.into()))?;
                self.orders.insert(id, c.order);
                vec![c.fact]
            }
            Intent::Catalogue(edit) => {
                let previous = self.offers.get(&edit.product).cloned();
                let change = edit_offer(previous, edit, id).map_err(sales::integration::refusal)?;
                self.offers.insert(change.next.0, change.next.1);
                change.facts
            }
        };
        Ok(facts.into_iter().map(publish).collect())
    }
    pub fn react(&mut self, event: Event, time: i64) -> Decision<Vec<Event>> {
        let Some(cmd) = translate(event) else {
            return Ok(vec![]);
        };
        let id = cmd.order_id().to_owned();
        let order = self.orders.get(&id).cloned().ok_or(Refusal::MissingOrder)?;
        let c = apply_preparation(order, cmd, DecisionTime(time))
            .map_err(sales::integration::refusal)?;
        self.orders.insert(id, c.next);
        Ok(c.facts.into_iter().map(publish).collect())
    }
}
