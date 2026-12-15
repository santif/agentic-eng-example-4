use anyhow::Result;
use fulfillment_domain::{Item, PackState, Phase, Task};
use messages::{Decimal, LineId, Lines, Packed, Weight};
use sqlx::{PgConnection, Row, postgres::PgRow};
use support::columns::{terms, unit_name, version};

pub fn pack_state(
    name: &str,
    version: u64,
    quantity: Option<Decimal>,
    reason: Option<String>,
) -> Result<PackState> {
    use PackState::*;
    let weight = |n| Weight::grams(n).ok_or_else(|| anyhow::anyhow!("Invalid stored weight"));
    Ok(match (name, quantity, reason) {
        ("available", None, None) => Available,
        ("waiting", Some(n), None) => AwaitingAnswer(weight(n)?),
        ("withdrawing", Some(n), None) => Withdrawing(weight(n)?),
        ("approved", Some(n), None) => Approved(weight(n)?),
        ("settled", Some(quantity), reason) => Settled(Packed {
            quantity,
            version,
            reason: reason.unwrap_or_default(),
        }),
        _ => anyhow::bail!("Inconsistent preparation line"),
    })
}
pub fn item(row: &PgRow) -> Result<Item> {
    let version = version(row, "version")?;
    let state = pack_state(
        row.try_get("pack_state")?,
        version,
        row.try_get("quantity")?,
        row.try_get("reason")?,
    )?;
    Ok(Item {
        terms: terms(row)?,
        state,
        version,
        replaced: Vec::new(),
    })
}
fn pack_columns(state: &PackState) -> (&'static str, Option<&Decimal>, Option<&str>) {
    match state {
        PackState::Available => ("available", None, None),
        PackState::AwaitingAnswer(q) => ("waiting", Some(q.as_decimal()), None),
        PackState::Withdrawing(q) => ("withdrawing", Some(q.as_decimal()), None),
        PackState::Approved(q) => ("approved", Some(q.as_decimal()), None),
        PackState::Settled(p) => (
            "settled",
            Some(&p.quantity),
            (!p.reason.is_empty()).then_some(p.reason.as_str()),
        ),
    }
}
pub async fn lock_preparation(db: &mut PgConnection, id: &str) -> Result<Option<Task>> {
    // Two distinct placement messages can refer to the same as-yet absent row.
    let mut row = sqlx::query("SELECT * FROM preparations WHERE order_id=$1 FOR UPDATE")
        .bind(id)
        .fetch_optional(&mut *db)
        .await?;
    if row.is_none() {
        support::lock_key(db, &format!("preparation:{id}")).await?;
        row = sqlx::query("SELECT * FROM preparations WHERE order_id=$1 FOR UPDATE")
            .bind(id)
            .fetch_optional(&mut *db)
            .await?;
    }
    let Some(row) = row else { return Ok(None) };
    let phase = match row.try_get("phase")? {
        "open" => Phase::Open,
        "submitted" => Phase::Submitted,
        "done" => Phase::Done,
        "correction" => Phase::Correction(LineId(row.try_get("correction_product")?)),
        _ => anyhow::bail!("Unknown preparation phase"),
    };
    let mut task = Task {
        phase,
        created: row.try_get("created_at")?,
        picker: row.try_get("picker")?,
        touched: row.try_get("touched_at")?,
        paused: row.try_get("paused_at")?,
        version: version(&row, "version")?,
        revision: version(&row, "revision")?,
        items: Lines::new(),
    };
    for row in sqlx::query("SELECT * FROM preparation_lines WHERE order_id=$1")
        .bind(id)
        .fetch_all(&mut *db)
        .await?
    {
        task.items.insert(row.try_get("product")?, item(&row)?);
    }
    for row in
        sqlx::query("SELECT * FROM replaced_packs WHERE order_id=$1 ORDER BY product,version")
            .bind(id)
            .fetch_all(db)
            .await?
    {
        let line = task
            .items
            .get_mut(row.try_get::<&str, _>("product")?)
            .ok_or_else(|| anyhow::anyhow!("Unknown corrected line"))?;
        line.replaced.push(Packed {
            version: version(&row, "version")?,
            quantity: row.try_get("quantity")?,
            reason: row
                .try_get::<Option<String>, _>("reason")?
                .unwrap_or_default(),
        });
    }
    Ok(Some(task))
}

