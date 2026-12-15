use messages::*;
use serde::{Deserialize, Serialize};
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
        #[serde(deserialize_with = "identifier")]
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
        #[serde(deserialize_with = "identifier")]
        order: String,
        #[serde(deserialize_with = "identifier")]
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

use sales_domain::workflows::*;
pub enum Intent {
    Catalogue(EditOffer),
    Basket(BasketCommand),
    Answer(AnswerWeightProposal),
}
impl Command {
    pub fn intent(self) -> Intent {
        match self {
            Self::Offer {
                product,
                name,
                unit,
                price,
                published,
                version,
            } => Intent::Catalogue(EditOffer {
                product,
                name,
                unit,
                price,
                published,
                version,
            }),
            Self::Set {
                product,
                quantity,
                version,
            } => Intent::Basket(BasketCommand::SetBasketQuantity {
                product,
                quantity,
                version,
            }),
            Self::Refresh { version } => Intent::Basket(BasketCommand::RefreshTerms { version }),
            Self::Place { version, advance } => {
                Intent::Basket(BasketCommand::PlaceOrder { version, advance })
            }
            Self::Answer {
                order,
                line,
                version,
                approve,
            } => Intent::Answer(AnswerWeightProposal {
                target: ProposalKey::new(order, line, version),
                decision: if approve {
                    CustomerDecision::Approve
                } else {
                    CustomerDecision::Decline
                },
            }),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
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
