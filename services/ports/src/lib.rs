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

impl Envelope {
    pub fn validate(&self) -> Result<()> {
        anyhow::ensure!(
            self.contract == 1 && self.source == self.event.source(),
            "Unexpected event contract or owner"
        );
        anyhow::ensure!(
            self.event.valid_payload(),
            "Invalid version 1 event payload"
        );
        Ok(())
    }
}

/// Stable HTTP and replay vocabulary. Withdrawal is a picker reaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AnswerOutcome {
    Approved,
    Declined,
    Expired,
}
impl TryFrom<messages::Outcome> for AnswerOutcome {
    type Error = anyhow::Error;
    fn try_from(value: messages::Outcome) -> Result<Self> {
        use messages::Outcome;
        Ok(match value {
            Outcome::Approved => Self::Approved,
            Outcome::Declined => Self::Declined,
            Outcome::Expired => Self::Expired,
            Outcome::Withdrawn => {
                anyhow::bail!("A withdrawal cannot acknowledge a customer answer")
            }
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Receipt {
    pub id: Uuid,
    pub at: i64,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub outcome: Option<AnswerOutcome>,
}
pub type ResultBody = Result<Decision<Receipt>>;

/// Metadata supplied by the authenticated adapter, never by a submitted form.
pub struct Command<'a, T> {
    pub actor: &'a str,
    pub key: &'a str,
    pub data: T,
}
impl<'a, T: Serialize> Command<'a, T> {
    pub fn input(&self) -> Result<Input<'a>> {
        Ok(Input::User {
            actor: self.actor,
            key: self.key,
            body: serde_json::to_value(&self.data)?,
        })
    }
}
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

#[test]
fn replay_does_not_expose_legacy_outbox_positions() {
    let old = serde_json::json!({"id":Uuid::nil(),"at":17,"revision":42});
    let receipt: Receipt = serde_json::from_value(old).unwrap();
    assert_eq!(
        serde_json::to_value(receipt).unwrap(),
        serde_json::json!({"id":Uuid::nil(),"at":17})
    );
}

#[test]
fn receipts_admit_only_customer_answer_outcomes() {
    for name in ["Approved", "Declined", "Expired", "Withdrawn"] {
        let wire = serde_json::json!({"id":Uuid::nil(),"at":17,"outcome":name});
        let parsed = serde_json::from_value::<Receipt>(wire.clone());
        let domain = serde_json::from_value::<messages::Outcome>(wire["outcome"].clone()).unwrap();
        assert_eq!(AnswerOutcome::try_from(domain).is_ok(), name != "Withdrawn");
        if name == "Withdrawn" {
            assert!(parsed.is_err());
        } else {
            assert_eq!(serde_json::to_value(parsed.unwrap()).unwrap(), wire);
        }
    }
}
