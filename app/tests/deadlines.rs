//! Pin only the domain's decision instant inside the normal transaction. No HTTP clock override.
use fulfillment::{
    Command,
    queries::{ListPreparations, QueueRead},
};
use messages::DecisionTime;
use messages::{Event, Outcome};
use ports::Input;
use sales::{
    OrderWrite,
    queries::{GetProposal, GetShop, ProposalKey, ShopReads},
};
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
            .unwrap()
            .id
            .to_string();
        let command = |version, quantity: i64| Command::Measure {
            order: order.clone(),
            version,
            line: "grapes".into(),
            quantity: quantity.into(),
            reason: String::new(),
        };
        let status = || async {
            Ok::<_, anyhow::Error>(
                picking
                    .0
                    .list_preparations(ListPreparations {
                        picker: &actor,
                        now: DecisionTime(0),
                    })
                    .await?
                    .tasks
                    .into_iter()
                    .find(|t| t.id == order),
            )
        };
        for _ in 0..150 {
            if status().await?.is_some() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(80)).await;
        }
        picking
            .execute(
                &actor,
                Command::Claim {
                    order: order.clone(),
                    version: 0,
                },
                &key(),
            )
            .await?
            .unwrap();
        picking
            .execute(&actor, command(1, 810), &key())
            .await?
            .unwrap();
        let target = ProposalKey::new(order.clone(), "grapes".into(), 1);
        for _ in 0..150 {
            if sales
                .get_proposal(GetProposal { target: &target })
                .await?
                .is_some()
            {
                break;
            }
            tokio::time::sleep(Duration::from_millis(80)).await;
        }
        let deadline = sales
            .get_proposal(GetProposal { target: &target })
            .await?
            .unwrap()
            .deadline;
        sales
            .0
            .update_order(Input::Clock, &order, |state, _| {
                let now = DecisionTime(deadline + delta);
                if withdrawal {
                    sales::react(
                        state,
                        sales::integration::translate(Event::WithdrawalRequested {
                            order: order.clone(),
                            line: "grapes".into(),
                            version: 1,
                        })
                        .unwrap(),
                        now,
                    )
                } else {
                    let sales::Intent::Answer(cmd) = sales::Command::Answer {
                        order: order.clone(),
                        line: "grapes".into(),
                        version: 1,
                        approve: true,
                    }
                    .intent() else {
                        unreachable!()
                    };
                    sales::answer(state, &actor, cmd, now)
                }
            })
            .await?
            .unwrap();
        let expected = if delta < 0 {
            Outcome::Approved
        } else {
            Outcome::Expired
        };
        assert_eq!(
            sales
                .get_proposal(GetProposal { target: &target })
                .await?
                .unwrap()
                .outcome,
            Some(expected)
        );
        sales.expire(target).await?;
        for _ in 0..150 {
            if status().await?.unwrap().version == 3 {
                break;
            }
            tokio::time::sleep(Duration::from_millis(80)).await;
        }
        let mut version = 3;
        if delta < 0 {
            picking
                .execute(&actor, command(version, 810), &key())
                .await?
                .unwrap();
            version += 1;
        } else {
            assert_eq!(
                status().await?.unwrap().work.unwrap().items["grapes"]
                    .packed
                    .as_ref()
                    .unwrap()
                    .reason,
                "Expired"
            );
        }
        picking
            .execute(
                &actor,
                Command::Submit {
                    order: order.clone(),
                    version,
                },
                &key(),
            )
            .await?
            .unwrap();
        for _ in 0..150 {
            if status().await?.is_none() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(80)).await;
        }
        assert!(status().await?.is_none());
        let state = sales.get_shop(GetShop { customer: &actor }).await?;
        assert_eq!(
            state
                .orders
                .iter()
                .find(|o| o.id == order)
                .unwrap()
                .total
                .as_deref()
                .unwrap(),
            if delta < 0 { "3.65" } else { "0.00" }
        );
        println!("offset_ms={delta} withdrawal={withdrawal} result={expected:?}");
    }
    Ok(())
}
