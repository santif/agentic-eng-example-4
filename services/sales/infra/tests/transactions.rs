//! Use the installed schema and the same role and adapters as the web and worker processes.
use anyhow::Result;
use messages::Refusal;
use ports::Input;
use sales::{Command, OrderWrite, Service};
use sales_infra::Postgres;
use sqlx::PgPool;
use std::time::Duration;
use tokio::time::timeout;

async fn stores() -> Result<(PgPool, Service<Postgres>)> {
    let url = std::env::var("SALES_DB")?;
    Ok((
        PgPool::connect(&url).await?,
        Service(Postgres::open(&url).await?),
    ))
}

#[tokio::test]
#[ignore = "requires a disposable PostgreSQL database"]
async fn simultaneous_retries_change_one_basket_and_publish_once() -> Result<()> {
    let (db, service) = stores().await?;
    let customer: String = sqlx::query_scalar("SELECT gen_random_uuid()::text")
        .fetch_one(&db)
        .await?;
    let set = |q| {
        service.execute(
            &customer,
            Command::Set {
                product: "grapes".into(),
                quantity: messages::Decimal::from(q),
                version: 0,
            },
            "one",
        )
    };
    let (left, right) = tokio::join!(set(450), set(450));
    let receipt = left?.unwrap();
    let replay = right?.unwrap();
    assert_eq!((receipt.id, receipt.at), (replay.id, replay.at));
    assert_eq!(set(451).await?.unwrap_err(), Refusal::KeyReused);
    let rows: (i64, i64, i64) = sqlx::query_as(
        "SELECT (SELECT version FROM baskets WHERE customer=$1),
                (SELECT count(*) FROM commands WHERE actor=$1),
                (SELECT count(*) FROM outbox WHERE envelope->>'correlation'=$2)",
    )
    .bind(&customer)
    .bind(receipt.id.to_string())
    .fetch_one(&db)
    .await?;
    assert_eq!(rows, (1, 1, 1));
    Ok(())
}

#[tokio::test]
#[ignore = "requires a disposable PostgreSQL database"]
async fn locking_one_order_allows_another_order_to_progress() -> Result<()> {
    let (db, service) = stores().await?;
    let ids: Vec<String> = sqlx::query_scalar(
        "INSERT INTO orders(order_id,customer,placed_at,stage,revision)
        SELECT gen_random_uuid()::text, gen_random_uuid()::text,0,'preparing',0
        FROM generate_series(1,2) RETURNING order_id",
    )
    .fetch_all(&db)
    .await?;
    let mut held = db.begin().await?;
    sqlx::query("SELECT FROM orders WHERE order_id=$1 FOR UPDATE")
        .bind(&ids[0])
        .fetch_one(&mut *held)
        .await?;
    let decide = |i: usize| {
        service.0.update_order(Input::Clock, &ids[i], |order, _| {
            assert!(order.is_some());
            Ok(None)
        })
    };
    let blocked = decide(0);
    tokio::pin!(blocked);
    assert!(
        timeout(Duration::from_millis(250), &mut blocked)
            .await
            .is_err()
    );
    timeout(Duration::from_secs(2), decide(1)).await??.unwrap();
    held.rollback().await?;
    timeout(Duration::from_secs(2), blocked).await??.unwrap();
    sqlx::query("DELETE FROM orders WHERE order_id=ANY($1)")
        .bind(&ids)
        .execute(&db)
        .await?;
    Ok(())
}

#[tokio::test]
#[ignore = "requires a disposable PostgreSQL database"]
async fn failed_receipt_rolls_back_business_rows_and_publication() -> Result<()> {
    let (db, _) = stores().await?;
    let store = support::Store::open("sales", &std::env::var("SALES_DB")?).await?;
    let customer: String = sqlx::query_scalar("SELECT gen_random_uuid()::text")
        .fetch_one(&db)
        .await?;
    let request = ports::Command {
        actor: &customer,
        key: "rollback",
        data: Command::Set {
            product: "grapes".into(),
            quantity: 450.into(),
            version: 0,
        },
    };
    let support::Admission::Write(mut write) = store.begin(request.input()?).await? else {
        panic!("Expected a new command")
    };
    sqlx::query("INSERT INTO baskets VALUES ($1,1)")
        .bind(&customer)
        .execute(write.db())
        .await?;
    let id = write.id;
    // Only answer commands can produce this outcome. The receipt constraint must reject it.
    let error = write
        .commit(
            1,
            vec![messages::Event::BasketChanged {
                customer: customer.clone(),
            }],
            Some(messages::Outcome::Approved),
        )
        .await
        .unwrap_err();
    assert_eq!(
        error
            .downcast_ref::<sqlx::Error>()
            .and_then(sqlx::Error::as_database_error)
            .and_then(|e| e.code())
            .as_deref(),
        Some("23514")
    );
    let empty: bool = sqlx::query_scalar(
        "SELECT NOT EXISTS(SELECT FROM baskets WHERE customer=$1)
        AND NOT EXISTS(SELECT FROM commands WHERE actor=$1)
        AND NOT EXISTS(SELECT FROM outbox WHERE envelope->>'correlation'=$2)",
    )
    .bind(&customer)
    .bind(id.to_string())
    .fetch_one(&db)
    .await?;
    assert!(empty);
    Ok(())
}

#[tokio::test]
#[ignore = "requires a disposable PostgreSQL database"]
async fn early_withdrawal_survives_reload_without_becoming_a_customer_offer() -> Result<()> {
    use sales::queries::{ListMyOrders, ShopReads};
    use sales_domain::ProposalState;
    let (db, service) = stores().await?;
    let mut tx = db.begin().await?;
    let id:String=sqlx::query_scalar("INSERT INTO orders(order_id,customer,placed_at,stage,revision)
        SELECT id,id,1,'preparing',0 FROM (SELECT gen_random_uuid()::text AS id) o RETURNING order_id")
        .fetch_one(&mut *tx).await?;
    sqlx::query(
        "INSERT INTO order_lines(order_id,product,unit,price,name,requested,advance)
        VALUES ($1,'grapes','kg',4.50,'Grapes',750,false)",
    )
    .bind(&id)
    .execute(&mut *tx)
    .await?;
    sqlx::query("INSERT INTO proposals(order_id,product,version,outcome) VALUES ($1,'grapes',1,'Withdrawn')")
        .bind(&id).execute(&mut *tx).await?;
    tx.commit().await?;
    service
        .0
        .update_order(Input::Clock, &id, |order, _| {
            assert!(matches!(
                order.unwrap().proposals["grapes:1"].state,
                ProposalState::WithdrawnBeforeOpening
            ));
            Ok(None)
        })
        .await?
        .unwrap();
    let orders = service
        .list_my_orders(ListMyOrders { customer: &id })
        .await?;
    assert_eq!(orders.len(), 1);
    assert_eq!(orders[0].estimate, "3.38");
    assert!(orders[0].history.is_empty() && orders[0].items[0].proposal.is_none());
    let mut tx = db.begin().await?;
    for statement in [
        "DELETE FROM proposals WHERE order_id=$1",
        "DELETE FROM order_lines WHERE order_id=$1",
        "DELETE FROM orders WHERE order_id=$1",
    ] {
        sqlx::query(statement).bind(&id).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    Ok(())
}
