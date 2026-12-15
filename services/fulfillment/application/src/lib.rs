//! Picker actions and incoming facts share one versioned preparation boundary.
mod commands;
pub mod integration;
pub mod queries;
use anyhow::Result;
pub use commands::Command;
use fulfillment_domain::{Task, workflows::*};
use messages::*;
use ports::{Envelope, Input, ResultBody};

pub struct Service<R>(pub R);
pub trait PreparationWrite: Sync {
    fn update_preparation(
        &self,
        input: Input<'_>,
        id: &str,
        decide: impl FnOnce(Option<Task>, DecisionTime) -> Decision<Change> + Send,
    ) -> impl Future<Output = ResultBody> + Send;
}
impl<R: PreparationWrite> Service<R> {
    pub async fn execute(&self, actor: &str, cmd: Command, key: &str) -> ResultBody {
        let request = ports::Command {
            actor,
            key,
            data: cmd,
        };
        let input = Input::User {
            actor: request.actor,
            key: request.key,
            body: request.data.canonical(),
        };
        let intent = PickerCommand::from(request.data);
        let id = intent.order.0.clone();
        self.0
            .update_preparation(input, &id, move |task, now| {
                prepare(task, actor, intent, now).map_err(integration::refusal)
            })
            .await
    }
    pub async fn receive(&self, envelope: &Envelope) -> Result<()> {
        envelope.validate()?;
        let Some((order, cmd)) = integration::translate(envelope.event.clone()) else {
            return Ok(());
        };
        let id = order.0.clone();
        self.0
            .update_preparation(
                Input::Message {
                    consumer: "fulfillment",
                    envelope,
                },
                &id,
                move |task, now| apply_sales(task, order, cmd, now).map_err(integration::refusal),
            )
            .await?
            .map_err(|e| anyhow::anyhow!("{e}"))?;
        Ok(())
    }
}
