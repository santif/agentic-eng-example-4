use super::*;
pub(super) enum Pack {
    Measured(Decimal),
    Omitted(String),
}
pub(super) fn record_pack(
    mut item: Item,
    order: &str,
    line: &LineId,
    pack: Pack,
) -> Decision<(Item, Fact)> {
    let new_pack = match &item.state {
        PackState::Settled(_) => return Err(Problem::LineSettled),
        PackState::AwaitingAnswer(_) | PackState::Withdrawing(_) => return Err(Problem::Waiting),
        PackState::Approved(q) if matches!(&pack, Pack::Measured(n) if n != q.as_decimal()) => {
            return Err(Problem::WrongPack);
        }
        PackState::Approved(_) => false,
        PackState::Available => true,
    };
    let (quantity, reason) = match pack {
        Pack::Measured(q) => (
            Quantity::measured(item.terms.unit, q)
                .ok_or(Problem::InvalidQuantity)?
                .into_decimal(),
            String::new(),
        ),
        Pack::Omitted(reason) if reason.trim().is_empty() || reason.len() > 128 => {
            return Err(Problem::ReasonRequired);
        }
        Pack::Omitted(reason) => (Decimal::from(0), reason),
    };
    let ask = new_pack && needs_consent(&item.terms, &quantity)?;
    if new_pack {
        item.version += 1
    }
    if ask {
        item.state = PackState::AwaitingAnswer(
            Weight::grams(quantity.clone()).ok_or(Problem::InvalidQuantity)?,
        );
        let version = item.version;
        return Ok((
            item,
            Fact::ExcessWeightMeasured {
                order: order.into(),
                line: line.0.clone(),
                version,
                quantity,
            },
        ));
    }
    let packed = Packed {
        quantity,
        version: item.version,
        reason,
    };
    item.state = PackState::Settled(packed.clone());
    Ok((
        item,
        Fact::LineChanged {
            order: order.into(),
            line: line.0.clone(),
            packed,
        },
    ))
}
