mod answer;
mod basket;
mod catalogue;
mod preparation;
use super::*;
pub use answer::*;
pub use basket::*;
pub use catalogue::*;
pub use preparation::*;

/// Returned state is installed only on success. The local facts drive the outbox adapter.
#[derive(Debug)]
pub struct Change<T> {
    pub next: T,
    pub facts: Vec<Fact>,
}
