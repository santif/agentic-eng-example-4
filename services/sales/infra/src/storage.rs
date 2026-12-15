//! Mutable records use the order, basket or offer row as their lock.
use anyhow::Result;
use messages::{Decimal, Lines, Money, Outcome, Packed};
use sales_domain::{
    Basket, Measurement, Offer, Order, OrderStage, Proposal, ProposalState, Settlement, key,
};
use sqlx::{PgConnection, Row, postgres::PgRow};
use support::columns::{terms, unit, unit_name, version};

fn money(value: Decimal) -> Result<Money> {
    Money::price(value).ok_or_else(|| anyhow::anyhow!("Invalid stored price"))
}
fn offer(row: PgRow) -> Result<Offer> {
    Ok(Offer {
        name: row.try_get("name")?,
        unit: unit(&row)?,
        price: money(row.try_get("price")?)?,
        previous: row
            .try_get::<Option<Decimal>, _>("previous_price")?
            .map(money)
            .transpose()?,
        version: version(&row, "version")?,
        published: row.try_get("published")?,
        image: row.try_get("image")?,
    })
}
pub async fn lock_offer(db: &mut PgConnection, product: &str) -> Result<Option<Offer>> {
    sqlx::query("SELECT * FROM offers WHERE product=$1 FOR UPDATE")
        .bind(product)
        .fetch_optional(db)
        .await?
        .map(offer)
        .transpose()
}
pub async fn save_offer(db: &mut PgConnection, id: &str, o: &Offer) -> Result<()> {
    sqlx::query("INSERT INTO offers(product,name,unit,price,previous_price,published,version,image)
        VALUES ($1,$2,$3,$4,$5,$6,$7,$8)
        ON CONFLICT(product) DO UPDATE SET name=excluded.name,unit=excluded.unit,price=excluded.price,
            previous_price=excluded.previous_price,published=excluded.published,version=excluded.version")
        .bind(id).bind(&o.name).bind(unit_name(o.unit)).bind(o.price.as_decimal())
        .bind(o.previous.as_ref().map(Money::as_decimal)).bind(o.published).bind(i64::try_from(o.version)?)
        .bind(&o.image).execute(db).await?;
    Ok(())
}
pub async fn lock_basket(db: &mut PgConnection, customer: &str) -> Result<Basket> {
    sqlx::query("INSERT INTO baskets(customer,version) VALUES($1,0) ON CONFLICT DO NOTHING")
        .bind(customer)
        .execute(&mut *db)
        .await?;
    let v: i64 = sqlx::query_scalar("SELECT version FROM baskets WHERE customer=$1 FOR UPDATE")
        .bind(customer)
        .fetch_one(&mut *db)
        .await?;
    Ok(Basket {
        version: v.try_into()?,
        lines: basket_lines(db, customer).await?,
    })
}
pub async fn basket_lines(db: &mut PgConnection, customer: &str) -> Result<Lines<messages::Terms>> {
    sqlx::query("SELECT *,false AS advance FROM basket_lines WHERE customer=$1")
        .bind(customer)
        .fetch_all(db)
        .await?
        .into_iter()
        .map(|row| Ok((row.try_get("product")?, terms(&row)?)))
        .collect()
}
pub async fn lock_terms(db: &mut PgConnection, products: &[String]) -> Result<Lines<Offer>> {
    // Readers share these locks. A catalogue edit waits for checkout to commit.
    sqlx::query("SELECT * FROM offers WHERE product=ANY($1) ORDER BY product FOR SHARE")
        .bind(products)
        .fetch_all(db)
        .await?
        .into_iter()
        .map(|row| Ok((row.try_get("product")?, offer(row)?)))
        .collect()
}
pub async fn save_basket(db: &mut PgConnection, customer: &str, b: &Basket) -> Result<()> {
    sqlx::query("UPDATE baskets SET version=$2 WHERE customer=$1")
        .bind(customer)
        .bind(i64::try_from(b.version)?)
        .execute(&mut *db)
        .await?;
    sqlx::query("DELETE FROM basket_lines WHERE customer=$1 AND product <> ALL($2)")
        .bind(customer)
        .bind(b.lines.keys().collect::<Vec<_>>())
        .execute(&mut *db)
        .await?;
    for (id, t) in &b.lines {
        sqlx::query(
            "INSERT INTO basket_lines(customer,product,name,unit,price,requested)
            VALUES($1,$2,$3,$4,$5,$6)
            ON CONFLICT(customer,product) DO UPDATE SET name=excluded.name,unit=excluded.unit,
                price=excluded.price,requested=excluded.requested
            WHERE basket_lines IS DISTINCT FROM excluded",
        )
        .bind(customer)
        .bind(id)
        .bind(&t.name)
        .bind(unit_name(t.unit))
        .bind(&t.price)
        .bind(&t.requested)
        .execute(&mut *db)
        .await?;
    }
    Ok(())
}
pub async fn insert_order(db: &mut PgConnection, id: &str, o: &Order) -> Result<()> {
    sqlx::query("INSERT INTO orders(order_id,customer,placed_at,stage,revision) VALUES($1,$2,$3,'preparing',0)")
        .bind(id).bind(&o.customer).bind(o.placed).execute(&mut *db).await?;
    for (product, t) in &o.lines {
        sqlx::query(
            "INSERT INTO order_lines(order_id,product,name,unit,price,requested,advance)
            VALUES($1,$2,$3,$4,$5,$6,$7)",
        )
        .bind(id)
        .bind(product)
        .bind(&t.name)
        .bind(unit_name(t.unit))
        .bind(&t.price)
        .bind(&t.requested)
        .bind(t.advance)
        .execute(&mut *db)
        .await?;
    }
    Ok(())
}

pub fn outcome(value: &str) -> Result<Outcome> {
    Ok(match value {
        "Approved" => Outcome::Approved,
        "Declined" => Outcome::Declined,
        "Expired" => Outcome::Expired,
        "Withdrawn" => Outcome::Withdrawn,
        _ => anyhow::bail!("Unknown proposal outcome"),
    })
}
fn outcome_name(value: Outcome) -> &'static str {
    match value {
        Outcome::Approved => "Approved",
        Outcome::Declined => "Declined",
        Outcome::Expired => "Expired",
        Outcome::Withdrawn => "Withdrawn",
    }
}
pub fn pack(row: &PgRow) -> Result<Option<Packed>> {
    let Some(quantity) = row.try_get::<Option<Decimal>, _>("quantity")? else {
        return Ok(None);
    };
    Ok(Some(Packed {
        version: version(row, "version")?,
        quantity,
        reason: row
            .try_get::<Option<String>, _>("reason")?
            .unwrap_or_default(),
    }))
}
pub fn proposal_state(
    grams: Option<Decimal>,
    deadline: Option<i64>,
    result: Option<Outcome>,
) -> Result<ProposalState> {
    Ok(match (grams, deadline, result) {
        (None, None, Some(Outcome::Withdrawn)) => ProposalState::WithdrawnBeforeOpening,
        (Some(quantity), Some(deadline), None) => {
            ProposalState::Pending(Measurement { quantity, deadline })
        }
        (Some(quantity), Some(deadline), Some(outcome)) => {
            ProposalState::Resolved(Measurement { quantity, deadline }, outcome)
        }
        _ => anyhow::bail!("Inconsistent proposal columns"),
    })
}
fn stage(name: &str, revision: u64, total: Option<Decimal>) -> Result<OrderStage> {
    Ok(match (name, total) {
        ("preparing", None) if revision == 0 => OrderStage::Preparing,
        ("checking", None) if revision > 0 => OrderStage::Checking(revision),
        ("ready" | "unfulfilled", Some(total)) if revision > 0 => OrderStage::Confirmed {
            revision,
            total,
            settlement: if name == "ready" {
                Settlement::ReadyForPickup
            } else {
                Settlement::Unfulfilled
            },
        },
        _ => anyhow::bail!("Inconsistent order columns"),
    })
}
pub async fn lock_order(db: &mut PgConnection, id: &str) -> Result<Option<Order>> {
    let Some(row) = sqlx::query("SELECT * FROM orders WHERE order_id=$1 FOR UPDATE")
        .bind(id)
        .fetch_optional(&mut *db)
        .await?
    else {
        return Ok(None);
    };
    let mut order = Order {
        customer: row.try_get("customer")?,
        placed: row.try_get("placed_at")?,
        stage: stage(
            row.try_get("stage")?,
            version(&row, "revision")?,
            row.try_get("total")?,
        )?,
        lines: Lines::new(),
        packed: Lines::new(),
        proposals: Lines::new(),
    };
    for row in sqlx::query(
        "SELECT l.*, p.quantity, p.version, p.reason FROM order_lines l
        LEFT JOIN reported_packs p USING(order_id,product) WHERE l.order_id=$1",
    )
    .bind(id)
    .fetch_all(&mut *db)
    .await?
    {
        let product: String = row.try_get("product")?;
        if let Some(pack) = pack(&row)? {
            order.packed.insert(product.clone(), pack);
        }
        order.lines.insert(product, terms(&row)?);
    }
    for row in sqlx::query("SELECT * FROM proposals WHERE order_id=$1")
        .bind(id)
        .fetch_all(db)
        .await?
    {
        let line: String = row.try_get("product")?;
        let version = version(&row, "version")?;
        let state = proposal_state(
            row.try_get("grams")?,
            row.try_get("deadline")?,
            row.try_get::<Option<&str>, _>("outcome")?
                .map(outcome)
                .transpose()?,
        )?;
        order.proposals.insert(
            key(&line, version),
            Proposal {
                line,
                version,
                state,
            },
        );
    }
    Ok(Some(order))
}

