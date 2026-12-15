use super::*;
use fulfillment::queries::*;
use serde_json::Value;

#[derive(Deserialize)]
struct Summary {
    created: i64,
    version: u64,
    touched: i64,
    paused: Option<i64>,
    available: bool,
    mine: bool,
    count: usize,
    in_progress: bool,
    work: Option<Work>,
}
impl QueueRead for Postgres {
    async fn list_preparations(&self, q: ListPreparations<'_>) -> Result<Queue> {
        let rows:Vec<(String,Value)>=sqlx::query_as(
            "SELECT task.key, jsonb_build_object(
                'created',t->'created','version',t->'version','touched',t->'touched','paused',t->'paused',
                'available',t->>'picker' IS NULL,'mine',coalesce(t->>'picker'=$1,false),
                'count',(SELECT count(*) FROM jsonb_each(t->'items')),
                'in_progress',t->>'picker' IS NULL AND EXISTS (
                    SELECT FROM jsonb_each(t->'items') i WHERE i.value->>'packed' IS NOT NULL OR i.value->>'frozen' IS NOT NULL),
                'work',CASE WHEN t->>'picker'=$1 THEN t END)
            FROM state CROSS JOIN LATERAL jsonb_each(document->'tasks') task(key,t)
            WHERE id AND NOT (t->>'done')::boolean
            ORDER BY (t->>'created')::bigint, task.key")
            .bind(q.picker).fetch_all(self.0.pool()).await?;
        let mut tasks = Vec::new();
        for (id, value) in rows {
            let s: Summary = serde_json::from_value(value)?;
            let remaining = s
                .work
                .as_ref()
                .map(|w| w.items.values().filter(|i| i.packed.is_none()).count());
            tasks.push(PreparationView {
                id,
                created: s.created,
                version: s.version,
                available: s.available,
                mine: s.mine,
                eligible: takeover_due(!s.available, s.paused.is_some(), s.touched, q.now.0),
                count: s.count,
                in_progress: s.in_progress,
                remaining,
                work: s.work,
            });
        }
        Ok(Queue { tasks })
    }
}
