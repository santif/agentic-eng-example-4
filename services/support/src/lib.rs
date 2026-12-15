//! Each pool has one database role. Context adapters own their aggregate SQL.
use anyhow::Result;
use messages::{Decision, Event, Outcome, Refusal};
use ports::{AnswerOutcome, Receipt};
use serde_json::{Value, json};
use sqlx::{PgConnection, PgPool, Postgres, Transaction};
use uuid::Uuid;

pub mod columns;
pub mod delivery;
pub use ports::{Envelope, Input, ResultBody};

pub struct Store {
    pool: PgPool,
    name: &'static str,
}
pub type Tx = Transaction<'static, Postgres>;
pub enum Admission<'a> {
    Complete(Decision<Receipt>),
    Write(Write<'a>),
}
pub struct Write<'a> {
    tx: Tx,
    name: &'static str,
    input: Input<'a>,
    pub id: Uuid,
}

impl Store {
    pub async fn open(name: &'static str, url: &str) -> Result<Self> {
        let pool = sqlx::postgres::PgPoolOptions::new()
            .max_connections(6)
            .connect(url)
            .await?;
        Ok(Self { pool, name })
    }
    pub fn pool(&self) -> &PgPool {
        &self.pool
    }
    pub async fn migrate(&self, migration: &str) -> Result<()> {
        let mut tx = self.pool.begin().await?;
        sqlx::Executor::execute(&mut *tx, include_str!("schema.sql")).await?;
        sqlx::Executor::execute(&mut *tx, migration).await?;
        tx.commit().await?;
        Ok(())
    }
    /// Several relational reads compose a single authorized view.
    pub async fn snapshot(&self) -> Result<Tx> {
        let mut tx = self.pool.begin().await?;
        sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ, READ ONLY")
            .execute(&mut *tx)
            .await?;
        Ok(tx)
    }
    pub async fn begin<'a>(&self, input: Input<'a>) -> Result<Admission<'a>> {
        let mut tx = self.pool.begin().await?;
        match &input {
            Input::User { actor, key, body } => {
                if key.len() > 100 || key.trim().is_empty() {
                    return Ok(Admission::Complete(Err(Refusal::InvalidKey)));
                }
                let op = operation(body)?;
                // Serialize an absent key too. The unique key, not the lock hash, defines equality.
                let scope = serde_json::to_string(&(self.name, actor, op, key))?;
                lock_key(&mut tx, &scope).await?;
                let old: Option<(bool, Uuid, i64, Option<String>)> = sqlx::query_as(
                    "SELECT input_digest=sha256($4), receipt_id, decided_at, outcome
                     FROM commands WHERE actor=$1 AND operation=$2 AND command_key=$3",
                )
                .bind(actor)
                .bind(op)
                .bind(key)
                .bind(serde_json::to_vec(body)?)
                .fetch_optional(&mut *tx)
                .await?;
                if let Some((same, id, at, outcome)) = old {
                    let replay = if same {
                        Ok(Receipt {
                            id,
                            at,
                            outcome: outcome.as_deref().map(answer_outcome).transpose()?,
                        })
                    } else {
                        Err(Refusal::KeyReused)
                    };
                    return Ok(Admission::Complete(replay));
                }
            }
            Input::Message { consumer, envelope } => {
                envelope.validate()?;
                if sqlx::query(
                    "INSERT INTO inbox(consumer,event_id) VALUES($1,$2) ON CONFLICT DO NOTHING",
                )
                .bind(consumer)
                .bind(envelope.id)
                .execute(&mut *tx)
                .await?
                .rows_affected()
                    == 0
                {
                    return Ok(Admission::Complete(Ok(Receipt {
                        id: envelope.id,
                        at: envelope.occurred_at,
                        outcome: None,
                    })));
                }
            }
            Input::Clock => {}
        }
        Ok(Admission::Write(Write {
            tx,
            name: self.name,
            input,
            id: Uuid::new_v4(),
        }))
    }
}

pub async fn lock_key(db: &mut PgConnection, scope: &str) -> Result<()> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1,0))")
        .bind(scope)
        .execute(db)
        .await?;
    Ok(())
}
fn answer_outcome(raw: &str) -> Result<AnswerOutcome> {
    Ok(match raw {
        "Approved" => AnswerOutcome::Approved,
        "Declined" => AnswerOutcome::Declined,
        "Expired" => AnswerOutcome::Expired,
        _ => anyhow::bail!("Invalid command receipt outcome"),
    })
}
fn answer_name(outcome: AnswerOutcome) -> &'static str {
    match outcome {
        AnswerOutcome::Approved => "Approved",
        AnswerOutcome::Declined => "Declined",
        AnswerOutcome::Expired => "Expired",
    }
}

