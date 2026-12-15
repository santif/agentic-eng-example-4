//! Preparation state and local decisions. The adapters own their wire formats.
use shop_kernel::*;
pub type Decision<T> = Result<T, Problem>;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    AlreadyClaimed,
    InvalidQuantity,
    LineSettled,
    MissingLine,
    MissingOrder,
    NotAssigned,
    NotFound,
    NotWaiting,
    ReasonRequired,
    StaleTask,
    TooLight,
    TooMany,
    Unfinished,
    Waiting,
    WrongPack,
}

mod events;
pub use events::Fact;
pub mod workflows;
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Phase {
    Open,
    Correction(LineId),
    Submitted,
    Done,
}
#[derive(Clone, Debug)]
pub struct Task {
    pub created: i64,
    pub picker: Option<String>,
    pub version: u64,
    pub touched: i64,
    pub paused: Option<i64>,
    pub items: Lines<Item>,
    pub revision: u64,
    pub phase: Phase,
}
#[derive(Clone, Debug)]
pub struct Item {
    pub terms: Terms,
    pub version: u64,
    pub state: PackState,
    pub replaced: Vec<Packed>,
}
#[derive(Clone, Debug, PartialEq)]
pub enum PackState {
    Available,
    AwaitingAnswer(Weight),
    Withdrawing(Weight),
    Approved(Weight),
    Settled(Packed),
}
impl Item {
    pub fn packed(&self) -> Option<&Packed> {
        if let PackState::Settled(p) = &self.state {
            Some(p)
        } else {
            None
        }
    }
    pub fn waiting(&self) -> bool {
        matches!(
            self.state,
            PackState::AwaitingAnswer(_) | PackState::Withdrawing(_)
        )
    }
}
pub fn needs_consent(t: &Terms, q: &Decimal) -> Decision<bool> {
    if q < &Decimal::from(0) || q.normalized().fractional_digit_count() > 0 {
        return Err(Problem::InvalidQuantity);
    }
    if q == &Decimal::from(0) {
        return Ok(false);
    }
    if t.unit == Unit::Each {
        return if q <= &t.requested {
            Ok(false)
        } else {
            Err(Problem::TooMany)
        };
    }
    if q * 100 < &t.requested * 90 {
        return Err(Problem::TooLight);
    }
    Ok(q * 100 > &t.requested * (if t.advance { 105 } else { 100 }))
}
pub fn takeover_due(assigned: bool, paused: bool, touched: i64, now: i64) -> bool {
    assigned && !paused && now - touched >= 900_000
}
impl Task {
    pub fn eligible(&self, now: i64) -> bool {
        takeover_due(
            self.picker.is_some(),
            self.paused.is_some(),
            self.touched,
            now,
        )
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
}
