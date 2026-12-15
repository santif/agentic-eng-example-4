use anyhow::Result;
use messages::*;
use serde::{Deserialize, Serialize};
pub struct ListPreparations<'a> {
    pub picker: &'a str,
    pub now: DecisionTime,
}
pub trait QueueRead: Sync {
    fn list_preparations(
        &self,
        q: ListPreparations<'_>,
    ) -> impl Future<Output = Result<Queue>> + Send;
}
#[derive(Serialize)]
pub struct Queue {
    pub tasks: Vec<PreparationView>,
}
#[derive(Serialize)]
pub struct PreparationView {
    pub id: String,
    pub created: i64,
    pub version: u64,
    pub available: bool,
    pub eligible: bool,
    pub mine: bool,
    pub count: usize,
    pub in_progress: bool,
    pub remaining: Option<usize>,
    pub work: Option<Work>,
}
#[derive(Serialize, Deserialize)]
pub struct Work {
    pub items: Lines<LineView>,
    pub correction: Option<String>,
    pub submitted: bool,
}
#[derive(Deserialize)]
struct StoredLineView {
    terms: Terms,
    version: u64,
    frozen: Option<Decimal>,
    approved: bool,
    withdrawing: bool,
    packed: Option<Packed>,
}
#[derive(Serialize, Deserialize)]
#[serde(from = "StoredLineView")]
pub struct LineView {
    pub terms: Terms,
    pub version: u64,
    pub frozen: Option<Decimal>,
    pub approved: bool,
    pub withdrawing: bool,
    pub packed: Option<Packed>,
}

impl From<StoredLineView> for LineView {
    fn from(row: StoredLineView) -> Self {
        let frozen = if row.packed.is_some() {
            None
        } else {
            row.frozen
        };
        let approved = frozen.is_some() && row.approved;
        Self {
            terms: row.terms,
            version: row.version,
            approved,
            withdrawing: frozen.is_some() && !approved && row.withdrawing,
            frozen,
            packed: row.packed,
        }
    }
}

impl<R: QueueRead> QueueRead for super::Service<R> {
    async fn list_preparations(&self, q: ListPreparations<'_>) -> Result<Queue> {
        self.0.list_preparations(q).await
    }
}
