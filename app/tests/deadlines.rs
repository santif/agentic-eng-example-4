//! Pin only the domain's decision instant inside the normal transaction. No HTTP clock override.
use fulfillment::{Action, Command};
use messages::{Event, Outcome};
use ports::{Input, Repository, Transition};
use std::time::Duration;
use uuid::Uuid;

fn key() -> String {
    Uuid::new_v4().to_string()
}

#[tokio::test]
#[ignore = "uses both disposable stores, real relays and subscribers"]
async fn serialized_deadline_matrix() -> anyhow::Result<()> {
    let sales = sales::Service(sales_infra::Postgres::open(&std::env::var("SALES_DB")?).await?);
    let picking = fulfillment::Service(
        fulfillment_infra::Postgres::open(&std::env::var("FULFILLMENT_DB")?).await?,
    );
    for (delta, withdrawal) in [(-1, false), (0, false), (1, false), (0, true)] {
        let actor = key();
        sales
            .execute(
                &actor,
                sales::Command::Set {
                    product: "grapes".into(),
                    quantity: 750.into(),
                    version: 0,
                },
                &key(),
            )
            .await?
            .unwrap();
        let order = sales
            .execute(
                &actor,
                sales::Command::Place {
                    advance: false,
                    version: 1,
                },
                &key(),
            )
            .await?
            .unwrap()["id"]
            .as_str()
            .unwrap()
            .to_owned();
        let command = |action, version, quantity: i64| Command {
            action,
            version,
            order: order.clone(),
            line: "grapes".into(),
            quantity: quantity.into(),
            reason: String::new(),
        };
        for _ in 0..150 {
            if picking.0.read().await?.1.tasks.contains_key(&order) {
                break;
            }
            tokio::time::sleep(Duration::from_millis(80)).await;
        }
        picking
            .execute(&actor, command(Action::Claim, 0, 0), &key())
            .await?
            .unwrap();
        picking
            .execute(&actor, command(Action::Measure, 1, 810), &key())
            .await?
            .unwrap();
        for _ in 0..150 {
            if sales.proposal(&order, "grapes", 1).await?.is_some() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(80)).await;
        }
        let deadline = sales.proposal(&order, "grapes", 1).await?.unwrap().deadline;
        sales
            .0
            .change(Input::Clock, |state, _, _| {
                let changes = if withdrawal {
                    state.react(
                        Event::WithdrawalRequested {
                            order: order.clone(),
                            line: "grapes".into(),
                            version: 1,
                        },
                        deadline + delta,
                    )
                } else {
                    state.command(
                        &actor,
                        sales::Command::Answer {
                            order: order.clone(),
                            line: "grapes".into(),
                            version: 1,
                            approve: true,
                        },
                        deadline + delta,
                        "test",
                    )
                };
                Transition::new(changes)
            })
            .await?
            .unwrap();
        let expected = if delta < 0 {
            Outcome::Approved
        } else {
            Outcome::Expired
        };
        assert_eq!(
            sales.proposal(&order, "grapes", 1).await?.unwrap().outcome,
            Some(expected)
        );
        sales.expire(&order, "grapes", 1).await?;
        for _ in 0..150 {
            if picking.0.read().await?.1.tasks[&order].version == 3 {
                break;
            }
            tokio::time::sleep(Duration::from_millis(80)).await;
        }
        let mut version = 3;
        if delta < 0 {
            picking
                .execute(&actor, command(Action::Measure, version, 810), &key())
                .await?
                .unwrap();
            version += 1;
        } else {
            assert_eq!(
                picking.0.read().await?.1.tasks[&order].items["grapes"]
                    .packed
                    .as_ref()
                    .unwrap()
                    .reason,
                "Expired"
            );
        }
        picking
            .execute(&actor, command(Action::Submit, version, 0), &key())
            .await?
            .unwrap();
        for _ in 0..150 {
            if picking.0.read().await?.1.tasks[&order].done {
                break;
            }
            tokio::time::sleep(Duration::from_millis(80)).await;
        }
        assert!(picking.0.read().await?.1.tasks[&order].done);
        let state = sales.0.read().await?.1;
        assert_eq!(
            format!("{:.2}", state.orders[&order].total.as_ref().unwrap()),
            if delta < 0 { "3.65" } else { "0.00" }
        );
        println!("offset_ms={delta} withdrawal={withdrawal} result={expected:?}");
    }
    Ok(())
}
