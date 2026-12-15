//! The adapter locks one business root, loads its facts, then calls the supplied decision.
use anyhow::Result;
use messages::{Decision, DecisionTime};
use sales::integration::publish;
use sales_domain::{Basket, Offer, Order, workflows::*};
use support::{Admission, Input, ResultBody, Store};

mod reads;
mod storage;

pub struct Postgres(Store);
impl Postgres {
    pub async fn open(url: &str) -> Result<Self> {
        Ok(Self(Store::open("sales", url).await?))
    }
    pub async fn migrate(&self) -> Result<()> {
        self.0.migrate(include_str!("../migrations/001.sql")).await
    }
    pub async fn overdue_ms(&self) -> Result<i64> {
        Ok(sqlx::query_scalar("SELECT greatest(0::bigint,(extract(epoch FROM clock_timestamp())*1000)::bigint-min(deadline))
            FROM proposals WHERE outcome IS NULL").fetch_one(self.0.pool()).await?)
    }
    pub fn delivery(&self) -> support::delivery::Delivery<'_> {
        self.0.delivery()
    }
}
impl sales::CatalogueWrite for Postgres {
    async fn edit_offer(
        &self,
        input: Input<'_>,
        product: &str,
        decide: impl FnOnce(Option<Offer>, &str) -> Decision<Change<(String, Offer)>> + Send,
    ) -> ResultBody {
        let mut write = match self.0.begin(input).await? {
            Admission::Complete(result) => return Ok(result),
            Admission::Write(w) => w,
        };
        let old = storage::lock_offer(write.db(), product).await?;
        let now = write.time().await?;
        let change = match decide(old, &write.id.to_string()) {
            Ok(change) => change,
            Err(reason) => return Ok(Err(reason)),
        };
        let (product, offer) = change.next;
        storage::save_offer(write.db(), &product, &offer).await?;
        write
            .commit(now, change.facts.into_iter().map(publish).collect(), None)
            .await
    }
}
impl sales::BasketWrite for Postgres {
    async fn update_basket(
        &self,
        input: Input<'_>,
        customer: &str,
        selected_product: Option<&str>,
        decide: impl FnOnce(Basket, &dyn OfferLookup, DecisionTime, &str) -> Decision<Change<Checkout>>
        + Send,
    ) -> ResultBody {
        let mut write = match self.0.begin(input).await? {
            Admission::Complete(result) => return Ok(result),
            Admission::Write(w) => w,
        };
        let basket = storage::lock_basket(write.db(), customer).await?;
        let products = match selected_product {
            Some(product) => vec![product.to_owned()],
            None => basket.lines.keys().cloned().collect(),
        };
        let offers = storage::lock_terms(write.db(), &products).await?;
        let now = write.time().await?;
        let change = match decide(basket, &offers, DecisionTime(now), &write.id.to_string()) {
            Ok(change) => change,
            Err(reason) => return Ok(Err(reason)),
        };
        storage::save_basket(write.db(), customer, &change.next.basket).await?;
        if let Some((id, order)) = change.next.order {
            storage::insert_order(write.db(), &id.0, &order).await?;
        }
        write
            .commit(now, change.facts.into_iter().map(publish).collect(), None)
            .await
    }
}
impl sales::OrderWrite for Postgres {
    async fn update_order(
        &self,
        input: Input<'_>,
        id: &str,
        decide: impl FnOnce(Option<Order>, DecisionTime) -> Decision<Option<sales::OrderChange>> + Send,
    ) -> ResultBody {
        let mut write = match self.0.begin(input).await? {
            Admission::Complete(result) => return Ok(result),
            Admission::Write(w) => w,
        };
        let order = storage::lock_order(write.db(), id).await?;
        let now = write.time().await?;
        let change = match decide(order, DecisionTime(now)) {
            Ok(Some(change)) => change,
            Ok(None) => return write.commit(now, vec![], None).await,
            Err(reason) => return Ok(Err(reason)),
        };
        if !change.facts.is_empty() {
            storage::save_order(write.db(), id, &change.order).await?;
        }
        write
            .commit(
                now,
                change.facts.into_iter().map(publish).collect(),
                change.receipt,
            )
            .await
    }
}