impl Write<'_> {
    pub fn db(&mut self) -> &mut PgConnection {
        &mut self.tx
    }
    /// Sample after taking the aggregate lock, including on delayed scheduler passes.
    pub async fn time(&mut self) -> Result<i64> {
        Ok(
            sqlx::query_scalar("SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint")
                .fetch_one(self.db())
                .await?,
        )
    }
    pub async fn commit(
        mut self,
        at: i64,
        events: Vec<Event>,
        outcome: Option<Outcome>,
    ) -> ResultBody {
        let receipt = Receipt {
            id: self.id,
            at,
            outcome: outcome.map(AnswerOutcome::try_from).transpose()?,
        };
        let (correlation, cause) = match &self.input {
            Input::Message { envelope, .. } => (envelope.correlation, Some(envelope.id)),
            _ => (self.id, None),
        };
        if let Input::User { actor, key, body } = &self.input {
            sqlx::query("INSERT INTO commands(actor,operation,command_key,input_digest,receipt_id,decided_at,outcome)
                VALUES($1,$2,$3,sha256($4),$5,$6,$7)")
                .bind(actor).bind(operation(body)?).bind(key).bind(serde_json::to_vec(body)?)
                .bind(self.id).bind(at).bind(receipt.outcome.map(answer_name))
                .execute(&mut *self.tx).await?;
        }
        if !events.is_empty() {
            // A sequence alone could let a later hint suppress an earlier uncommitted change.
            // No aggregate reads or writes follow this short publication barrier.
            let revision = sqlx::query_scalar("UPDATE publication_clock SET revision=revision+1 WHERE singleton RETURNING revision")
                .fetch_one(&mut *self.tx).await?;
            for event in events {
                let envelope = Envelope {
                    id: Uuid::new_v4(),
                    source: self.name.into(),
                    revision,
                    contract: Envelope::CONTRACT,
                    occurred_at: at,
                    correlation,
                    cause,
                    event,
                };
                sqlx::query("INSERT INTO outbox(event_id,envelope) VALUES($1,$2)")
                    .bind(envelope.id)
                    .bind(serde_json::to_value(&envelope)?)
                    .execute(&mut *self.tx)
                    .await?;
            }
        }
        self.tx.commit().await?;
        if let Input::User { body, .. } = &self.input {
            eprintln!(
                "{}",
                json!({"status":"committed","source":self.name,"correlation":correlation,"operation":body["action"],"at":at})
            );
        }
        Ok(Ok(receipt))
    }
}

async fn claim(pool: &PgPool) -> Result<Option<(Uuid, Envelope)>> {
    let token = Uuid::new_v4();
    let row=sqlx::query_scalar::<_,Value>("UPDATE outbox SET lease=$1,until_at=clock_timestamp()+interval '5 seconds' WHERE sequence=(SELECT sequence FROM outbox WHERE published_at IS NULL AND (until_at IS NULL OR until_at<clock_timestamp()) ORDER BY sequence FOR UPDATE SKIP LOCKED LIMIT 1) RETURNING envelope").bind(token).fetch_optional(pool).await?;
    Ok(row
        .map(|v| serde_json::from_value(v).map(|e| (token, e)))
        .transpose()?)
}
async fn confirm(pool: &PgPool, token: Uuid, id: Uuid) -> Result<()> {
    sqlx::query("UPDATE outbox SET published_at=clock_timestamp() WHERE event_id=$1 AND lease=$2")
        .bind(id)
        .bind(token)
        .execute(pool)
        .await?;
    Ok(())
}

fn operation(body: &Value) -> Result<&str> {
    body["action"]
        .as_str()
        .filter(|op| !op.is_empty())
        .ok_or_else(|| anyhow::anyhow!("Missing operation"))
}
#[test]
fn intent_keys_are_scoped() {
    let set = json!({"action":"set"});
    let place = json!({"action":"place"});
    assert_ne!(operation(&set).unwrap(), operation(&place).unwrap());
    assert!(operation(&json!({})).is_err());
}
pub mod observation;
