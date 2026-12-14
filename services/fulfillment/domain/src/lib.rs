//! Fulfillment owns the physical pack and the assignment lease.
use messages::*;
use serde::{Deserialize, Serialize};
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub struct Fulfillment {
    pub tasks: Lines<Task>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Task {
    pub created: i64,
    pub picker: Option<String>,
    pub version: u64,
    pub touched: i64,
    pub paused: Option<i64>,
    pub items: Lines<Item>,
    pub revision: u64,
    pub submitted: bool,
    pub done: bool,
    pub correction: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Item {
    pub terms: Terms,
    pub version: u64,
    pub frozen: Option<Decimal>,
    pub withdrawing: bool,
    pub approved: bool,
    pub packed: Option<Packed>,
    #[serde(default)]
    pub replaced: Vec<Packed>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Command {
    pub order: String,
    pub version: u64,
    pub action: Action,
    #[serde(default)]
    pub line: String,
    #[serde(default, deserialize_with = "quantity")]
    pub quantity: Decimal,
    #[serde(default)]
    pub reason: String,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    Claim,
    Takeover,
    Release,
    Measure,
    Withdraw,
    Submit,
}

pub fn needs_consent(t: &Terms, q: &Decimal) -> Decision<bool> {
    if q < &Decimal::from(0) || q.normalized().fractional_digit_count() > 0 {
        return Err(Refusal::InvalidQuantity);
    }
    if q == &Decimal::from(0) {
        return Ok(false);
    }
    if t.unit == Unit::Each {
        return if q <= &t.requested {
            Ok(false)
        } else {
            Err(Refusal::TooMany)
        };
    }
    if q * 100 < &t.requested * 90 {
        return Err(Refusal::TooLight);
    }
    Ok(q * 100 > &t.requested * (if t.advance { 105 } else { 100 }))
}
/// Interpret the durable item once before choosing a transition.
enum PackState<'a> {
    Available,
    AwaitingAnswer,
    Withdrawing,
    Approved(&'a Decimal),
    Settled,
}
impl Item {
    fn state(&self) -> PackState<'_> {
        use PackState::*;
        match (&self.packed, &self.frozen, self.approved, self.withdrawing) {
            (Some(_), ..) => Settled,
            (_, Some(quantity), true, _) => Approved(quantity),
            (_, Some(_), _, true) => Withdrawing,
            (_, Some(_), ..) => AwaitingAnswer,
            _ => Available,
        }
    }
    fn waiting(&self) -> bool {
        matches!(
            self.state(),
            PackState::AwaitingAnswer | PackState::Withdrawing
        )
    }
}

impl Task {
    pub fn eligible(&self, now: i64) -> bool {
        self.picker.is_some() && self.paused.is_none() && now - self.touched >= 900_000
    }
    fn pause(&mut self, now: i64) {
        let waiting = self.items.values().any(Item::waiting);
        match (waiting, self.paused) {
            (true, None) => self.paused = Some(now),
            (false, Some(start)) => {
                self.touched += now - start;
                self.paused = None
            }
            _ => {}
        }
    }
    fn pack(&mut self, cmd: &Command) -> Decision<Event> {
        let item = self.items.get_mut(&cmd.line).ok_or(Refusal::MissingLine)?;
        let new_pack = match item.state() {
            PackState::Settled => return Err(Refusal::LineSettled),
            PackState::AwaitingAnswer | PackState::Withdrawing => return Err(Refusal::Waiting),
            PackState::Approved(q) if &cmd.quantity != q && cmd.quantity != 0 => {
                return Err(Refusal::WrongPack);
            }
            PackState::Approved(_) => false,
            PackState::Available => true,
        };
        if cmd.quantity == 0 && (cmd.reason.trim().is_empty() || cmd.reason.len() > 128) {
            return Err(Refusal::ReasonRequired);
        }
        let ask = new_pack && needs_consent(&item.terms, &cmd.quantity)?;
        if new_pack {
            item.version += 1;
        }
        if ask {
            item.frozen = Some(cmd.quantity.clone());
            return Ok(Event::ExcessWeightMeasured {
                order: cmd.order.clone(),
                line: cmd.line.clone(),
                version: item.version,
                quantity: cmd.quantity.clone(),
            });
        }
        let packed = Packed {
            quantity: cmd.quantity.clone(),
            version: item.version,
            reason: if cmd.quantity == 0 {
                cmd.reason.clone()
            } else {
                String::new()
            },
        };
        item.packed = Some(packed.clone());
        item.frozen = None;
        Ok(Event::LineChanged {
            order: cmd.order.clone(),
            line: cmd.line.clone(),
            packed,
        })
    }
}
impl Fulfillment {
    pub fn command(&mut self, actor: &str, cmd: Command, now: i64) -> Decision<Vec<Event>> {
        use Action::*;
        let t = self.tasks.get_mut(&cmd.order).ok_or(Refusal::NotFound)?;
        if t.done || t.submitted || t.version != cmd.version {
            return Err(Refusal::StaleTask);
        }
        let assigned = t.picker.as_deref() == Some(actor);
        let mut out = vec![];
        match cmd.action {
            Claim if t.picker.is_none() => t.picker = Some(actor.into()),
            Takeover if !assigned && t.eligible(now) => t.picker = Some(actor.into()),
            Claim | Takeover => return Err(Refusal::AlreadyClaimed),
            _ if !assigned => return Err(Refusal::NotAssigned),
            Release => t.picker = None,
            Measure => {
                out.push(t.pack(&cmd)?);
                t.correction = None
            }
            Withdraw => {
                let item = t.items.get_mut(&cmd.line).ok_or(Refusal::MissingLine)?;
                if !matches!(item.state(), PackState::AwaitingAnswer) {
                    return Err(Refusal::NotWaiting);
                }
                item.withdrawing = true;
                out.push(Event::WithdrawalRequested {
                    order: cmd.order.clone(),
                    line: cmd.line,
                    version: item.version,
                });
            }
            Submit => {
                let lines = t
                    .items
                    .iter()
                    .map(|(l, i)| Ok((l.clone(), i.packed.clone().ok_or(Refusal::Unfinished)?)))
                    .collect::<Decision<_>>()?;
                t.submitted = true;
                t.revision += 1;
                out.push(Event::PickingSubmitted {
                    order: cmd.order.clone(),
                    revision: t.revision,
                    lines,
                })
            }
        }
        t.version += 1;
        t.touched = now;
        t.paused = None;
        t.pause(now);
        out.push(Event::AssignmentChanged { order: cmd.order });
        Ok(out)
    }
    pub fn react(&mut self, e: Event, now: i64) -> Decision<Vec<Event>> {
        use Event::*;
        let mut out = vec![];
        match e {
            OrderPlaced { order, lines, .. } => {
                let items = lines
                    .into_iter()
                    .map(|(k, terms)| {
                        (
                            k,
                            Item {
                                terms,
                                version: 0,
                                frozen: None,
                                withdrawing: false,
                                approved: false,
                                packed: None,
                                replaced: vec![],
                            },
                        )
                    })
                    .collect();
                self.tasks.entry(order.clone()).or_insert(Task {
                    created: now,
                    picker: None,
                    version: 0,
                    touched: now,
                    paused: None,
                    items,
                    revision: 0,
                    submitted: false,
                    done: false,
                    correction: None,
                });
                out.push(AssignmentChanged { order })
            }
            WeightProposalResolved {
                order,
                line,
                version,
                outcome,
                ..
            } => {
                let t = self.tasks.get_mut(&order).ok_or(Refusal::MissingOrder)?;
                let i = t.items.get_mut(&line).ok_or(Refusal::MissingLine)?;
                if i.version != version || !i.waiting() {
                    return Ok(vec![]);
                }
                i.withdrawing = false;
                match outcome {
                    Outcome::Approved => i.approved = true,
                    Outcome::Withdrawn => i.frozen = None,
                    Outcome::Declined | Outcome::Expired => {
                        i.frozen = None;
                        let packed = Packed {
                            quantity: 0.into(),
                            version,
                            reason: format!("{outcome:?}"),
                        };
                        i.packed = Some(packed.clone());
                        out.push(LineChanged {
                            order: order.clone(),
                            line,
                            packed,
                        })
                    }
                }
                t.version += 1;
                t.pause(now);
                out.push(AssignmentChanged { order })
            }
            PickingCorrectionRequested {
                order,
                revision,
                line,
            } => {
                let t = self.tasks.get_mut(&order).ok_or(Refusal::MissingOrder)?;
                if t.submitted && t.revision == revision && !t.done {
                    let i = t.items.get_mut(&line).ok_or(Refusal::MissingLine)?;
                    if let Some(previous) = i.packed.take() {
                        i.replaced.push(previous);
                    }
                    i.frozen = None;
                    i.approved = false;
                    i.withdrawing = false;
                    t.correction = Some(line);
                    t.submitted = false;
                    t.version += 1;
                    out.push(AssignmentChanged { order })
                }
            }
            OrderReadyForPickup {
                order, revision, ..
            }
            | OrderUnfulfilled {
                order, revision, ..
            } => {
                let t = self.tasks.get_mut(&order).ok_or(Refusal::MissingOrder)?;
                if t.submitted && t.revision == revision && !t.done {
                    t.done = true;
                    t.version += 1;
                    out.push(AssignmentChanged { order })
                }
            }
            _ => {}
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn grapes() -> Terms {
        Terms {
            name: "Grapes".into(),
            unit: Unit::Kg,
            price: decimal("4.50", 2).unwrap(),
            requested: 750.into(),
            advance: false,
        }
    }
    fn command(action: Action, version: u64) -> Command {
        Command {
            order: "o".into(),
            version,
            action,
            line: "g".into(),
            quantity: 810.into(),
            reason: String::new(),
        }
    }
    #[test]
    fn pack_limits() {
        let mut t = grapes();
        assert!(needs_consent(&t, &674.into()).is_err());
        assert_eq!(needs_consent(&t, &675.into()), Ok(false));
        assert_eq!(needs_consent(&t, &751.into()), Ok(true));
        t.advance = true;
        for n in 675..900 {
            assert_eq!(needs_consent(&t, &n.into()), Ok(n > 787))
        }
    }
    #[test]
    fn competing_claims_and_pause() {
        let mut f = Fulfillment::default();
        f.react(
            Event::OrderPlaced {
                order: "o".into(),
                customer: "a".into(),
                lines: Lines::from([("g".into(), grapes())]),
            },
            0,
        )
        .unwrap();
        f.command("a", command(Action::Claim, 0), 0).unwrap();
        assert!(f.command("b", command(Action::Claim, 0), 0).is_err());
        assert!(!f.tasks["o"].eligible(899000));
        assert!(f.tasks["o"].eligible(900000));
        f.command("a", command(Action::Measure, 1), 1000).unwrap();
        assert!(!f.tasks["o"].eligible(9999999));
        let decision = |version| Event::WeightProposalResolved {
            order: "o".into(),
            line: "g".into(),
            version,
            customer: "c".into(),
            outcome: Outcome::Approved,
        };
        f.react(decision(0), 4000).unwrap();
        assert!(!f.tasks["o"].items["g"].approved);
        f.react(decision(1), 5000).unwrap();
        assert!(!f.tasks["o"].eligible(904999));
        assert!(f.tasks["o"].eligible(905000));
        assert!(f.command("b", command(Action::Takeover, 3), 905000).is_ok());
        assert!(f.command("a", command(Action::Measure, 3), 906000).is_err())
    }
}
