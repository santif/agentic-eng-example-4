//! Typed use cases. Only the repository port may obtain state, time and effects.
use anyhow::Result;
pub use fulfillment_domain::*;
use ports::{Envelope, Input, ResultBody};
use serde_json::{Value, json};

pub struct Service<R>(pub R);
impl<R: ports::Repository<Fulfillment>> Service<R> {
    pub async fn execute(&self, actor: &str, cmd: Command, key: &str) -> ResultBody {
        let input = Input::User {
            actor,
            key,
            body: serde_json::to_value(&cmd)?,
        };
        self.0
            .change(input, |s, now, _| {
                ports::Transition::new(s.command(actor, cmd, now))
            })
            .await
    }
    pub async fn receive(&self, envelope: &Envelope) -> Result<()> {
        self.0
            .change(
                Input::Message {
                    consumer: "fulfillment",
                    envelope,
                },
                |s, now, _| ports::Transition::new(s.react(envelope.event.clone(), now)),
            )
            .await?
            .map_err(|reason| anyhow::anyhow!("{reason}"))?;
        Ok(())
    }
    pub async fn view(&self, actor: &str, now: i64) -> Result<Value> {
        let (_, s) = self.0.read().await?;
        let mut tasks = Vec::new();
        for (id, t) in s.tasks.iter().filter(|(_, t)| !t.done) {
            let mine = t.picker.as_deref() == Some(actor);
            let remaining = mine.then(|| t.items.values().filter(|i| i.packed.is_none()).count());
            tasks.push((
                t.created,
                json!({
                    "id": id, "created": t.created, "version": t.version,
                    "available": t.picker.is_none(), "eligible": t.eligible(now),
                    "mine": mine, "count": t.items.len(),
                    "in_progress": t.picker.is_none() && t.items.values().any(|i| i.frozen.is_some() || i.packed.is_some()),
                "remaining": remaining, "work": mine.then_some(t)
                }),
            ));
        }
        tasks.sort_by_key(|(created, _)| *created);
        Ok(json!({"tasks":tasks.into_iter().map(|(_,t)|t).collect::<Vec<_>>()}))
    }
}
