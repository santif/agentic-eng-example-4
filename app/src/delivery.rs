//! One independent durable JetStream consumer per business reaction or live feed.
use crate::{env, identity, jobs, services};
use anyhow::{Result, anyhow};
use async_nats::jetstream::{self, AckKind, consumer::pull};
use futures_util::StreamExt;
use laravel::{broadcast, console::command};
use serde_json::json;
use std::time::Duration;
use support::Envelope;
use support::delivery::Delivery;
use tokio::time::sleep;
use uuid::Uuid;

async fn relay(js: &jetstream::Context, pool: Delivery<'_>) -> Result<()> {
    loop {
        if let Some((lease, e)) = pool.claim().await? {
            let mut headers = async_nats::HeaderMap::new();
            headers.insert("Nats-Msg-Id", e.id.to_string().as_str());
            js.publish_with_headers(
                format!("shop.{}", e.source),
                headers,
                serde_json::to_vec(&e)?.into(),
            )
            .await?
            .await?;
            if cfg!(debug_assertions)
                && std::env::var("STOP_AFTER_PUBLISH").as_deref() == Ok(&e.id.to_string())
            {
                std::process::exit(75)
            }
            pool.confirm(lease, e.id).await?;
        } else {
            sleep(Duration::from_millis(50)).await
        }
    }
}
fn audience(event: &messages::Event) -> (&'static str, Option<&str>) {
    use messages::Event::*;
    match event {
        OfferChanged { .. } => ("catalogue", None),
        OrderPlaced { customer, .. }
        | WeightProposalResolved { customer, .. }
        | OrderReadyForPickup { customer, .. }
        | OrderUnfulfilled { customer, .. } => ("both", Some(customer)),
        ProgressChanged { customer, .. }
        | WeightProposalOpened { customer, .. }
        | BasketChanged { customer } => ("customer", Some(customer)),
        _ => ("picker", None),
    }
}

async fn publish(e: &Envelope) -> Result<()> {
    let (group, customer) = audience(&e.event);
    for handle in identity::handles().await? {
        let Some(u) = identity::active(&handle).await? else {
            continue;
        };
        let allowed = match group {
            "catalogue" => u.has("merchant") || u.has("customer"),
            "both" | "picker" if u.has("picker") => true,
            _ => u.has("customer") && customer == Some(u.sub.as_str()),
        };
        if allowed
            && let Some(revision) = identity::next_hint(&handle, &e.source, e.revision).await?
        {
            broadcast::presence(format!("session.{handle}"))
                .send_now("refresh", json!({"source":e.source,"revision":revision}))
                .await
                .map_err(|e| anyhow!("{e}"))?;
        }
    }
    Ok(())
}

async fn apply(consumer: &str, e: &Envelope) -> Result<()> {
    e.validate()?;
    let s = services().await?;
    match consumer {
        "sales" if e.source == "fulfillment" => s.sales.receive(e).await?,
        "fulfillment" if e.source == "sales" => s.fulfillment.receive(e).await?,
        "live" => publish(e).await?,
        "observe" if env("PILOT") == "on" => {
            jobs::observe(&e.event).await.map_err(|e| anyhow!("{e}"))?
        }
        _ => anyhow::bail!("Unknown subscription"),
    }
    Ok(())
}
async fn failures(consumer: &str) -> Result<Delivery<'static>> {
    let s = services().await?;
    Ok(if consumer == "fulfillment" {
        s.fulfillment.0.delivery()
    } else {
        s.sales.0.delivery()
    })
}
async fn subscribe(stream: &jetstream::stream::Stream, name: &str, subject: &str) -> Result<()> {
    if name == "observe" && env("PILOT") != "on" {
        return std::future::pending().await;
    }
    let consumer = stream
        .get_or_create_consumer(
            name,
            pull::Config {
                durable_name: Some(name.into()),
                filter_subject: subject.into(),
                ack_wait: Duration::from_secs(8),
                max_ack_pending: 32,
                ..Default::default()
            },
        )
        .await?;
    let mut messages = consumer.messages().await?;
    while let Some(next) = messages.next().await {
        let msg = next?;
        let info = msg.info().map_err(|e| anyhow!("{e}"))?;
        let parsed = serde_json::from_slice::<Envelope>(&msg.payload);
        let e = match parsed {
            Ok(e) if msg.subject.as_str() == format!("shop.{}", e.source) => e,
            _ => {
                // Persist before acknowledging. Keep untrusted bytes out of operator logs.
                let sequence = i64::try_from(info.stream_sequence)?;
                failures(name)
                    .await?
                    .reject(name, sequence, msg.subject.as_str(), &msg.payload[..])
                    .await?;
                eprintln!("subscription={name} sequence={sequence} status=rejected");
                msg.ack().await.map_err(|e| anyhow!("{e}"))?;
                continue;
            }
        };
        if info.delivered > 1 {
            eprintln!(
                "{}",
                json!({"subscription":name,"event":e.id,"attempt":info.delivered,"correlation":e.correlation})
            );
        }
        if let Err(error) = apply(name, &e).await {
            eprintln!(
                "subscription={name} event={} correlation={} error={error}",
                e.id, e.correlation
            );
            if info.delivered < 5 {
                msg.ack_with(AckKind::Nak(Some(Duration::from_secs(1))))
                    .await
                    .map_err(|e| anyhow!("{e}"))?;
                continue;
            }
            failures(name).await?.fail(name, &e).await?;
        } else if cfg!(debug_assertions)
            && name == "fulfillment"
            && std::env::var("STOP_BEFORE_ACK").as_deref() == Ok(&e.id.to_string())
        {
            std::process::exit(76)
        }
        msg.ack().await.map_err(|e| anyhow!("{e}"))?;
    }
    anyhow::bail!("Subscription ended")
}
async fn jet() -> Result<jetstream::Context> {
    Ok(jetstream::new(
        async_nats::ConnectOptions::with_user_and_password("shop".into(), env("BROKER_SECRET"))
            .connect(env("NATS_URL"))
            .await?,
    ))
}
async fn supervise<F: Future<Output = Result<()>>>(activity: &str, start: impl Fn() -> F) {
    loop {
        if let Err(error) = start().await {
            eprintln!("activity={activity} status=restarting error={error}");
        }
        sleep(Duration::from_secs(1)).await;
    }
}

