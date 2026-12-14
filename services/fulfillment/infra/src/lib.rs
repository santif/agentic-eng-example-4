use anyhow::Result;
use fulfillment_domain::*;
use messages::*;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use support::{Input, Projection, ResultBody, Store};

#[derive(Serialize, Deserialize, Default)]
struct Board(Fulfillment);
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
impl ports::Repository<Fulfillment> for Postgres {
    async fn read(&self) -> Result<(i64, Fulfillment)> {
        let (revision, Board(state)) = self.0.read().await?;
        Ok((revision, state))
    }
    async fn change(
        &self,
        input: Input<'_>,
        decide: impl FnOnce(&mut Fulfillment, i64, &str) -> ports::Transition + Send,
    ) -> ResultBody {
        self.0
            .change(input, |b, now, id| decide(&mut b.0, now, id))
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
