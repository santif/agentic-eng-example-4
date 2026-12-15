use super::*;

#[derive(Clone, Debug)]
pub struct Measurement {
    pub quantity: Decimal,
    pub deadline: i64,
}
#[derive(Clone, Debug)]
pub enum ProposalState {
    Pending(Measurement),
    Resolved(Measurement, Outcome),
    WithdrawnBeforeOpening,
}
#[derive(Clone, Debug)]
pub struct Proposal {
    pub line: String,
    pub version: u64,
    pub state: ProposalState,
}
impl Proposal {
    pub fn outcome(&self) -> Option<Outcome> {
        match self.state {
            ProposalState::Pending(_) => None,
            ProposalState::Resolved(_, outcome) => Some(outcome),
            ProposalState::WithdrawnBeforeOpening => Some(Outcome::Withdrawn),
        }
    }
    pub fn quantity(&self) -> Option<&Decimal> {
        match &self.state {
            ProposalState::Pending(m) | ProposalState::Resolved(m, _) => Some(&m.quantity),
            ProposalState::WithdrawnBeforeOpening => None,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Settlement {
    ReadyForPickup,
    Unfulfilled,
}
impl Settlement {
    pub fn for_packs(packs: &Lines<Packed>) -> Self {
        if packs.values().all(|p| p.quantity == 0) {
            Self::Unfulfilled
        } else {
            Self::ReadyForPickup
        }
    }
}
#[derive(Debug, Clone)]
pub enum OrderStage {
    Preparing,
    Checking(u64),
    Confirmed {
        revision: u64,
        total: Decimal,
        settlement: Settlement,
    },
}
impl OrderStage {
    pub fn is_final(&self) -> bool {
        matches!(self, Self::Confirmed { .. })
    }
    pub fn revision(&self) -> u64 {
        match self {
            Self::Preparing => 0,
            Self::Checking(r) | Self::Confirmed { revision: r, .. } => *r,
        }
    }
    pub fn total(&self) -> Option<&Decimal> {
        if let Self::Confirmed { total, .. } = self {
            Some(total)
        } else {
            None
        }
    }
}
#[derive(Clone, Debug)]
pub struct Order {
    pub customer: String,
    pub lines: Lines<Terms>,
    pub placed: i64,
    pub proposals: Lines<Proposal>,
    pub packed: Lines<Packed>,
    pub stage: OrderStage,
}
impl Order {
    pub fn estimated_line(&self, line: &str, terms: &Terms) -> Decimal {
        let latest = self
            .proposals
            .values()
            .filter(|p| p.line == line)
            .max_by_key(|p| p.version);
        estimate_line(
            self.packed.get(line),
            latest.and_then(|p| p.outcome().zip(p.quantity())),
            terms,
        )
    }
    pub fn estimate(&self) -> Decimal {
        self.lines
            .iter()
            .map(|(id, terms)| self.estimated_line(id, terms))
            .sum::<Decimal>()
            .with_scale(2)
    }
    pub(crate) fn valid(&self, id: &str, t: &Terms, p: &Packed) -> bool {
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
            if p.version < decision.version || decision.outcome().is_none() {
                return false;
            }
            match decision.outcome() {
                Some(Outcome::Withdrawn) if p.version == decision.version => return false,
                Some(Outcome::Declined | Outcome::Expired) if p.quantity != 0 => return false,
                Some(Outcome::Approved)
                    if p.quantity != 0
                        && (decision.version != p.version
                            || decision.quantity() != Some(&p.quantity)) =>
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
            return proposal.outcome() == Some(Outcome::Approved)
                && proposal.quantity() == Some(&p.quantity);
        }
        within(t, &p.quantity)
    }
}

pub fn estimate_line(
    pack: Option<&Packed>,
    latest: Option<(Outcome, &Decimal)>,
    terms: &Terms,
) -> Decimal {
    if let Some(pack) = pack {
        return amount(terms, &pack.quantity);
    }
    match latest {
        Some((Outcome::Approved, quantity)) => amount(terms, quantity),
        Some((Outcome::Declined | Outcome::Expired, _)) => Decimal::from(0).with_scale(2),
        _ => amount(terms, &terms.requested),
    }
}
