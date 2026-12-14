//! Each instance of this transactional adapter operates under one database role.
use anyhow::Result;
pub mod delivery;
use messages::{Event, Refusal};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use sqlx::{PgConnection, PgPool, Postgres, Transaction};
use uuid::Uuid;

pub use ports::{Envelope, Input, ResultBody};
pub struct Store<T> {
    pool: PgPool,
    name: &'static str,
    _state: std::marker::PhantomData<T>,
}
pub type Tx<'a> = Transaction<'a, Postgres>;
pub trait Projection: Serialize + DeserializeOwned + Send + Sync {
    fn project(
        &self,
        db: &mut PgConnection,
        event: &Event,
    ) -> impl Future<Output = Result<()>> + Send;
}
impl<T: Projection> Store<T> {
    pub async fn open(name: &'static str, url: &str) -> Result<Self> {
        let pool = sqlx::postgres::PgPoolOptions::new()
            .max_connections(6)
            .connect(url)
            .await?;
        Ok(Self {
            pool,
            name,
            _state: std::marker::PhantomData,
        })
    }
    pub fn pool(&self) -> &PgPool {
        &self.pool
    }
    pub async fn migrate(&self, migration: &str, initial: &T) -> Result<()> {
        let mut tx = self.pool.begin().await?;
        sqlx::Executor::execute(&mut *tx, include_str!("schema.sql")).await?;
        sqlx::Executor::execute(&mut *tx, migration).await?;
        sqlx::query("INSERT INTO state VALUES(true,0,$1) ON CONFLICT DO NOTHING")
            .bind(serde_json::to_value(initial)?)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(())
    }
    pub async fn read(&self) -> Result<(i64, T)> {
        let (version, value): (i64, Value) =
            sqlx::query_as("SELECT revision,document FROM state WHERE id")
                .fetch_one(&self.pool)
                .await?;
        Ok((version, serde_json::from_value(value)?))
    }
    pub async fn change(
        &self,
        input: Input<'_>,
        decide: impl FnOnce(&mut T, i64, &str) -> ports::Transition + Send,
    ) -> ResultBody {
        let mut tx = self.pool.begin().await?;
        let (revision, document): (i64, Value) =
            sqlx::query_as("SELECT revision,document FROM state WHERE id FOR UPDATE")
                .fetch_one(&mut *tx)
                .await?;
        let mut state: T = serde_json::from_value(document)?;
        let id = Uuid::new_v4();
        let (mut correlation, mut cause) = (id, None);
        match &input {
            Input::User { actor, key, body } => {
                if key.len() > 100 || key.is_empty() {
                    return Ok(Err(Refusal::InvalidKey));
                }
                if let Some((old, result)) = sqlx::query_as::<_, (Value, Value)>(
                    "SELECT input,result FROM commands WHERE actor=$1 AND command_key=$2 AND operation=$3",
                )
                .bind(actor)
                .bind(key)
                .bind(operation(body)?)
                .fetch_optional(&mut *tx)
                .await?
                {
                    return Ok(if &old == body {
                        Ok(result)
                    } else {
                        Err(Refusal::KeyReused)
                    });
                }
            }
            Input::Message { consumer, envelope } => {
                if envelope.contract != 1 {
                    anyhow::bail!("Unsupported contract")
                }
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
                    return Ok(Ok(json!({"duplicate":true})));
                }
                correlation = envelope.correlation;
                cause = Some(envelope.id);
            }
            Input::Clock => {}
        }
        let now: i64 =
            sqlx::query_scalar("SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint")
                .fetch_one(&mut *tx)
                .await?;
        let transition = decide(&mut state, now, &id.to_string());
        let result = match transition.events {
            Ok(events) => events,
            Err(reason) => return Ok(Err(reason)),
        };
        let mut response = json!({"id":id,"at":now});
        if let Some(outcome) = transition.outcome {
            response["outcome"] = json!(outcome);
        }
        if !result.is_empty() {
            for event in result {
                state.project(&mut tx, &event).await?;
                let envelope = Envelope {
                    id: Uuid::new_v4(),
                    source: self.name.into(),
                    revision: revision + 1,
                    contract: 1,
                    occurred_at: now,
                    correlation,
                    cause,
                    event,
                };
                sqlx::query("INSERT INTO outbox(event_id,envelope) VALUES($1,$2)")
                    .bind(envelope.id)
                    .bind(serde_json::to_value(&envelope)?)
                    .execute(&mut *tx)
                    .await?;
            }
            sqlx::query("UPDATE state SET revision=revision+1,document=$1 WHERE id")
                .bind(serde_json::to_value(&state)?)
                .execute(&mut *tx)
                .await?;
        }
        if let Input::User { actor, key, body } = &input {
            sqlx::query("INSERT INTO commands(actor,command_key,input,result,operation) VALUES($1,$2,$3,$4,$5)")
                .bind(actor)
                .bind(key)
                .bind(body)
                .bind(&response)
                .bind(operation(body)?)
                .execute(&mut *tx)
                .await?;
        }
        tx.commit().await?;
        if let Input::User { body, .. } = &input {
            eprintln!(
                "{}",
                json!({"status":"committed","source":self.name,"correlation":correlation,"operation":body["action"],"at":now})
            );
        }
        Ok(Ok(response))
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
