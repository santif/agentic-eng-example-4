use anyhow::Result;
use fulfillment_domain::*;
use messages::*;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use support::{Input, Projection, ResultBody, Store};

#[derive(Serialize, Deserialize, Default)]
struct Board {
    tasks: Lines<storage::StoredTask>,
}
mod reads;
mod storage;
pub struct Postgres(Store<Board>);
impl Postgres {
    pub async fn open(url: &str) -> Result<Self> {
        Ok(Self(Store::open("fulfillment", url).await?))
    }
    pub async fn migrate(&self) -> Result<()> {
        let initial = Board::default();
        self.0
            .migrate(include_str!("../migrations/001.sql"), &initial)
            .await?;

        Ok(())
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
        decide: impl FnOnce(Option<Task>, DecisionTime) -> messages::Decision<workflows::Change> + Send,
    ) -> ResultBody {
        self.0
            .change(input, move |board, now, _| {
                let current = board.tasks.remove(id).map(Task::from);
                ports::Transition::new(decide(current, DecisionTime(now)).map(|change| {
                    board.tasks.insert(id.to_owned(), change.next.into());
                    change
                        .facts
                        .into_iter()
                        .map(fulfillment::integration::publish)
                        .collect()
                }))
            })
            .await
    }
}
impl Projection for Board {
    async fn project(&self, db: &mut PgConnection, event: &Event) -> Result<()> {
        if let Event::ExcessWeightMeasured {
            order,
            line,
            version,
            quantity,
        } = event
        {
            sqlx::query("INSERT INTO measurements VALUES($1,$2,$3,$4)")
                .bind(order)
                .bind(line)
                .bind(*version as i64)
                .bind(quantity)
                .execute(db)
                .await?;
        }
        Ok(())
    }
}