async fn run() -> Result<()> {
    let s = services().await?;
    let js = jet().await?;
    let stream = js
        .get_or_create_stream(jetstream::stream::Config {
            name: "SHOP".into(),
            subjects: vec!["shop.*".into()],
            ..Default::default()
        })
        .await?;
    // A fault run isolates the relay so it cannot consume its own test message.
    if cfg!(debug_assertions) && std::env::var_os("STOP_AFTER_PUBLISH").is_some() {
        return relay(&js, s.sales.0.delivery()).await;
    }
    tokio::join!(
        supervise("sales-relay", || relay(&js, s.sales.0.delivery())),
        supervise("fulfillment-relay", || relay(
            &js,
            s.fulfillment.0.delivery()
        )),
        supervise("sales", || subscribe(&stream, "sales", "shop.fulfillment")),
        supervise("fulfillment", || subscribe(
            &stream,
            "fulfillment",
            "shop.sales"
        )),
        supervise("live", || subscribe(&stream, "live", "shop.*")),
        supervise("observe", || subscribe(&stream, "observe", "shop.sales"))
    );
    Ok(())
}
#[command("delivery:work", long_running)]
async fn work() -> laravel::Result<()> {
    loop {
        if let Err(e) = run().await {
            eprintln!("Restarting integration worker after {e}")
        }
        sleep(Duration::from_secs(1)).await;
    }
}
#[command("delivery:inspect")]
async fn inspect() -> laravel::Result<()> {
    let s = services().await?;
    for (name, pool) in [
        ("sales", s.sales.0.delivery()),
        ("fulfillment", s.fulfillment.0.delivery()),
    ] {
        println!("{name} {}", pool.inspect().await?);
    }
    println!("oldest_overdue_ms={}", s.sales.0.overdue_ms().await?);
    let stream = jet().await?.get_stream("SHOP").await?;
    for name in ["sales", "fulfillment", "live", "observe"] {
        if let Ok(mut c) = stream.get_consumer::<pull::Config>(name).await {
            let i = c.info().await?;
            println!(
                "{name} pending={} unacked={} redelivered={}",
                i.num_pending, i.num_ack_pending, i.num_redelivered
            )
        }
    }
    Ok(())
}
#[command("delivery:retry")]
async fn retry(consumer: String, event: String) -> laravel::Result<()> {
    replay(consumer, event).await?;
    Ok(())
}
async fn replay(consumer: String, event: String) -> Result<()> {
    anyhow::ensure!(
        matches!(
            consumer.as_str(),
            "live" | "observe" | "fulfillment" | "sales"
        ),
        "Unknown subscription"
    );
    let pool = failures(&consumer).await?;
    let sequence = event
        .strip_prefix("sequence-")
        .map(str::parse::<i64>)
        .transpose()?;
    let e = match sequence {
        Some(seq) => pool.rejected(&consumer, seq).await?,
        None => pool.failed(&consumer, Uuid::parse_str(&event)?).await?,
    };
    apply(&consumer, &e).await?;
    pool.record_retry(
        &consumer,
        e.id,
        sequence,
        &std::env::var("USER").unwrap_or_else(|_| "local".into()),
    )
    .await
}
