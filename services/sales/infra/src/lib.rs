use anyhow::Result;
use messages::*;
use sales_domain::*;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use support::{Input, Projection, ResultBody, Store};

#[derive(Serialize, Deserialize, Default)]
struct Board(Sales);
pub struct Postgres(Store<Board>);
impl Postgres {
    pub async fn open(url: &str) -> Result<Self> {
        Ok(Self(Store::open("sales", url).await?))
    }
    pub async fn migrate(&self) -> Result<()> {
        let initial = seed();
        self.0
            .migrate(include_str!("../migrations/001.sql"), &initial)
            .await?;
        for (id, item) in &initial.0.offers {
            sqlx::query("INSERT INTO prices VALUES($1,$2) ON CONFLICT DO NOTHING")
                .bind(id)
                .bind(&item.price)
                .execute(self.0.pool())
                .await?;
        }
        Ok(())
    }
    pub async fn overdue_ms(&self) -> Result<i64> {
        let overdue:i64=sqlx::query_scalar("SELECT greatest(0::bigint,(extract(epoch FROM clock_timestamp())*1000)::bigint-min(deadline)) FROM pending").fetch_one(self.0.pool()).await?;
        Ok(overdue)
    }
    pub fn delivery(&self) -> support::delivery::Delivery<'_> {
        self.0.delivery()
    }
}
impl ports::Repository<Sales> for Postgres {
    async fn read(&self) -> Result<(i64, Sales)> {
        let (revision, Board(state)) = self.0.read().await?;
        Ok((revision, state))
    }
    async fn change(
        &self,
        input: Input<'_>,
        decide: impl FnOnce(&mut Sales, i64, &str) -> ports::Transition + Send,
    ) -> ResultBody {
        self.0
            .change(input, |b, now, id| decide(&mut b.0, now, id))
            .await
    }
}
impl sales::Repository for Postgres {
    async fn due_rows(&self) -> Result<Vec<(String, String, i64)>> {
        let rows:Vec<(String,String,i64)>=sqlx::query_as("SELECT order_id,product,version FROM pending WHERE deadline<=extract(epoch FROM clock_timestamp())*1000 ORDER BY deadline,order_id LIMIT 64").fetch_all(self.0.pool()).await?;
        Ok(rows)
    }
}
impl Projection for Board {
    async fn project(&self, db: &mut PgConnection, event: &Event) -> Result<()> {
        match event {
            Event::WeightProposalOpened {
                order,
                line,
                version,
                deadline,
                ..
            } => {
                sqlx::query("INSERT INTO pending VALUES($1,$2,$3,$4)")
                    .bind(order)
                    .bind(line)
                    .bind(*version as i64)
                    .bind(deadline)
                    .execute(db)
                    .await?;
            }
            Event::WeightProposalResolved {
                order,
                line,
                version,
                ..
            } => {
                sqlx::query("DELETE FROM pending WHERE order_id=$1 AND product=$2 AND version=$3")
                    .bind(order)
                    .bind(line)
                    .bind(*version as i64)
                    .execute(db)
                    .await?;
            }
            Event::OfferChanged { product, .. } => {
                sqlx::query("INSERT INTO prices VALUES($1,$2) ON CONFLICT(product) DO UPDATE SET amount=excluded.amount").bind(product).bind(&self.0.offers[product].price).execute(db).await?;
            }
            Event::OrderReadyForPickup { order, .. } | Event::OrderUnfulfilled { order, .. } => {
                sqlx::query("INSERT INTO receipts VALUES($1,$2)")
                    .bind(order)
                    .bind(&self.0.orders[order].total)
                    .execute(db)
                    .await?;
            }
            _ => {}
        }
        Ok(())
    }
}
fn seed() -> Board {
    let mut board = Board::default();
    for (id, name, unit, price) in [
        ("grapes", "Black grapes", Unit::Kg, "4.50"),
        ("avocado", "Hass avocado", Unit::Each, "2.00"),
        ("strawberries", "Strawberries", Unit::Kg, "8.90"),
        ("oranges", "Valencia oranges", Unit::Kg, "3.50"),
        ("pears", "Williams pears", Unit::Kg, "3.80"),
        ("tomatoes", "Vine tomatoes", Unit::Kg, "5.20"),
        ("kiwi", "Green kiwi", Unit::Each, "0.95"),
        ("apples", "Gala apples", Unit::Kg, "3.25"),
    ] {
        board.0.offers.insert(
            id.into(),
            Offer {
                name: name.into(),
                unit,
                price: decimal(price, 2).unwrap(),
                published: true,
                version: 1,
                image: id.into(),
                previous: None,
            },
        );
    }
    board
}
