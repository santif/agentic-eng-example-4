use super::*;
pub enum SalesCommand {
    StartPreparation {
        lines: Lines<Terms>,
    },
    ApplyWeightDecision {
        line: LineId,
        version: MeasurementVersion,
        outcome: Outcome,
    },
    ReopenLine {
        revision: u64,
        line: LineId,
    },
    ClosePreparation {
        revision: u64,
    },
}

pub fn start_preparation(lines: Lines<Terms>, now: DecisionTime) -> Task {
    let items = lines
        .into_iter()
        .map(|(id, terms)| {
            (
                id,
                Item {
                    terms,
                    version: 0,
                    state: PackState::Available,
                    replaced: vec![],
                },
            )
        })
        .collect();
    Task {
        created: now.0,
        picker: None,
        touched: now.0,
        paused: None,
        version: 0,
        revision: 0,
        phase: Phase::Open,
        items,
    }
}
pub fn apply_sales(
    task: Option<Task>,
    order: OrderId,
    command: SalesCommand,
    now: DecisionTime,
) -> Decision<Change> {
    use SalesCommand::*;
    let mut facts = vec![];
    let order = order.0;
    let t = match (task, command) {
        (Some(t), StartPreparation { .. }) => return Ok(Change { next: t, facts }),
        (None, StartPreparation { lines }) => start_preparation(lines, now),
        (None, _) => return Err(Problem::MissingOrder),
        (
            Some(mut t),
            ApplyWeightDecision {
                line,
                version,
                outcome,
            },
        ) => {
            let item = t.items.get_mut(&line.0).ok_or(Problem::MissingLine)?;
            let (PackState::AwaitingAnswer(q) | PackState::Withdrawing(q)) = &item.state else {
                return Ok(Change { next: t, facts });
            };
            if item.version != version.0 {
                return Ok(Change { next: t, facts });
            }
            item.state = match outcome {
                Outcome::Approved => PackState::Approved(q.clone()),
                Outcome::Withdrawn => PackState::Available,
                Outcome::Declined | Outcome::Expired => {
                    let packed = Packed {
                        quantity: 0.into(),
                        version: version.0,
                        reason: format!("{outcome:?}"),
                    };
                    facts.push(Fact::LineChanged {
                        order: order.clone(),
                        line: line.0,
                        packed: packed.clone(),
                    });
                    PackState::Settled(packed)
                }
            };
            t.version += 1;
            t.pause(now.0);
            t
        }
        (Some(mut t), ReopenLine { line, revision })
            if t.phase == Phase::Submitted && t.revision == revision =>
        {
            let item = t.items.get_mut(&line.0).ok_or(Problem::MissingLine)?;
            if let PackState::Settled(previous) =
                std::mem::replace(&mut item.state, PackState::Available)
            {
                item.replaced.push(previous)
            }
            t.phase = Phase::Correction(line);
            t.version += 1;
            t
        }
        (Some(mut t), ClosePreparation { revision })
            if t.phase == Phase::Submitted && t.revision == revision =>
        {
            t.phase = Phase::Done;
            t.version += 1;
            t
        }
        (Some(t), _) => return Ok(Change { next: t, facts }),
    };
    facts.push(Fact::AssignmentChanged { order });
    Ok(Change { next: t, facts })
}
