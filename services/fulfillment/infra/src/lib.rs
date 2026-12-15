//! One preparation and its lines form the transactional unit of picker work.
use anyhow::Result;
use fulfillment_domain::{Task, workflows::Change};
use messages::{Decision, DecisionTime, Event};
use support::{Admission, Input, ResultBody, Store};

mod reads;
mod storage;
pub struct Postgres(Store);
impl Postgres {
    pub async fn open(url: &str) -> Result<Self> {
        Ok(Self(Store::open("fulfillment", url).await?))
    }
    pub async fn migrate(&self) -> Result<()> {
        self.0.migrate(include_str!("../migrations/001.sql")).await
    }
    pub fn delivery(&self) -> support::delivery::Delivery<'_> {
        self.0.delivery()
    }
}
impl fulfillment::PreparationWrite for Postgres {
    async fn update_preparation(
        &self,
        input: Input<'_>,
        id: &str,
        decide: impl FnOnce(Option<Task>, DecisionTime) -> Decision<Change> + Send,
    ) -> ResultBody {
        let mut write = match self.0.begin(input).await? {
            Admission::Complete(result) => return Ok(result),
            Admission::Write(w) => w,
        };
        let task = storage::lock_preparation(write.db(), id).await?;
        let now = write.time().await?;
        let change = match decide(task, DecisionTime(now)) {
            Ok(change) => change,
            Err(reason) => return Ok(Err(reason)),
        };
        if !change.facts.is_empty() {
            storage::save_preparation(write.db(), id, &change.next).await?;
        }
        let events: Vec<_> = change
            .facts
            .into_iter()
            .map(fulfillment::integration::publish)
            .collect();
        for event in &events {
            if let Event::ExcessWeightMeasured {
                order,
                line,
                version,
                quantity,
            } = event
            {
                sqlx::query(
                    "INSERT INTO measurements(order_id,product,version,grams) VALUES($1,$2,$3,$4)",
                )
                .bind(order)
                .bind(line)
                .bind(i64::try_from(*version)?)
                .bind(quantity)
                .execute(write.db())
                .await?;
            }
        }
        write.commit(now, events, None).await
    }
}
