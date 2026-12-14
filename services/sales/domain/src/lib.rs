//! Sales decides against a transaction-local copy. The caller discards it on refusal.
use bigdecimal::RoundingMode;
use messages::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Offer {
    pub name: String,
    pub unit: Unit,
    pub price: Decimal,
    pub published: bool,
    pub version: u64,
    pub image: String,
    pub previous: Option<Decimal>,
}
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub struct Basket {
    pub lines: Lines<Terms>,
    pub version: u64,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Proposal {
    pub line: String,
    pub version: u64,
    pub quantity: Decimal,
    pub deadline: i64,
    pub outcome: Option<Outcome>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Order {
    pub customer: String,
    pub lines: Lines<Terms>,
    pub placed: i64,
    pub proposals: Lines<Proposal>,
    pub packed: Lines<Packed>,
    pub total: Option<Decimal>,
    pub revision: u64,
}
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub struct Sales {
    pub offers: Lines<Offer>,
    pub baskets: Lines<Basket>,
    pub orders: Lines<Order>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum Command {
    Offer {
        product: String,
        name: String,
        unit: Unit,
        #[serde(deserialize_with = "price")]
        price: Decimal,
        published: bool,
        version: u64,
    },
    Set {
        product: String,
        #[serde(deserialize_with = "quantity")]
        quantity: Decimal,
        version: u64,
    },
    Refresh {
        version: u64,
    },
    Place {
        version: u64,
        #[serde(default)]
        advance: bool,
    },
    Answer {
        order: String,
        line: String,
        version: u64,
        approve: bool,
    },
}
impl Command {
    pub fn role(&self) -> &'static str {
        if matches!(self, Self::Offer { .. }) {
            "merchant"
        } else {
            "customer"
        }
    }
}
pub fn amount(terms: &Terms, q: &Decimal) -> Decimal {
    let n = &terms.price * q;
    let n = if terms.unit == Unit::Kg {
        n / Decimal::from(1000)
    } else {
        n
    };
    n.with_scale_round(2, RoundingMode::HalfUp)
}
pub fn within(t: &Terms, q: &Decimal) -> bool {
    let percent = if t.advance && t.unit == Unit::Kg {
        105
    } else {
        100
    };
    q * 100 <= &t.requested * percent
}
/// The charge for the greatest whole gram that advance permission could cover. Pieces never exceed the request.
pub fn maximum(t: &Terms) -> Decimal {
    if t.unit != Unit::Kg {
        return amount(t, &t.requested);
    }
    let most = (&t.requested * Decimal::from(105) / Decimal::from(100))
        .with_scale_round(0, RoundingMode::Down)
        .min(Decimal::from(1_000_000));
    amount(t, &most)
}
pub fn key(line: &str, version: u64) -> String {
    format!("{line}:{version}")
}
pub fn deadline(now: i64, until: i64, asked: Outcome) -> Outcome {
    if now >= until {
        Outcome::Expired
    } else {
        asked
    }
}

impl Order {
    pub fn estimated_line(&self, line: &str, terms: &Terms) -> Decimal {
        if let Some(pack) = self.packed.get(line) {
            return amount(terms, &pack.quantity);
        }
        let latest = self
            .proposals
            .values()
            .filter(|p| p.line == line)
            .max_by_key(|p| p.version);
        match latest.and_then(|p| p.outcome.map(|outcome| (outcome, &p.quantity))) {
            Some((Outcome::Approved, quantity)) => amount(terms, quantity),
            Some((Outcome::Declined | Outcome::Expired, _)) => Decimal::from(0).with_scale(2),
            _ => amount(terms, &terms.requested),
        }
    }
    pub fn estimate(&self) -> Decimal {
        self.lines
            .iter()
            .map(|(id, terms)| self.estimated_line(id, terms))
            .sum::<Decimal>()
            .with_scale(2)
    }
    fn resolve(
        &mut self,
        id: &str,
        line: &str,
        version: u64,
        now: i64,
        asked: Outcome,
    ) -> Decision<Vec<Event>> {
        let p = self
            .proposals
            .get_mut(&key(line, version))
            .ok_or(Refusal::UnknownProposal)?;
        if p.outcome.is_some() {
            return Err(Refusal::AlreadyResolved);
        }
        let outcome = deadline(now, p.deadline, asked);
        p.outcome = Some(outcome);
        Ok(vec![Event::WeightProposalResolved {
            order: id.into(),
            line: line.into(),
            version,
            customer: self.customer.clone(),
            outcome,
        }])
    }
    fn valid(&self, id: &str, t: &Terms, p: &Packed) -> bool {
        if p.version == 0
            || self.packed.get(id).is_some_and(|prev| {
                prev.version > p.version || (prev.version == p.version && prev != p)
            })
        {
            return false;
        }
        let latest = self
            .proposals
            .values()
            .filter(|x| x.line == id)
            .max_by_key(|x| x.version);
        if let Some(decision) = latest {
            if p.version < decision.version || decision.outcome.is_none() {
                return false;
            }
            match decision.outcome {
                Some(Outcome::Withdrawn) if p.version == decision.version => return false,
                Some(Outcome::Declined | Outcome::Expired) if p.quantity != 0 => return false,
                Some(Outcome::Approved)
                    if p.quantity != 0
                        && (decision.version != p.version || p.quantity != decision.quantity) =>
                {
                    return false;
                }
                _ => {}
            }
        }
        if p.quantity == 0 {
            return !p.reason.trim().is_empty() && p.reason.len() <= 128;
        }
        if p.quantity < 0
            || p.quantity > 1_000_000
            || p.quantity.normalized().fractional_digit_count() > 0
            || !p.reason.is_empty()
        {
            return false;
        }
        if t.unit == Unit::Each {
            return p.quantity <= t.requested;
        }
        if &p.quantity * 100 < &t.requested * 90 {
            return false;
        }
        if let Some(proposal) = self.proposals.get(&key(id, p.version)) {
            return proposal.outcome == Some(Outcome::Approved) && proposal.quantity == p.quantity;
        }
        within(t, &p.quantity)
    }
}

impl Sales {
    pub fn command(
        &mut self,
        actor: &str,
        cmd: Command,
        now: i64,
        new_id: &str,
    ) -> Decision<Vec<Event>> {
        use Command::*;
        match cmd {
            Offer {
                product,
                name,
                unit,
                price,
                published,
                version,
            } => {
                let name = name.trim();
                if name.is_empty() || name.len() > 80 || price <= 0 {
                    return Err(Refusal::InvalidOffer);
                }
                let id = if product.is_empty() {
                    new_id.to_owned()
                } else {
                    product
                };
                let old = self.offers.get(&id);
                if old.map_or(0, |p| p.version) != version || (old.is_none() && id != new_id) {
                    return Err(Refusal::OfferChanged);
                }
                let image = old
                    .map(|o| o.image.clone())
                    .unwrap_or_else(|| "market".into());
                self.offers.insert(
                    id.clone(),
                    self::Offer {
                        name: name.into(),
                        unit,
                        price,
                        published,
                        version: version + 1,
                        image,
                        previous: old.map(|p| p.price.clone()),
                    },
                );
                Ok(vec![Event::OfferChanged {
                    product: id,
                    published,
                }])
            }
            Set {
                product,
                quantity,
                version,
            } => {
                let basket = self.baskets.entry(actor.into()).or_default();
                if version != basket.version {
                    return Err(Refusal::BasketChanged);
                }
                if quantity == 0 {
                    basket.lines.remove(&product);
                } else {
                    let o = self
                        .offers
                        .get(&product)
                        .filter(|o| o.published)
                        .ok_or(Refusal::Unavailable)?;
                    basket.lines.insert(
                        product,
                        Terms {
                            name: o.name.clone(),
                            unit: o.unit,
                            price: o.price.clone(),
                            requested: quantity,
                            advance: false,
                        },
                    );
                }
                basket.version += 1;
                Ok(vec![Event::BasketChanged {
                    customer: actor.into(),
                }])
            }
            Refresh { version } => {
                let b = self.baskets.entry(actor.into()).or_default();
                if b.version != version {
                    return Err(Refusal::BasketChanged);
                }
                for (id, t) in &mut b.lines {
                    let o = self
                        .offers
                        .get(id)
                        .filter(|o| o.published)
                        .ok_or(Refusal::Unavailable)?;
                    if t.unit != o.unit {
                        return Err(Refusal::UnitChanged);
                    }
                    t.price = o.price.clone();
                    t.name = o.name.clone();
                }
                b.version += 1;
                Ok(vec![Event::BasketChanged {
                    customer: actor.into(),
                }])
            }
            Place { version, advance } => {
                let b = self.baskets.entry(actor.into()).or_default();
                if b.version != version {
                    return Err(Refusal::BasketChanged);
                }
                if b.lines.is_empty() {
                    return Err(Refusal::EmptyBasket);
                }
                for (id, t) in &b.lines {
                    let o = self
                        .offers
                        .get(id)
                        .filter(|o| o.published)
                        .ok_or(Refusal::Unavailable)?;
                    if o.price != t.price || o.unit != t.unit || o.name != t.name {
                        return Err(Refusal::TermsChanged);
                    }
                }
                let mut lines = std::mem::take(&mut b.lines);
                b.version += 1;
                for t in lines.values_mut() {
                    t.advance = advance && t.unit == Unit::Kg
                }
                self.orders.insert(
                    new_id.into(),
                    Order {
                        customer: actor.into(),
                        lines: lines.clone(),
                        placed: now,
                        proposals: Lines::new(),
                        packed: Lines::new(),
                        total: None,
                        revision: 0,
                    },
                );
                Ok(vec![Event::OrderPlaced {
                    order: new_id.into(),
                    customer: actor.into(),
                    lines,
                }])
            }
            Answer {
                order,
                line,
                version,
                approve,
            } => self
                .orders
                .get_mut(&order)
                .filter(|o| o.customer == actor)
                .ok_or(Refusal::NotFound)?
                .resolve(
                    &order,
                    &line,
                    version,
                    now,
                    if approve {
                        Outcome::Approved
                    } else {
                        Outcome::Declined
                    },
                ),
        }
    }

    pub fn expire(&mut self, id: &str, line: &str, version: u64, now: i64) -> Vec<Event> {
        let Some(o) = self.orders.get_mut(id) else {
            return vec![];
        };
        if o.proposals
            .get(&key(line, version))
            .is_some_and(|p| p.outcome.is_none() && now >= p.deadline)
        {
            return o
                .resolve(id, line, version, now, Outcome::Expired)
                .unwrap_or_default();
        }
        vec![]
    }
    pub fn react(&mut self, event: Event, now: i64) -> Decision<Vec<Event>> {
        use Event::*;
        match event {
            ExcessWeightMeasured {
                order,
                line,
                version,
                quantity,
            } => {
                let o = self.orders.get_mut(&order).ok_or(Refusal::MissingOrder)?;
                let k = key(&line, version);
                if o.total.is_some() || o.proposals.contains_key(&k) {
                    return Ok(vec![]);
                }
                let t = o.lines.get(&line).ok_or(Refusal::MissingLine)?;
                if version == 0
                    || t.unit != Unit::Kg
                    || quantity > 1_000_000
                    || quantity.normalized().fractional_digit_count() > 0
                    || within(t, &quantity)
                {
                    return Err(Refusal::InvalidMeasurement);
                }
                if o.packed.get(&line).is_some_and(|p| p.version >= version)
                    || o.proposals.values().any(|p| {
                        p.line == line
                            && (p.version >= version || p.outcome != Some(Outcome::Withdrawn))
                    })
                {
                    return Ok(vec![]);
                }
                let deadline = now + 600_000;
                o.proposals.insert(
                    k,
                    Proposal {
                        line: line.clone(),
                        version,
                        quantity,
                        deadline,
                        outcome: None,
                    },
                );
                Ok(vec![WeightProposalOpened {
                    order,
                    line,
                    version,
                    customer: o.customer.clone(),
                    deadline,
                }])
            }
            WithdrawalRequested {
                order,
                line,
                version,
            } => {
                let o = self.orders.get_mut(&order).ok_or(Refusal::MissingOrder)?;
                if o.total.is_some() {
                    return Ok(vec![]);
                }
                if !o.lines.contains_key(&line) {
                    return Err(Refusal::MissingLine);
                }
                let p = o
                    .proposals
                    .entry(key(&line, version))
                    .or_insert_with(|| Proposal {
                        line: line.clone(),
                        version,
                        quantity: 0.into(),
                        deadline: now + 600_000,
                        outcome: None,
                    });
                if p.outcome.is_some() {
                    return Ok(vec![]);
                }
                o.resolve(&order, &line, version, now, Outcome::Withdrawn)
            }
            LineChanged {
                order,
                line,
                packed,
            } => {
                let o = self.orders.get_mut(&order).ok_or(Refusal::MissingOrder)?;
                if o.total.is_some()
                    || o.packed
                        .get(&line)
                        .is_some_and(|p| p.version >= packed.version)
                {
                    return Ok(vec![]);
                }
                if !o.valid(
                    &line,
                    o.lines.get(&line).ok_or(Refusal::MissingLine)?,
                    &packed,
                ) {
                    return Err(Refusal::InvalidPack);
                }
                o.packed.insert(line, packed);
                Ok(vec![ProgressChanged {
                    order,
                    customer: o.customer.clone(),
                }])
            }
            PickingSubmitted {
                order,
                revision,
                lines,
            } => {
                let o = self.orders.get_mut(&order).ok_or(Refusal::MissingOrder)?;
                if o.total.is_some() || revision <= o.revision {
                    return Ok(vec![]);
                }
                o.revision = revision;
                for (id, t) in &o.lines {
                    let pending = o
                        .proposals
                        .values()
                        .any(|p| p.line == *id && p.outcome.is_none());
                    if pending || !lines.get(id).is_some_and(|p| o.valid(id, t, p)) {
                        return Ok(vec![
                            PickingCorrectionRequested {
                                order: order.clone(),
                                revision,
                                line: id.clone(),
                            },
                            ProgressChanged {
                                order,
                                customer: o.customer.clone(),
                            },
                        ]);
                    }
                }
                if lines.len() != o.lines.len() {
                    return Err(Refusal::UnexpectedLine);
                }
                o.packed = lines;
                let total = o.estimate();
                o.total = Some(total.clone());
                let customer = o.customer.clone();
                if o.packed.values().all(|p| p.quantity == 0) {
                    Ok(vec![OrderUnfulfilled {
                        order,
                        revision,
                        customer,
                    }])
                } else {
                    Ok(vec![OrderReadyForPickup {
                        order,
                        revision,
                        customer,
                        total,
                    }])
                }
            }
            _ => Ok(vec![]),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn receipts() {
        let t = Terms {
            name: "Grapes".into(),
            price: decimal("4.50", 2).unwrap(),
            unit: Unit::Kg,
            requested: 750.into(),
            advance: false,
        };
        for (q, total) in [(750, "5.38"), (735, "5.31"), (810, "5.65"), (0, "2.00")] {
            assert_eq!(
                (amount(&t, &q.into()) + Decimal::from(2)).to_string(),
                total
            )
        }
    }
    #[test]
    fn expiry_wins_at_equality() {
        assert_eq!(deadline(599, 600, Outcome::Approved), Outcome::Approved);
        for now in [600, 601] {
            assert_eq!(deadline(now, 600, Outcome::Approved), Outcome::Expired)
        }
    }
    #[test]
    fn lossless_wire() {
        for n in ["450", "\"450\"", "\"0450.00\"", "450.0"] {
            let c: Command = serde_json::from_str(&format!(
                r#"{{"action":"set","product":"x","quantity":{n},"version":0}}"#
            ))
            .unwrap();
            assert!(matches!(c,Command::Set{quantity,..} if quantity==450))
        }
    }
}
