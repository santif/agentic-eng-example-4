use super::*;
mod packing;
mod reactions;
use packing::record_pack;
pub use reactions::*;
#[derive(Debug)]
pub struct Change {
    pub next: Task,
    pub facts: Vec<Fact>,
}

pub enum Action {
    ClaimPreparation,
    TakeOverPreparation,
    ReleasePreparation,
    RecordPack { line: LineId, quantity: Decimal },
    OmitLine { line: LineId, reason: String },
    WithdrawPack { line: LineId },
    SubmitPreparation,
}
pub struct PickerCommand {
    pub order: OrderId,
    pub version: u64,
    pub action: Action,
}

pub fn prepare(
    task: Option<Task>,
    actor: &str,
    cmd: PickerCommand,
    now: DecisionTime,
) -> Decision<Change> {
    use Action::*;
    let mut t = task.ok_or(Problem::NotFound)?;
    if !matches!(t.phase, Phase::Open | Phase::Correction(_)) || t.version != cmd.version {
        return Err(Problem::StaleTask);
    }
    let assigned = t.picker.as_deref() == Some(actor);
    let order = cmd.order.0;
    let mut facts = vec![];
    match cmd.action {
        ClaimPreparation if t.picker.is_none() => t.picker = Some(actor.into()),
        TakeOverPreparation if !assigned && t.eligible(now.0) => t.picker = Some(actor.into()),
        ClaimPreparation | TakeOverPreparation => return Err(Problem::AlreadyClaimed),
        _ if !assigned => return Err(Problem::NotAssigned),
        ReleasePreparation => t.picker = None,
        RecordPack { line, quantity } => {
            let item = t.items.remove(&line.0).ok_or(Problem::MissingLine)?;
            let (next, fact) = record_pack(item, &order, &line, packing::Pack::Measured(quantity))?;
            t.items.insert(line.0, next);
            facts.push(fact);
            t.phase = Phase::Open;
        }
        OmitLine { line, reason } => {
            let item = t.items.remove(&line.0).ok_or(Problem::MissingLine)?;
            let (next, fact) = record_pack(item, &order, &line, packing::Pack::Omitted(reason))?;
            t.items.insert(line.0, next);
            facts.push(fact);
            t.phase = Phase::Open;
        }
        WithdrawPack { line } => {
            let item = t.items.get_mut(&line.0).ok_or(Problem::MissingLine)?;
            let PackState::AwaitingAnswer(q) = &item.state else {
                return Err(Problem::NotWaiting);
            };
            item.state = PackState::Withdrawing(q.clone());
            facts.push(Fact::WithdrawalRequested {
                order: order.clone(),
                line: line.0,
                version: item.version,
            });
        }
        SubmitPreparation => {
            let lines = t
                .items
                .iter()
                .map(|(l, i)| Ok((l.clone(), i.packed().cloned().ok_or(Problem::Unfinished)?)))
                .collect::<Decision<_>>()?;
            t.phase = Phase::Submitted;
            t.revision += 1;
            facts.push(Fact::PickingSubmitted {
                order: order.clone(),
                revision: t.revision,
                lines,
            });
        }
    }
    t.version += 1;
    t.touched = now.0;
    t.paused = None;
    t.pause(now.0);
    facts.push(Fact::AssignmentChanged { order });
    Ok(Change { next: t, facts })
}
