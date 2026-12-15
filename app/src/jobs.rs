use crate::{sales_service, services};
use sales::queries::{GetProposal, ProposalKey};
async fn observations() -> anyhow::Result<&'static support::observation::Observations> {
    static REGISTRY: tokio::sync::OnceCell<support::observation::Observations> =
        tokio::sync::OnceCell::const_new();
    REGISTRY
        .get_or_try_init(|| async {
            support::observation::Observations::connect(&env("DATABASE_URL")).await
        })
        .await
}
mod queue_schema {
    laravel::queue::tables!();
}
mod workflow_schema {
    laravel::workflow::tables!();
}
#[laravel::console::command("shop:prepare")]
async fn prepare() -> laravel::Result<()> {
    let s = services().await?;
    s.sales.0.migrate().await?;
    s.fulfillment.0.migrate().await?;
    let connection = laravel::db::default_connection()?;
    if !connection.schema().has_table("jobs").await? {
        connection.transaction(queue_schema::migrate).await?;
    }
    if !connection.schema().has_table("workflow_runs").await? {
        connection.transaction(workflow_schema::migrate).await?;
    }
    observations().await?.migrate().await?;
    Ok(())
}

use crate::{env, identity, now};
use laravel::{
    console::command,
    queue::{Queueable, job},
    schedule::{self, Schedule},
    time::ToSpan,
    workflow::{Run, workflow},
};
use messages::Event;

#[derive(Queueable)]
pub struct ReconcileLiveSessions {
    pub handle: String,
}
#[job(tries=3,backoff=[2.seconds(),5.seconds()],timeout=12.seconds())]
impl ReconcileLiveSessions {
    async fn handle(self) -> laravel::Result<()> {
        identity::refresh(&self.handle).await?;
        Ok(())
    }
}

async fn sweep() -> laravel::Result<()> {
    sales_service().await?.due().await?;
    Ok(())
}
#[command("sales:expire-proposals")]
async fn expire() -> laravel::Result<()> {
    let mut total = 0;
    loop {
        let count = sales_service().await?.due().await?;
        total += count;
        if count < 64 {
            break;
        }
    }
    println!("checked_due={total}");
    Ok(())
}
async fn dispatch_check(handle: String, checked: i64, at: i64) -> laravel::Result<()> {
    if (identity::CHECK_INTERVAL_MS..identity::FRESHNESS_MS).contains(&(at - checked)) {
        ReconcileLiveSessions { handle }.dispatch().await?;
    }
    Ok(())
}
async fn reconcile() -> laravel::Result<()> {
    for handle in identity::handles().await? {
        if env("RECONCILE") == "queued" {
            // Schedule only checks that are due. Once access is stale an outage
            // must not generate a stream of jobs for the same idle login.
            if let Some(user) = identity::active(&handle).await? {
                dispatch_check(handle, user.checked, now()).await?;
            }
        } else {
            identity::refresh(&handle).await?
        }
    }
    Ok(())
}
#[command("sessions:reconcile")]
async fn sessions() -> laravel::Result<()> {
    reconcile().await
}
#[schedule::tasks]
fn schedule(s: &mut Schedule) {
    // A minute-wide election can strand sub-minute callbacks after a restart.
    // Bound overlap per execution and let the database serialize each decision.
    s.call(sweep)
        .name("sales-expiry")
        .every_second()
        .without_overlapping_for(10.seconds());
    s.call(reconcile)
        .name("live-access")
        .every_ten_seconds()
        .without_overlapping_for(25.seconds());
    s.command("delivery:inspect").every_minute().on_one_runner();
    if std::env::var("PILOT").as_deref() == Ok("on") {
        s.command("workflow:recover").every_minute().on_one_runner();
        s.command("workflow:prune").daily().on_one_runner();
    }
}

