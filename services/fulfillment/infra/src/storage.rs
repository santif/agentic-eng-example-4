//! Read original flag-based snapshots and persist a canonical representation.
//! A formerly approved item may still carry its old flag after packing.
use super::*;
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StoredTask {
    pub created: i64,
    pub picker: Option<String>,
    pub version: u64,
    pub touched: i64,
    pub paused: Option<i64>,
    pub items: Lines<StoredItem>,
    pub revision: u64,
    pub submitted: bool,
    pub done: bool,
    pub correction: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StoredItem {
    pub terms: Terms,
    pub version: u64,
    pub frozen: Option<Weight>,
    pub withdrawing: bool,
    pub approved: bool,
    pub packed: Option<Packed>,
    #[serde(default)]
    pub replaced: Vec<Packed>,
}

impl From<StoredTask> for Task {
    fn from(t: StoredTask) -> Self {
        let phase = match (t.done, t.submitted, t.correction) {
            (true, ..) => Phase::Done,
            (_, true, _) => Phase::Submitted,
            (_, _, Some(id)) => Phase::Correction(LineId(id)),
            _ => Phase::Open,
        };
        let items = t
            .items
            .into_iter()
            .map(|(id, item)| {
                let state = match (item.packed, item.frozen, item.approved, item.withdrawing) {
                    (Some(p), ..) => PackState::Settled(p),
                    (_, Some(q), true, _) => PackState::Approved(q),
                    (_, Some(q), _, true) => PackState::Withdrawing(q),
                    (_, Some(q), ..) => PackState::AwaitingAnswer(q),
                    _ => PackState::Available,
                };
                (
                    id,
                    Item {
                        terms: item.terms,
                        version: item.version,
                        state,
                        replaced: item.replaced,
                    },
                )
            })
            .collect();
        Self {
            items,
            created: t.created,
            picker: t.picker,
            version: t.version,
            touched: t.touched,
            paused: t.paused,
            revision: t.revision,
            phase,
        }
    }
}
impl From<Task> for StoredTask {
    fn from(t: Task) -> Self {
        let items = t
            .items
            .into_iter()
            .map(|(id, item)| {
                let (packed, frozen, approved, withdrawing) = match item.state {
                    PackState::Settled(p) => (Some(p), None, false, false),
                    PackState::Approved(q) => (None, Some(q), true, false),
                    PackState::Withdrawing(q) => (None, Some(q), false, true),
                    PackState::AwaitingAnswer(q) => (None, Some(q), false, false),
                    PackState::Available => (None, None, false, false),
                };
                (
                    id,
                    StoredItem {
                        terms: item.terms,
                        version: item.version,
                        packed,
                        frozen,
                        approved,
                        withdrawing,
                        replaced: item.replaced,
                    },
                )
            })
            .collect();
        Self {
            items,
            created: t.created,
            picker: t.picker,
            version: t.version,
            touched: t.touched,
            paused: t.paused,
            revision: t.revision,
            submitted: matches!(t.phase, Phase::Submitted | Phase::Done),
            done: t.phase == Phase::Done,
            correction: if let Phase::Correction(line) = t.phase {
                Some(line.0)
            } else {
                None
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fulfillment::queries::Work;
    use serde_json::json;

    #[test]
    fn legacy_flags_round_trip_through_a_single_pack_state() {
        for (frozen, approved, withdrawing, packed, expected) in [
            (None, false, false, None, PackState::Available),
            (
                Some("810"),
                false,
                false,
                None,
                PackState::AwaitingAnswer(Weight::grams(810.into()).unwrap()),
            ),
            (
                Some("810"),
                false,
                true,
                None,
                PackState::Withdrawing(Weight::grams(810.into()).unwrap()),
            ),
            (
                Some("810"),
                true,
                true,
                None,
                PackState::Approved(Weight::grams(810.into()).unwrap()),
            ),
            (
                None,
                true,
                false,
                Some(json!({"quantity":"810","reason":"","version":1})),
                PackState::Settled(Packed {
                    quantity: 810.into(),
                    version: 1,
                    reason: String::new(),
                }),
            ),
        ] {
            let old = json!({"created":1,"picker":"p","version":3,"touched":1,"paused":null,
                "revision":0,"submitted":false,"done":false,"correction":null,
                "items":{"g":{"version":1,"terms":{"name":"Fruit","requested":"750","unit":"kg","price":"4.50"},
                "frozen":frozen,"approved":approved,"withdrawing":withdrawing,"packed":packed}}});
            let old_view: Work = serde_json::from_value(old.clone()).unwrap();
            assert_eq!(
                old_view.items["g"].approved,
                matches!(expected, PackState::Approved(_))
            );
            assert_eq!(
                old_view.items["g"].withdrawing,
                matches!(expected, PackState::Withdrawing(_))
            );
            let task = Task::from(serde_json::from_value::<StoredTask>(old).unwrap());
            assert_eq!(task.items["g"].state, expected);
            let canonical = serde_json::to_value(StoredTask::from(task)).unwrap();
            let view: Work = serde_json::from_value(canonical.clone()).unwrap();
            assert_eq!(
                view.items["g"].approved,
                matches!(expected, PackState::Approved(_))
            );
            let restored = Task::from(serde_json::from_value::<StoredTask>(canonical).unwrap());
            assert_eq!(restored.items["g"].state, expected);
        }
    }
}
