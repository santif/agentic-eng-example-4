//! Typed use cases. Only the repository port may obtain state, time and effects.
use anyhow::Result;
use messages::*;
use ports::{Envelope, Input, ResultBody};
pub use sales_domain::*;
use serde_json::{Value, json};
pub trait Repository: ports::Repository<Sales> {
    fn due_rows(&self) -> impl Future<Output = Result<Vec<(String, String, i64)>>> + Send;
}
pub struct Service<R>(pub R);
impl<R: Repository> Service<R> {
    pub async fn execute(&self, actor: &str, cmd: Command, key: &str) -> ResultBody {
        let input = Input::User {
            actor,
            key,
            body: serde_json::to_value(&cmd)?,
        };
        self.0
            .change(input, |s, now, id| {
                let mut transition = ports::Transition::new(s.command(actor, cmd, now, id));
                if let Ok(events) = &transition.events {
                    transition.outcome = events.iter().find_map(|e| match e {
                        Event::WeightProposalResolved { outcome, .. } => Some(*outcome),
                        _ => None,
                    });
                }
                transition
            })
            .await
    }
    pub async fn receive(&self, envelope: &Envelope) -> Result<()> {
        self.0
            .change(
                Input::Message {
                    consumer: "sales",
                    envelope,
                },
                |s, now, _| ports::Transition::new(s.react(envelope.event.clone(), now)),
            )
            .await?
            .map_err(|reason| anyhow::anyhow!("{reason}"))?;
        Ok(())
    }
    pub async fn expire(&self, id: &str, line: &str, version: u64) -> Result<()> {
        self.0
            .change(Input::Clock, |s, now, _| {
                ports::Transition::new(Ok(s.expire(id, line, version, now)))
            })
            .await?
            .map_err(|reason| anyhow::anyhow!("{reason}"))?;
        Ok(())
    }
    pub async fn due(&self) -> Result<usize> {
        let rows = self.0.due_rows().await?;
        for (id, line, version) in &rows {
            self.expire(id, line, *version as u64).await?
        }
        Ok(rows.len())
    }
    pub async fn proposal(&self, id: &str, line: &str, v: u64) -> Result<Option<Proposal>> {
        Ok(self
            .0
            .read()
            .await?
            .1
            .orders
            .get(id)
            .and_then(|o| o.proposals.get(&key(line, v)).cloned()))
    }
    pub async fn view(&self, actor: &str, merchant: bool) -> Result<Value> {
        let (_, mut s) = self.0.read().await?;
        if merchant {
            return Ok(json!({"offers":s.offers}));
        }
        for offer in s.offers.values_mut() {
            offer.previous = None
        }
        let b = s.baskets.remove(actor).unwrap_or_default();
        let mut changed = false;
        let mut basket = Vec::new();
        let mut estimate = Decimal::from(0);
        for (id, t) in &b.lines {
            let offer = s.offers.get(id).filter(|o| o.published);
            let stale =
                !offer.is_some_and(|o| o.unit == t.unit && o.price == t.price && o.name == t.name);
            changed |= stale;
            let cost = amount(t, &t.requested);
            estimate += &cost;
            let max = maximum(t);
            basket.push(
                json!({"id":id,"terms":t,"cost":format!("{cost:.2}"),"maximum":format!("{max:.2}"),"changed":stale,"offer":offer}),
            )
        }
        let mut orders = Vec::new();
        for (id, o) in s.orders.iter().filter(|(_, o)| o.customer == actor) {
            let sum = o.estimate();
            let mut items = Vec::new();
            for (line, t) in &o.lines {
                let actual = o.packed.get(line);
                let cost = o.estimated_line(line, t);
                let proposal = o
                    .proposals
                    .values()
                    .filter(|p| p.line == *line)
                    .max_by_key(|p| p.version)
                    .map(|p| {
                        let proposed = amount(t, &p.quantity);
                        json!({
                            "info":p,
                            "proposed":format!("{proposed:.2}"),
                            "difference":format!("{:.2}",&proposed-amount(t,&t.requested)),
                            "omitted":format!("{:.2}",(&sum-&cost).with_scale(2)),
                            "accepted":format!("{:.2}",&sum-&cost+&proposed)
                        })
                    });
                items.push(
                    json!({"id":line,"terms":t,"packed":actual,"amount":format!("{cost:.2}"),"maximum":format!("{:.2}",maximum(t)),"proposal":proposal}),
                )
            }
            let status = if o.total.is_none() && o.revision > 0 {
                "Delayed · checking packed items"
            } else if o.total.is_none() {
                "Preparing"
            } else if o.packed.values().all(|p| p.quantity == 0) {
                "Unfulfilled"
            } else {
                "Ready for pickup"
            };
            orders.push((o.placed,json!({"id":id,"placed":o.placed,"status":status,"total":o.total.as_ref().map(|v|format!("{v:.2}")),"estimate":format!("{sum:.2}"),"items":items,"history":o.proposals})))
        }
        orders.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
        s.offers.retain(|_, o| o.published);
        Ok(
            json!({"offers":s.offers,"basket":basket,"has_weight":b.lines.values().any(|line|line.unit==Unit::Kg),"version":b.version,"changed":changed,"estimate":format!("{estimate:.2}"),"orders":orders.into_iter().map(|(_,o)|o).collect::<Vec<_>>()}),
        )
    }
}
