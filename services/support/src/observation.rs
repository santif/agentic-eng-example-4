//! Technical records outlive the framework's active-run uniqueness and pruning window.
use anyhow::Result;
use sqlx::PgPool;

pub struct Observations(PgPool);
impl Observations {
    pub async fn connect(url: &str) -> Result<Self> {
        Ok(Self(
            sqlx::postgres::PgPoolOptions::new()
                .max_connections(2)
                .connect(url)
                .await?,
        ))
    }
    pub async fn migrate(&self) -> Result<()> {
        sqlx::query(
            "CREATE TABLE IF NOT EXISTS observed_openings (
            token text PRIMARY KEY, created_at timestamptz NOT NULL DEFAULT clock_timestamp()
        )",
        )
        .execute(&self.0)
        .await?;
        // Backfill existing observer records on upgrade. They may predate the durable ledger.
        sqlx::query("INSERT INTO observed_openings(token)
            SELECT concat('proposal.', input::jsonb->>'order', '.', input::jsonb->>'line', '.', input::jsonb->>'version')
            FROM workflow_runs WHERE workflow LIKE '%ObserveWeightProposal' ON CONFLICT DO NOTHING")
            .execute(&self.0).await?;
        Ok(())
    }
    pub async fn start_once<F, Fut>(&self, key: &str, create: F) -> Result<()>
    where
        F: FnOnce() -> Fut + Send,
        Fut: Future<Output = Result<()>> + Send,
    {
        let mut tx = self.0.begin().await?;
        let inserted =
            sqlx::query("INSERT INTO observed_openings(token) VALUES($1) ON CONFLICT DO NOTHING")
                .bind(key)
                .execute(&mut *tx)
                .await?
                .rows_affected();
        if inserted == 1 {
            // A previous process may have saved its run but lost this transaction before commit.
            let started: bool = sqlx::query_scalar(
                "SELECT EXISTS(
                SELECT 1 FROM workflow_attributes WHERE name='opening' AND value=$1
            )",
            )
            .bind(key)
            .fetch_one(&mut *tx)
            .await?;
            if !started {
                create().await?;
            }
        }
        tx.commit().await?;
        Ok(())
    }
}
