//! The worker gets an operational interface, never a SQL connection.
use super::*;

#[derive(Clone, Copy)]
pub struct Delivery<'a>(&'a PgPool);
impl Store {
    pub fn delivery(&self) -> Delivery<'_> {
        Delivery(&self.pool)
    }
}
impl Delivery<'_> {
    pub async fn claim(&self) -> Result<Option<(Uuid, Envelope)>> {
        claim(self.0).await
    }
    pub async fn confirm(&self, lease: Uuid, id: Uuid) -> Result<()> {
        confirm(self.0, lease, id).await
    }
    pub async fn inspect(&self) -> Result<Value> {
        let (pending, oldest, abandoned, failures, rejected): (i64, Option<f64>, i64, i64, i64) =
            sqlx::query_as(
                "SELECT count(*), extract(epoch FROM clock_timestamp()-min(created_at))::float8,
             count(*) FILTER (WHERE until_at<clock_timestamp()),
             (SELECT count(*) FROM failures), (SELECT count(*) FROM rejected_deliveries)
             FROM outbox WHERE published_at IS NULL",
            )
            .fetch_one(self.0)
            .await?;
        Ok(
            json!({"pending":pending,"oldest_seconds":oldest,"abandoned":abandoned,
             "failures":failures,"rejected":rejected}),
        )
    }
    pub async fn reject(
        &self,
        consumer: &str,
        sequence: i64,
        subject: &str,
        payload: &[u8],
    ) -> Result<()> {
        sqlx::query(
            "INSERT INTO rejected_deliveries(consumer,sequence,subject,payload)
                VALUES($1,$2,$3,$4) ON CONFLICT DO NOTHING",
        )
        .bind(consumer)
        .bind(sequence)
        .bind(subject)
        .bind(payload)
        .execute(self.0)
        .await?;
        Ok(())
    }
    pub async fn fail(&self, consumer: &str, e: &Envelope) -> Result<()> {
        sqlx::query("INSERT INTO failures(consumer,event_id,envelope,attempts)
            VALUES($1,$2,$3,5) ON CONFLICT(consumer,event_id) DO UPDATE SET attempts=failures.attempts+1")
            .bind(consumer).bind(e.id).bind(serde_json::to_value(e)?).execute(self.0).await?;
        Ok(())
    }
    pub async fn failed(&self, consumer: &str, id: Uuid) -> Result<Envelope> {
        let value: Value =
            sqlx::query_scalar("SELECT envelope FROM failures WHERE consumer=$1 AND event_id=$2")
                .bind(consumer)
                .bind(id)
                .fetch_one(self.0)
                .await?;
        let e: Envelope = serde_json::from_value(value)?;
        anyhow::ensure!(id == e.id, "Mismatched failure record");
        Ok(e)
    }
    pub async fn rejected(&self, consumer: &str, sequence: i64) -> Result<Envelope> {
        let (subject, bytes): (String, Vec<u8>) = sqlx::query_as(
            "SELECT subject,payload FROM rejected_deliveries WHERE consumer=$1 AND sequence=$2",
        )
        .bind(consumer)
        .bind(sequence)
        .fetch_one(self.0)
        .await?;
        let e: Envelope = serde_json::from_slice(&bytes)?;
        anyhow::ensure!(
            subject == format!("shop.{}", e.source),
            "Mismatched subject"
        );
        Ok(e)
    }
    pub async fn record_retry(
        &self,
        consumer: &str,
        id: Uuid,
        sequence: Option<i64>,
        actor: &str,
    ) -> Result<()> {
        let mut tx = self.0.begin().await?;
        let deleted = match sequence {
            Some(seq) => {
                sqlx::query("DELETE FROM rejected_deliveries WHERE consumer=$1 AND sequence=$2")
                    .bind(consumer)
                    .bind(seq)
                    .execute(&mut *tx)
                    .await?
            }
            None => {
                sqlx::query("DELETE FROM failures WHERE consumer=$1 AND event_id=$2")
                    .bind(consumer)
                    .bind(id)
                    .execute(&mut *tx)
                    .await?
            }
        };
        if deleted.rows_affected() == 1 {
            sqlx::query("INSERT INTO retries(consumer,event_id,actor) VALUES($1,$2,$3)")
                .bind(consumer)
                .bind(id)
                .bind(actor)
                .execute(&mut *tx)
                .await?;
        }
        tx.commit().await?;
        Ok(())
    }
}
