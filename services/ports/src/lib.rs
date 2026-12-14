//! Transport-independent transaction boundary for typed application operations.
use anyhow::Result;
use messages::{Decision, Event};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Envelope {
    pub id: Uuid,
    pub source: String,
    pub revision: i64,
    pub contract: u8,
    pub occurred_at: i64,
    pub correlation: Uuid,
    pub cause: Option<Uuid>,
    pub event: Event,
}

pub type ResultBody = Result<Decision<Value>>;
pub enum Input<'a> {
    User {
        actor: &'a str,
        key: &'a str,
        body: Value,
    },
    Message {
        consumer: &'a str,
        envelope: &'a Envelope,
    },
    Clock,
}

pub struct Transition {
    pub events: Decision<Vec<Event>>,
    pub outcome: Option<messages::Outcome>,
}
impl Transition {
    pub fn new(events: Decision<Vec<Event>>) -> Self {
        Self {
            events,
            outcome: None,
        }
    }
}

pub trait Repository<T>: Send + Sync {
    fn read(&self) -> impl Future<Output = Result<(i64, T)>> + Send;
    fn change(
        &self,
        input: Input<'_>,
        decide: impl FnOnce(&mut T, i64, &str) -> Transition + Send,
    ) -> impl Future<Output = ResultBody> + Send;
}