pub async fn save_order(db: &mut PgConnection, id: &str, o: &Order) -> Result<()> {
    let stage = match o.stage {
        OrderStage::Preparing => "preparing",
        OrderStage::Checking(_) => "checking",
        OrderStage::Confirmed {
            settlement: Settlement::ReadyForPickup,
            ..
        } => "ready",
        OrderStage::Confirmed {
            settlement: Settlement::Unfulfilled,
            ..
        } => "unfulfilled",
    };
    sqlx::query("UPDATE orders SET stage=$2,revision=$3,total=$4 WHERE order_id=$1")
        .bind(id)
        .bind(stage)
        .bind(i64::try_from(o.stage.revision())?)
        .bind(o.stage.total())
        .execute(&mut *db)
        .await?;
    for (product, p) in &o.packed {
        sqlx::query("INSERT INTO reported_packs(order_id,product,version,quantity,reason) VALUES($1,$2,$3,$4,$5)
            ON CONFLICT(order_id,product) DO UPDATE SET version=excluded.version,
            quantity=excluded.quantity,reason=excluded.reason WHERE reported_packs.version < excluded.version")
            .bind(id).bind(product).bind(i64::try_from(p.version)?).bind(&p.quantity)
            .bind((!p.reason.is_empty()).then_some(&p.reason)).execute(&mut *db).await?;
    }
    for p in o.proposals.values() {
        let deadline = match &p.state {
            ProposalState::Pending(m) | ProposalState::Resolved(m, _) => Some(m.deadline),
            ProposalState::WithdrawnBeforeOpening => None,
        };
        sqlx::query("INSERT INTO proposals(order_id,product,version,grams,deadline,outcome) VALUES($1,$2,$3,$4,$5,$6)
            ON CONFLICT(order_id,product,version) DO UPDATE SET outcome=excluded.outcome
            WHERE proposals.outcome IS NULL AND excluded.outcome IS NOT NULL")
            .bind(id).bind(&p.line).bind(i64::try_from(p.version)?).bind(p.quantity()).bind(deadline)
            .bind(p.outcome().map(outcome_name)).execute(&mut *db).await?;
    }
    Ok(())
}

#[test]
fn withdrawal_without_measurement_has_no_price_or_deadline() {
    assert!(matches!(
        proposal_state(None, None, Some(Outcome::Withdrawn)).unwrap(),
        ProposalState::WithdrawnBeforeOpening
    ));
    assert!(proposal_state(None, None, None).is_err());
    assert!(proposal_state(None, Some(1), Some(Outcome::Approved)).is_err());
}
#[test]
fn order_columns_require_a_consistent_stage_and_total() {
    assert!(matches!(
        stage("preparing", 0, None).unwrap(),
        OrderStage::Preparing
    ));
    assert!(stage("checking", 1, None).is_ok());
    assert!(stage("ready", 1, Some(3.into())).is_ok());
    assert!(stage("unfulfilled", 1, Some(0.into())).is_ok());
    assert!(stage("ready", 1, None).is_err());
    assert!(stage("checking", 0, None).is_err());
}