pub async fn save_preparation(db: &mut PgConnection, id: &str, t: &Task) -> Result<()> {
    let (phase, correction) = match &t.phase {
        Phase::Open => ("open", None),
        Phase::Submitted => ("submitted", None),
        Phase::Done => ("done", None),
        Phase::Correction(line) => ("correction", Some(&line.0)),
    };
    sqlx::query("INSERT INTO preparations(order_id,created_at,picker,version,touched_at,paused_at,revision,phase,correction_product)
        VALUES($1,$2,$3,$4,$5,$6,$7,$8,$9)
        ON CONFLICT(order_id) DO UPDATE SET picker=excluded.picker, version=excluded.version,
            touched_at=excluded.touched_at, paused_at=excluded.paused_at, revision=excluded.revision,
            phase=excluded.phase,correction_product=excluded.correction_product")
        .bind(id).bind(t.created).bind(&t.picker).bind(i64::try_from(t.version)?)
        .bind(t.touched).bind(t.paused).bind(i64::try_from(t.revision)?).bind(phase).bind(correction)
        .execute(&mut *db).await?;
    for (product, line) in &t.items {
        let terms = &line.terms;
        let (state, quantity, reason) = pack_columns(&line.state);
        sqlx::query("INSERT INTO preparation_lines(order_id,product,name,unit,price,requested,advance,version,pack_state,quantity,reason)
            VALUES($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11)
            ON CONFLICT(order_id,product) DO UPDATE SET version=excluded.version,pack_state=excluded.pack_state,
                quantity=excluded.quantity,reason=excluded.reason
            WHERE preparation_lines IS DISTINCT FROM excluded")
            .bind(id).bind(product).bind(&terms.name).bind(unit_name(terms.unit))
            .bind(&terms.price).bind(&terms.requested).bind(terms.advance).bind(i64::try_from(line.version)?)
            .bind(state).bind(quantity).bind(reason).execute(&mut *db).await?;
        for pack in &line.replaced {
            sqlx::query(
                "INSERT INTO replaced_packs(order_id,product,version,quantity,reason)
                VALUES($1,$2,$3,$4,$5) ON CONFLICT DO NOTHING",
            )
            .bind(id)
            .bind(product)
            .bind(i64::try_from(pack.version)?)
            .bind(&pack.quantity)
            .bind((!pack.reason.is_empty()).then_some(&pack.reason))
            .execute(&mut *db)
            .await?;
        }
    }
    Ok(())
}

#[test]
fn pack_columns_round_trip_every_line_state() {
    let weight = Weight::grams(810.into()).unwrap();
    for state in [
        PackState::Available,
        PackState::AwaitingAnswer(weight.clone()),
        PackState::Withdrawing(weight.clone()),
        PackState::Approved(weight),
        PackState::Settled(Packed {
            quantity: 810.into(),
            reason: String::new(),
            version: 1,
        }),
        PackState::Settled(Packed {
            quantity: 0.into(),
            reason: "Expired".into(),
            version: 1,
        }),
    ] {
        let (name, q, reason) = pack_columns(&state);
        assert_eq!(
            pack_state(name, 1, q.cloned(), reason.map(str::to_owned)).unwrap(),
            state
        );
    }
    assert!(pack_state("approved", 1, None, None).is_err());
    assert!(pack_state("waiting", 1, Some(0.into()), None).is_err());
}

#[cfg(test)]
mod tests;
