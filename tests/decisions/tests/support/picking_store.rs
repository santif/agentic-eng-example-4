use fulfillment::{
    Command,
    integration::{publish, translate},
};
use fulfillment_domain::{Task, workflows::*};
use messages::*;

#[derive(Default)]
pub struct Fulfillment {
    pub tasks: Lines<Task>,
}
impl Fulfillment {
    pub fn command(&mut self, actor: &str, cmd: Command, time: i64) -> Decision<Vec<Event>> {
        let command = PickerCommand::from(cmd);
        let id = command.order.0.clone();
        let c = prepare(
            self.tasks.get(&id).cloned(),
            actor,
            command,
            DecisionTime(time),
        )
        .map_err(fulfillment::integration::refusal)?;
        self.tasks.insert(id, c.next);
        Ok(c.facts.into_iter().map(publish).collect())
    }
    pub fn react(&mut self, event: Event, time: i64) -> Decision<Vec<Event>> {
        let Some((id, cmd)) = translate(event) else {
            return Ok(vec![]);
        };
        let c = apply_sales(
            self.tasks.get(&id.0).cloned(),
            id.clone(),
            cmd,
            DecisionTime(time),
        )
        .map_err(fulfillment::integration::refusal)?;
        self.tasks.insert(id.0, c.next);
        Ok(c.facts.into_iter().map(publish).collect())
    }
}
