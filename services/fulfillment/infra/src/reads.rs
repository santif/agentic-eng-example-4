use super::{Postgres, storage};
use anyhow::Result;
use fulfillment::queries::*;
use fulfillment_domain::{Item, PackState, takeover_due};
use messages::Lines;
use sqlx::Row;
use support::columns::version;

fn line_view(item: Item) -> LineView {
    let frozen = match &item.state {
        PackState::AwaitingAnswer(q) | PackState::Withdrawing(q) | PackState::Approved(q) => {
            Some(q.as_decimal().clone())
        }
        _ => None,
    };
    LineView {
        frozen,
        approved: matches!(item.state, PackState::Approved(_)),
        withdrawing: matches!(item.state, PackState::Withdrawing(_)),
        packed: item.packed().cloned(),
        terms: item.terms,
        version: item.version,
    }
}
impl QueueRead for Postgres {
    async fn list_preparations(&self, q: ListPreparations<'_>) -> Result<Queue> {
        let mut db = self.0.snapshot().await?;
        // Only the assignee's lines cross this query boundary. Other work is summarized in SQL.
        let mut mine = Lines::<Lines<LineView>>::new();
        for row in sqlx::query(
            "SELECT l.* FROM preparations p JOIN preparation_lines l USING(order_id)
            WHERE p.phase <> 'done' AND p.picker=$1",
        )
        .bind(q.picker)
        .fetch_all(&mut *db)
        .await?
        {
            mine.entry(row.try_get("order_id")?)
                .or_default()
                .insert(row.try_get("product")?, line_view(storage::item(&row)?));
        }
        let mut tasks = Vec::new();
        for row in sqlx::query(
            "SELECT p.order_id,p.created_at,p.version,p.touched_at,p.paused_at,p.phase,
            p.picker IS NULL AS available,coalesce(p.picker=$1,false) AS mine,
            CASE WHEN p.picker=$1 THEN p.correction_product END AS correction,
            count(*) AS count, bool_or(l.pack_state <> 'available') AS progressed
            FROM preparations p JOIN preparation_lines l USING(order_id)
            WHERE p.phase <> 'done' GROUP BY p.order_id ORDER BY p.created_at,p.order_id",
        )
        .bind(q.picker)
        .fetch_all(&mut *db)
        .await?
        {
            let id: String = row.try_get("order_id")?;
            let available: bool = row.try_get("available")?;
            let assigned: bool = row.try_get("mine")?;
            let work = if assigned {
                Some(Work {
                    items: mine
                        .remove(&id)
                        .ok_or_else(|| anyhow::anyhow!("Missing assigned lines"))?,
                    correction: row.try_get("correction")?,
                    submitted: row.try_get::<&str, _>("phase")? == "submitted",
                })
            } else {
                None
            };
            let remaining = work
                .as_ref()
                .map(|w| w.items.values().filter(|i| i.packed.is_none()).count());
            tasks.push(PreparationView {
                id,
                created: row.try_get("created_at")?,
                version: version(&row, "version")?,
                available,
                mine: assigned,
                remaining,
                work,
                eligible: takeover_due(
                    !available,
                    row.try_get::<Option<i64>, _>("paused_at")?.is_some(),
                    row.try_get("touched_at")?,
                    q.now.0,
                ),
                count: row.try_get::<i64, _>("count")?.try_into()?,
                in_progress: available && row.try_get("progressed")?,
            });
        }
        db.commit().await?;
        Ok(Queue { tasks })
    }
}
