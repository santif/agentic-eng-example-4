//! Repeatable, customer-scoped reads. The orders tab never loads offers or baskets.
use super::{Postgres, storage};
use anyhow::Result;
use messages::Lines;
use sales::queries::*;
use sales_domain::key;
use sqlx::{PgConnection, Row};
use support::columns::{price, terms, unit, version};

async fn offers(db: &mut PgConnection, published_only: bool) -> Result<Lines<OfferView>> {
    sqlx::query(
        "SELECT product, name, unit, price, published, version, image,
        CASE WHEN NOT $1 THEN previous_price END AS previous_price
        FROM offers WHERE published OR NOT $1",
    )
    .bind(published_only)
    .fetch_all(db)
    .await?
    .into_iter()
    .map(|row| {
        Ok((
            row.try_get("product")?,
            OfferView {
                name: row.try_get("name")?,
                unit: unit(&row)?,
                price: price(&row, "price")?
                    .ok_or_else(|| anyhow::anyhow!("Missing offer price"))?,
                published: row.try_get("published")?,
                version: version(&row, "version")?,
                image: row.try_get("image")?,
                previous: price(&row, "previous_price")?,
            },
        ))
    })
    .collect()
}

async fn customer_orders(db: &mut PgConnection, customer: &str) -> Result<Lines<OrderRows>> {
    let mut orders = Lines::new();
    for row in sqlx::query("SELECT order_id,placed_at,revision,total FROM orders WHERE customer=$1")
        .bind(customer)
        .fetch_all(&mut *db)
        .await?
    {
        orders.insert(
            row.try_get("order_id")?,
            OrderRows {
                placed: row.try_get("placed_at")?,
                revision: version(&row, "revision")?,
                total: row.try_get("total")?,
                lines: Lines::new(),
                packed: Lines::new(),
                proposals: Lines::new(),
            },
        );
    }
    if orders.is_empty() {
        return Ok(orders);
    }
    for row in sqlx::query(
        "SELECT l.*,p.version,p.quantity,p.reason
        FROM orders o JOIN order_lines l USING(order_id)
        LEFT JOIN reported_packs p USING(order_id,product) WHERE o.customer=$1",
    )
    .bind(customer)
    .fetch_all(&mut *db)
    .await?
    {
        let order = orders
            .get_mut(row.try_get::<&str, _>("order_id")?)
            .ok_or_else(|| anyhow::anyhow!("Missing order in customer snapshot"))?;
        let product: String = row.try_get("product")?;
        if let Some(pack) = storage::pack(&row)? {
            order.packed.insert(product.clone(), pack);
        }
        order.lines.insert(product, terms(&row)?);
    }
    for row in sqlx::query(
        "SELECT p.* FROM proposals p JOIN orders o USING(order_id)
        WHERE o.customer=$1 AND p.grams IS NOT NULL",
    )
    .bind(customer)
    .fetch_all(db)
    .await?
    {
        let order = orders
            .get_mut(row.try_get::<&str, _>("order_id")?)
            .ok_or_else(|| anyhow::anyhow!("Missing order in proposal snapshot"))?;
        let line: String = row.try_get("product")?;
        let version = version(&row, "version")?;
        order.proposals.insert(
            key(&line, version),
            ProposalInfo {
                line,
                version,
                quantity: row.try_get("grams")?,
                deadline: row.try_get("deadline")?,
                outcome: row
                    .try_get::<Option<&str>, _>("outcome")?
                    .map(storage::outcome)
                    .transpose()?,
            },
        );
    }
    Ok(orders)
}

impl ShopReads for Postgres {
    async fn get_shop(&self, q: GetShop<'_>) -> Result<ShopView> {
        let mut db = self.0.snapshot().await?;
        let version: Option<i64> =
            sqlx::query_scalar("SELECT version FROM baskets WHERE customer=$1")
                .bind(q.customer)
                .fetch_optional(&mut *db)
                .await?;
        let basket = BasketRows {
            version: version.unwrap_or_default().try_into()?,
            lines: storage::basket_lines(&mut db, q.customer).await?,
        };
        let catalogue = offers(&mut db, true).await?;
        let orders = customer_orders(&mut db, q.customer).await?;
        db.commit().await?;
        Ok(get_shop(catalogue, basket, orders))
    }
    async fn list_my_orders(&self, q: ListMyOrders<'_>) -> Result<Vec<OrderDetails>> {
        let mut db = self.0.snapshot().await?;
        let orders = customer_orders(&mut db, q.customer).await?;
        db.commit().await?;
        Ok(list_my_orders(orders))
    }
    async fn list_offers(&self, _: ListOffers) -> Result<Catalogue> {
        let mut db = self.0.pool().acquire().await?;
        Ok(Catalogue {
            offers: offers(&mut db, false).await?,
        })
    }
}

impl Deadlines for Postgres {
    async fn get_proposal(&self, q: GetProposal<'_>) -> Result<Option<ProposalView>> {
        let target = q.target;
        let record: Option<(i64, Option<String>)> = sqlx::query_as(
            "SELECT deadline,outcome FROM proposals
             WHERE order_id=$1 AND product=$2 AND version=$3 AND deadline IS NOT NULL",
        )
        .bind(&target.order.0)
        .bind(&target.line.0)
        .bind(i64::try_from(target.version.0)?)
        .fetch_optional(self.0.pool())
        .await?;
        record
            .map(|(deadline, outcome)| {
                Ok(ProposalView {
                    deadline,
                    outcome: outcome.as_deref().map(storage::outcome).transpose()?,
                })
            })
            .transpose()
    }
    async fn list_due_proposals(&self, _: ListDueProposals) -> Result<Vec<ProposalKey>> {
        let rows: Vec<(String, String, i64)> = sqlx::query_as(
            "SELECT order_id,product,version FROM proposals
             WHERE outcome IS NULL AND deadline <= floor(extract(epoch FROM statement_timestamp())*1000)::bigint
             ORDER BY deadline,order_id,product,version LIMIT 64",
        )
        .fetch_all(self.0.pool())
        .await?;
        rows.into_iter()
            .map(|(order, line, version)| Ok(ProposalKey::new(order, line, version.try_into()?)))
            .collect()
    }
}
