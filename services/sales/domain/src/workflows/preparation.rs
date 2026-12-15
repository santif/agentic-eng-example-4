use super::*;
use Fact::*;
pub enum PreparationCommand {
    OpenWeightProposal {
        target: ProposalKey,
        quantity: Decimal,
    },
    WithdrawProposal {
        target: ProposalKey,
    },
    RecordProgress {
        order: OrderId,
        line: LineId,
        packed: Packed,
    },
    ConfirmOrder {
        order: OrderId,
        revision: u64,
        lines: Lines<Packed>,
    },
}
impl PreparationCommand {
    pub fn order_id(&self) -> &str {
        match self {
            Self::OpenWeightProposal { target, .. } | Self::WithdrawProposal { target } => {
                &target.order.0
            }
            Self::RecordProgress { order, .. } | Self::ConfirmOrder { order, .. } => &order.0,
        }
    }
}
fn changed(next: Order, facts: Vec<Fact>) -> Change<Order> {
    Change { next, facts }
}
pub fn apply_preparation(
    order: Order,
    cmd: PreparationCommand,
    now: DecisionTime,
) -> Decision<Change<Order>> {
    use PreparationCommand::*;
    match cmd {
        OpenWeightProposal { target, quantity } => {
            open_weight_proposal(order, target, quantity, now)
        }
        WithdrawProposal { target } => withdraw_proposal(order, target, now),
        RecordProgress {
            order: id,
            line,
            packed,
        } => record_progress(order, id.0, line.0, packed),
        ConfirmOrder {
            order: id,
            revision,
            lines,
        } => confirm_order(order, id.0, revision, lines),
    }
}
fn open_weight_proposal(
    mut o: Order,
    target: ProposalKey,
    quantity: Decimal,
    now: DecisionTime,
) -> Decision<Change<Order>> {
    let ProposalKey {
        order: OrderId(order),
        line: LineId(line),
        version: MeasurementVersion(version),
    } = target;
    let customer = o.customer.clone();
    let k = key(&line, version);
    if o.stage.is_final() || o.proposals.contains_key(&k) {
        return Ok(Change {
            next: o,
            facts: vec![],
        });
    }
    let t = o.lines.get(&line).ok_or(Problem::MissingLine)?;
    if version == 0
        || t.unit != Unit::Kg
        || quantity > 1_000_000
        || quantity.normalized().fractional_digit_count() > 0
        || within(t, &quantity)
    {
        return Err(Problem::InvalidMeasurement);
    }
    if o.packed.get(&line).is_some_and(|p| p.version >= version)
        || o.proposals.values().any(|p| {
            p.line == line && (p.version >= version || p.outcome() != Some(Outcome::Withdrawn))
        })
    {
        return Ok(Change {
            next: o,
            facts: vec![],
        });
    }
    let deadline = now.0 + 600_000;
    o.proposals.insert(
        k,
        Proposal {
            line: line.clone(),
            version,
            state: ProposalState::Pending(Measurement { quantity, deadline }),
        },
    );
    Ok(changed(
        o,
        vec![WeightProposalOpened {
            order,
            line,
            version,
            customer: customer.clone(),
            deadline,
        }],
    ))
}
fn withdraw_proposal(
    mut o: Order,
    target: ProposalKey,
    now: DecisionTime,
) -> Decision<Change<Order>> {
    let line = &target.line.0;
    let version = target.version.0;
    if o.stage.is_final() {
        return Ok(changed(o, vec![]));
    }
    let terms = o.lines.get(line).ok_or(Problem::MissingLine)?;
    if version == 0 || terms.unit != Unit::Kg {
        return Err(Problem::InvalidMeasurement);
    }
    if let std::collections::btree_map::Entry::Vacant(entry) = o.proposals.entry(key(line, version))
    {
        entry.insert(Proposal {
            line: line.clone(),
            version,
            state: ProposalState::WithdrawnBeforeOpening,
        });
        let fact = WeightProposalResolved {
            order: target.order.0,
            line: target.line.0,
            version,
            customer: o.customer.clone(),
            outcome: Outcome::Withdrawn,
        };
        return Ok(changed(o, vec![fact]));
    }
    Ok(withdraw(o, target, now))
}
fn record_progress(
    mut o: Order,
    order: String,
    line: String,
    packed: Packed,
) -> Decision<Change<Order>> {
    let customer = o.customer.clone();
    if o.stage.is_final()
        || o.packed
            .get(&line)
            .is_some_and(|p| p.version >= packed.version)
    {
        return Ok(Change {
            next: o,
            facts: vec![],
        });
    }
    if !o.valid(
        &line,
        o.lines.get(&line).ok_or(Problem::MissingLine)?,
        &packed,
    ) {
        return Err(Problem::InvalidPack);
    }
    o.packed.insert(line, packed);
    Ok(changed(
        o,
        vec![ProgressChanged {
            order,
            customer: customer.clone(),
        }],
    ))
}
fn confirm_order(
    mut o: Order,
    order: String,
    revision: u64,
    lines: Lines<Packed>,
) -> Decision<Change<Order>> {
    let customer = o.customer.clone();
    if o.stage.is_final() || revision <= o.stage.revision() {
        return Ok(Change {
            next: o,
            facts: vec![],
        });
    }
    o.stage = OrderStage::Checking(revision);
    for (id, t) in &o.lines {
        let pending = o
            .proposals
            .values()
            .any(|p| p.line == *id && p.outcome().is_none());
        if pending || !lines.get(id).is_some_and(|p| o.valid(id, t, p)) {
            let flagged = id.clone();
            return Ok(changed(
                o,
                vec![
                    PickingCorrectionRequested {
                        order: order.clone(),
                        revision,
                        line: flagged,
                    },
                    ProgressChanged {
                        order,
                        customer: customer.clone(),
                    },
                ],
            ));
        }
    }
    if lines.len() != o.lines.len() {
        return Err(Problem::UnexpectedLine);
    }
    o.packed = lines;
    let total = o.estimate();
    let settlement = Settlement::for_packs(&o.packed);
    o.stage = OrderStage::Confirmed {
        settlement,
        revision,
        total: total.clone(),
    };

    if settlement == Settlement::Unfulfilled {
        Ok(changed(
            o,
            vec![OrderUnfulfilled {
                order,
                revision,
                customer,
            }],
        ))
    } else {
        Ok(changed(
            o,
            vec![OrderReadyForPickup {
                order,
                revision,
                customer,
                total,
            }],
        ))
    }
}
