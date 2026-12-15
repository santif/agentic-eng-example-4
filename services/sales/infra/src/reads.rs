use super::*;
use sales::queries::*;
use serde_json::Value;

impl ShopReads for Postgres {
    async fn get_shop(&self, q: GetShop<'_>) -> Result<ShopView> {
        // One snapshot. Other customers' baskets and orders never cross the port.
        let (offers, basket, orders): (Value, Option<Value>, Value) = sqlx::query_as(
            "SELECT document->'offers',document->'baskets'->$1::text,
            COALESCE((SELECT jsonb_object_agg(key,value) FROM jsonb_each(document->'orders')
                WHERE value->>'customer'=$1), '{}'::jsonb)
            FROM state WHERE id",
        )
        .bind(q.customer)
        .fetch_one(self.0.pool())
        .await?;
        Ok(get_shop(
            serde_json::from_value(offers)?,
            basket
                .map(serde_json::from_value)
                .transpose()?
                .unwrap_or_default(),
            serde_json::from_value(orders)?,
        ))
    }
    async fn list_my_orders(&self, q: ListMyOrders<'_>) -> Result<Vec<OrderDetails>> {
        let orders: Value = sqlx::query_scalar(
            "SELECT COALESCE(jsonb_object_agg(key,value), '{}'::jsonb)
             FROM state CROSS JOIN LATERAL jsonb_each(document->'orders')
             WHERE id AND value->>'customer'=$1",
        )
        .bind(q.customer)
        .fetch_one(self.0.pool())
        .await?;
        Ok(list_my_orders(serde_json::from_value(orders)?))
    }
    async fn list_offers(&self, _: ListOffers) -> Result<Catalogue> {
        let offers: Value = sqlx::query_scalar("SELECT document->'offers' FROM state WHERE id")
            .fetch_one(self.0.pool())
            .await?;
        Ok(Catalogue {
            offers: serde_json::from_value(offers)?,
        })
    }
}
impl Deadlines for Postgres {
    async fn get_proposal(&self, q: GetProposal<'_>) -> Result<Option<ProposalView>> {
        let target = q.target;
        let value: Option<Value> = sqlx::query_scalar(
            "SELECT document->'orders'->$1::text->'proposals'->$2::text FROM state WHERE id",
        )
        .bind(&target.order.0)
        .bind(key(&target.line.0, target.version.0))
        .fetch_one(self.0.pool())
        .await?;
        Ok(value.map(serde_json::from_value).transpose()?)
    }

    async fn list_due_proposals(&self, _: ListDueProposals) -> Result<Vec<ProposalKey>> {
        let rows: Vec<(String, String, i64)> = sqlx::query_as(
            "SELECT order_id, product, version FROM pending
             WHERE deadline <= extract(epoch FROM clock_timestamp()) * 1000
             ORDER BY deadline, order_id LIMIT 64",
        )
        .fetch_all(self.0.pool())
        .await?;
        rows.into_iter()
            .map(|(order, line, version)| Ok(ProposalKey::new(order, line, version.try_into()?)))
            .collect()
    }
}
