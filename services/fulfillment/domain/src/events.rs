//! Facts returned by successful decisions. Publication belongs to the adapter.
use shop_kernel::*;
#[derive(Debug, Clone)]
pub enum Fact {
    AssignmentChanged {
        order: String,
    },
    ExcessWeightMeasured {
        order: String,
        line: String,
        version: u64,
        quantity: Decimal,
    },
    WithdrawalRequested {
        order: String,
        line: String,
        version: u64,
    },
    LineChanged {
        order: String,
        line: String,
        packed: Packed,
    },
    PickingSubmitted {
        order: String,
        revision: u64,
        lines: Lines<Packed>,
    },
}
