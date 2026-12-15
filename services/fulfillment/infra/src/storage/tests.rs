use super::*;
use fulfillment_domain::workflows::*;
use messages::{DecisionTime, OrderId, Terms, Unit};

#[tokio::test]
#[ignore = "requires a disposable PostgreSQL database"]
async fn correction_keeps_the_previous_pack_across_reloads() -> Result<()> {
    let db = sqlx::PgPool::connect(&std::env::var("FULFILLMENT_DB")?).await?;
    let mut tx = db.begin().await?;
    let id: String = sqlx::query_scalar("SELECT gen_random_uuid()::text")
        .fetch_one(&mut *tx)
        .await?;
    let line = LineId("grapes".into());
    let terms = Terms {
        name: "Grapes".into(),
        price: "4.50".parse()?,
        unit: Unit::Kg,
        requested: 750.into(),
        advance: false,
    };
    let mut task = start_preparation(Lines::from([(line.0.clone(), terms)]), DecisionTime(1));
    let order = OrderId(id.clone());
    let pick = |task: Task, action| {
        let command = PickerCommand {
            order: order.clone(),
            version: task.version,
            action,
        };
        prepare(Some(task), "picker", command, DecisionTime(2))
            .unwrap()
            .next
    };
    task = pick(task, Action::ClaimPreparation);
    task = pick(
        task,
        Action::RecordPack {
            line: line.clone(),
            quantity: 740.into(),
        },
    );
    task = pick(task, Action::SubmitPreparation);
    save_preparation(&mut tx, &id, &task).await?;
    let original = task.items["grapes"].packed().unwrap().clone();
    let reopen = SalesCommand::ReopenLine {
        revision: task.revision,
        line: line.clone(),
    };
    let correction = apply_sales(
        lock_preparation(&mut tx, &id).await?,
        order.clone(),
        reopen,
        DecisionTime(3),
    )
    .unwrap()
    .next;
    save_preparation(&mut tx, &id, &correction).await?;
    let reloaded = lock_preparation(&mut tx, &id).await?.unwrap();
    assert_eq!(reloaded.phase, Phase::Correction(line.clone()));
    assert_eq!(reloaded.items["grapes"].state, PackState::Available);
    let replacement = pick(
        reloaded,
        Action::RecordPack {
            line,
            quantity: 750.into(),
        },
    );
    save_preparation(&mut tx, &id, &replacement).await?;
    let actual = lock_preparation(&mut tx, &id).await?.unwrap();
    let item = &actual.items["grapes"];
    assert_eq!(item.replaced, [original]);
    assert_eq!(item.packed().unwrap().quantity, 750);
    assert_eq!(item.packed().unwrap().version, 2);
    assert_eq!(actual.phase, Phase::Open);
    tx.rollback().await?;
    Ok(())
}