#[derive(Queueable)]
pub struct ObserveWeightProposal {
    pub order: String,
    pub line: String,
    pub version: u64,
    pub deadline: i64,
}
fn token(order: &str, line: &str, v: u64) -> String {
    format!("proposal.{order}.{line}.{v}")
}
#[workflow]
impl ObserveWeightProposal {
    async fn handle(self, run: &Run) -> laravel::Result<String> {
        let target = ProposalKey::new(self.order.clone(), self.line.clone(), self.version);
        let open: bool = run
            .step("check opening", async {
                let sales = sales_service().await?;
                let open = sales
                    .get_proposal(GetProposal { target: &target })
                    .await?
                    .is_some_and(|p| p.outcome.is_none());
                Ok(open)
            })
            .await?;
        let remaining = self
            .deadline
            .saturating_sub(laravel::now().timestamp().as_millisecond());
        if open && remaining > 0 {
            let _ = run
                .wait_for::<String>(token(&self.order, &self.line, self.version))
                .timeout(remaining.milliseconds())
                .await?;
        }
        run.step("read commercial result", async {
            let sales = sales_service().await?;
            sales.expire(target.clone()).await?;
            if cfg!(debug_assertions)
                && std::env::var("STOP_AFTER_WORKFLOW_EFFECT").as_deref() == Ok(self.order.as_str())
            {
                std::process::exit(77);
            }
            let result = sales
                .get_proposal(GetProposal { target: &target })
                .await?
                .and_then(|p| p.outcome);
            Ok(format!("{result:?}"))
        })
        .await
    }
}
pub async fn observe(event: &Event) -> laravel::Result<()> {
    match event {
        Event::WeightProposalOpened {
            order,
            line,
            version,
            deadline,
            ..
        } => {
            let key = token(order, line, *version);
            observations()
                .await?
                .start_once(&key, || async {
                    ObserveWeightProposal {
                        order: order.clone(),
                        line: line.clone(),
                        version: *version,
                        deadline: *deadline,
                    }
                    .start()
                    .unique(key.clone())
                    .attribute("opening", key.clone())
                    .claim(key.clone())
                    .await
                    .map_err(|e| anyhow::anyhow!("{e}"))?;
                    Ok(())
                })
                .await?;
        }
        Event::WeightProposalResolved {
            order,
            line,
            version,
            ..
        } => {
            laravel::workflow::resume(token(order, line, *version), "resolved".to_string()).await?;
        }
        _ => {}
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use laravel::{
        Application,
        queue::{self, Job},
        testing::RunsWorkflows,
    };

    fn application() -> Application {
        Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .with_env("REDIS_URL", "redis://127.0.0.1:1")
            .create()
    }

    #[tokio::test]
    async fn only_due_logins_are_queued_with_bounded_retries() {
        let app = application();
        app.scope(async || {
            let queue = queue::fake();
            for (handle, age) in [("early", 14_999), ("due", 15_000), ("stale", 60_000)] {
                dispatch_check(handle.into(), 1_000, 1_000 + age)
                    .await
                    .unwrap();
            }
            queue
                .assert_pushed_times::<ReconcileLiveSessions>(1)
                .assert_pushed_where::<ReconcileLiveSessions>(|job| job.handle == "due");
            let options = ReconcileLiveSessions::options();
            assert_eq!(options.tries, Some(3));
            assert_eq!(options.timeout.unwrap().as_secs(), 12);
            assert_eq!(
                options
                    .backoff
                    .iter()
                    .map(|d| d.as_secs())
                    .collect::<Vec<_>>(),
                [2, 5]
            );
        })
        .await;
    }

    #[tokio::test]
    async fn a_late_observer_waits_only_for_the_original_deadline() {
        let app = application();
        let opened = laravel::time::civil::date(2026, 12, 14)
            .at(12, 0, 0, 0)
            .in_tz("UTC")
            .unwrap();
        app.travel_to(&opened);
        app.travel(9.minutes());
        let observer = ObserveWeightProposal {
            order: "test".into(),
            line: "line".into(),
            version: 2,
            deadline: opened.timestamp().as_millisecond() + 600_000,
        };
        let run = app
            .workflow(observer)
            .with_step("check opening", true)
            .with_step("read commercial result", String::from("Some(Expired)"))
            .await;
        let key = token("test", "line", 2);
        run.assert_waiting_for(&key);
        app.travel(59.seconds());
        run.advance().await.assert_waiting_for(&key);
        app.travel(1.seconds());
        run.advance()
            .await
            .assert_completed_with(String::from("Some(Expired)"));
    }
}
