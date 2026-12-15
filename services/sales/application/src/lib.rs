//! Public workflows and the narrow capabilities needed to run each one.
mod commands;
pub mod integration;
pub mod queries;
use anyhow::Result;
pub use commands::{Command, Intent};
use messages::*;
use ports::{Envelope, Input, ResultBody};
use sales_domain::{Basket, Fact, Offer, Order, workflows::*};

pub struct Service<R>(pub R);
pub trait CatalogueWrite: Sync {
    fn edit_offer(
        &self,
        input: Input<'_>,
        product: &str,
        decide: impl FnOnce(Option<Offer>, &str) -> messages::Decision<Change<(String, Offer)>> + Send,
    ) -> impl Future<Output = ResultBody> + Send;
}
pub trait BasketWrite: Sync {
    fn update_basket(
        &self,
        input: Input<'_>,
        customer: &str,
        selected_product: Option<&str>,
        decide: impl FnOnce(
            Basket,
            &dyn OfferLookup,
            DecisionTime,
            &str,
        ) -> messages::Decision<Change<Checkout>>
        + Send,
    ) -> impl Future<Output = ResultBody> + Send;
}
pub struct OrderChange {
    pub order: Order,
    pub facts: Vec<Fact>,
    pub receipt: Option<Outcome>,
}
impl From<Change<Order>> for OrderChange {
    fn from(change: Change<Order>) -> Self {
        Self {
            order: change.next,
            facts: change.facts,
            receipt: None,
        }
    }
}
pub trait OrderWrite: Sync {
    fn update_order(
        &self,
        input: Input<'_>,
        id: &str,
        decide: impl FnOnce(Option<Order>, DecisionTime) -> Decision<Option<OrderChange>> + Send,
    ) -> impl Future<Output = ResultBody> + Send;
}

impl<R: CatalogueWrite + BasketWrite + OrderWrite> Service<R> {
    pub async fn execute(&self, actor: &str, cmd: Command, key: &str) -> ResultBody {
        let request = ports::Command {
            actor,
            key,
            data: cmd,
        };
        let input = request.input()?;
        match request.data.intent() {
            Intent::Catalogue(edit) => {
                let product = edit.product.clone();
                self.0
                    .edit_offer(input, &product, move |old, id| {
                        edit_offer(old, edit, id).map_err(integration::refusal)
                    })
                    .await
            }
            Intent::Basket(command) => {
                let selected = match &command {
                    BasketCommand::SetBasketQuantity { product, .. } => Some(product.clone()),
                    BasketCommand::RefreshTerms { .. } | BasketCommand::PlaceOrder { .. } => None,
                };
                self.0
                    .update_basket(
                        input,
                        actor,
                        selected.as_deref(),
                        move |basket, catalogue, now, id| {
                            change_basket(basket, catalogue, actor, command, now, id)
                                .map_err(integration::refusal)
                        },
                    )
                    .await
            }
            commands::Intent::Answer(cmd) => {
                let id = cmd.target.order.0.clone();
                self.0
                    .update_order(input, &id, move |order, now| answer(order, actor, cmd, now))
                    .await
            }
        }
    }
}
pub fn answer(
    order: Option<Order>,
    actor: &str,
    cmd: AnswerWeightProposal,
    now: DecisionTime,
) -> Decision<Option<OrderChange>> {
    let Answered {
        order,
        fact,
        outcome,
    } = answer_weight_proposal(order, actor, cmd, now)
        .map_err(|e| integration::refusal(e.into()))?;
    Ok(Some(OrderChange {
        order,
        facts: vec![fact],
        receipt: Some(outcome),
    }))
}
pub fn react(
    order: Option<Order>,
    cmd: PreparationCommand,
    now: DecisionTime,
) -> Decision<Option<OrderChange>> {
    let order = order.ok_or(Refusal::MissingOrder)?;
    Ok(Some(
        apply_preparation(order, cmd, now)
            .map_err(integration::refusal)?
            .into(),
    ))
}
impl<R: OrderWrite> Service<R> {
    pub async fn receive(&self, envelope: &Envelope) -> Result<()> {
        envelope.validate()?;
        let Some(command) = integration::translate(envelope.event.clone()) else {
            return Ok(());
        };
        let id = command.order_id().to_owned();
        self.0
            .update_order(
                Input::Message {
                    consumer: "sales",
                    envelope,
                },
                &id,
                move |order, now| react(order, command, now),
            )
            .await?
            .map_err(|e| anyhow::anyhow!("{e}"))?;
        Ok(())
    }
    pub async fn expire(&self, target: ProposalKey) -> Result<()> {
        let id = target.order.0.clone();
        self.0
            .update_order(Input::Clock, &id, move |order, now| {
                Ok(order.map(|o| expire_weight_proposal(o, target, now).into()))
            })
            .await?
            .map_err(|e| anyhow::anyhow!("{e}"))?;
        Ok(())
    }
}
impl<R: queries::Deadlines> Service<R> {
    pub async fn get_proposal(
        &self,
        query: queries::GetProposal<'_>,
    ) -> Result<Option<queries::ProposalView>> {
        self.0.get_proposal(query).await
    }
}
impl<R: OrderWrite + queries::Deadlines> Service<R> {
    pub async fn due(&self) -> Result<usize> {
        let targets = self.0.list_due_proposals(queries::ListDueProposals).await?;
        let count = targets.len();
        for target in targets {
            self.expire(target).await?
        }
        Ok(count)
    }
}
