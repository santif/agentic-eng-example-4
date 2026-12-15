use fulfillment_domain::workflows::{Action, PickerCommand};
use messages::*;
use serde::{Deserialize, Serialize};

/// Browser DTO. Each variant lists exactly the fields that action accepts.
#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum Command {
    Claim {
        #[serde(deserialize_with = "identifier")]
        order: String,
        version: u64,
    },
    Takeover {
        #[serde(deserialize_with = "identifier")]
        order: String,
        version: u64,
    },
    Release {
        #[serde(deserialize_with = "identifier")]
        order: String,
        version: u64,
    },
    Withdraw {
        #[serde(deserialize_with = "identifier")]
        order: String,
        version: u64,
        #[serde(deserialize_with = "identifier")]
        line: String,
    },
    Submit {
        #[serde(deserialize_with = "identifier")]
        order: String,
        version: u64,
    },
    Measure {
        #[serde(deserialize_with = "identifier")]
        order: String,
        version: u64,
        #[serde(deserialize_with = "identifier")]
        line: String,
        #[serde(deserialize_with = "quantity")]
        quantity: Decimal,
        #[serde(default)]
        reason: String,
    },
}
impl Command {
    /// Preserve key replay for forms stored by the first release.
    pub fn canonical(&self) -> serde_json::Value {
        let mut value = serde_json::to_value(self).expect("serializable form");
        for (name, v) in [("line", ""), ("quantity", "0"), ("reason", "")] {
            if value.get(name).is_none() {
                value[name] = v.into()
            }
        }
        value
    }
}
impl From<Command> for PickerCommand {
    fn from(command: Command) -> Self {
        use Action::*;
        let (order, version, action) = match command {
            Command::Claim { order, version } => (order, version, ClaimPreparation),
            Command::Takeover { order, version } => (order, version, TakeOverPreparation),
            Command::Release { order, version } => (order, version, ReleasePreparation),
            Command::Submit { order, version } => (order, version, SubmitPreparation),
            Command::Withdraw {
                order,
                version,
                line,
            } => (order, version, WithdrawPack { line: LineId(line) }),
            Command::Measure {
                order,
                version,
                line,
                quantity,
                reason,
            } => {
                let line = LineId(line);
                let action = if quantity == 0 {
                    OmitLine { line, reason }
                } else {
                    RecordPack { line, quantity }
                };
                (order, version, action)
            }
        };
        Self {
            order: OrderId(order),
            version,
            action,
        }
    }
}
