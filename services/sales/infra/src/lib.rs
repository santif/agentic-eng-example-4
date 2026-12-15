use anyhow::Result;
use messages::*;
use sales_domain::*;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use support::{Input, Projection, ResultBody, Store};

mod storage;
use storage::*;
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
                .bind(item.0.price.as_decimal())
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
mod reads;
use ports::Transition;
use sales::integration::publish;
use sales_domain::workflows::*;

impl sales::CatalogueWrite for Postgres {
    async fn edit_offer(
        &self,
        input: Input<'_>,
        product: &str,
        decide: impl FnOnce(Option<Offer>, &str) -> messages::Decision<Change<(String, Offer)>> + Send,
    ) -> ResultBody {
        self.0
            .change(input, move |board, _, id| {
                let old = board.0.offers.remove(product).map(|o| o.0);
                Transition::new(decide(old, id).map(|change| {
                    board
                        .0
                        .offers
                        .insert(change.next.0, StoredOffer(change.next.1));
                    change.facts.into_iter().map(publish).collect()
                }))
            })
            .await
    }
}
impl sales::BasketWrite for Postgres {
    async fn update_basket(
        &self,
        input: Input<'_>,
        customer: &str,
        decide: impl FnOnce(
            Basket,
            &dyn OfferLookup,
            DecisionTime,
            &str,
        ) -> messages::Decision<Change<Checkout>>
        + Send,
    ) -> ResultBody {
        self.0
            .change(input, move |board, now, id| {
                let basket = board.0.baskets.remove(customer).unwrap_or_default().0;
                Transition::new(
                    decide(basket, &board.0, DecisionTime(now), id).map(|change| {
                        board
                            .0
                            .baskets
                            .insert(customer.into(), StoredBasket(change.next.basket));
                        if let Some((order_id, order)) = change.next.order {
                            board.0.orders.insert(order_id.0, order.into());
                        }
                        change.facts.into_iter().map(publish).collect()
                    }),
                )
            })
            .await
    }
}
impl sales::OrderWrite for Postgres {
    async fn update_order(
        &self,
        input: Input<'_>,
        id: &str,
        decide: impl FnOnce(
            Option<Order>,
            DecisionTime,
        ) -> messages::Decision<Option<sales::OrderChange>>
        + Send,
    ) -> ResultBody {
        self.0
            .change(input, move |board, now, _| {
                let current = board.0.orders.remove(id).map(Order::from);
                match decide(current, DecisionTime(now)) {
                    Err(reason) => Transition::new(Err(reason)),
                    Ok(None) => Transition::new(Ok(vec![])),
                    Ok(Some(change)) => {
                        board.0.orders.insert(id.into(), change.order.into());
                        Transition {
                            events: Ok(change.facts.into_iter().map(publish).collect()),
                            outcome: change.receipt,
                        }
                    }
                }
            })
            .await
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
                sqlx::query("INSERT INTO prices VALUES($1,$2) ON CONFLICT(product) DO UPDATE SET amount=excluded.amount").bind(product).bind(self.0.offers[product].0.price.as_decimal()).execute(db).await?;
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
            StoredOffer(Offer {
                name: name.into(),
                unit,
                price: Money::price(decimal(price, 2).unwrap()).unwrap(),
                published: true,
                version: 1,
                image: id.into(),
                previous: None,
            }),
        );
    }
    board
}
