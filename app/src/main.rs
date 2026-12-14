mod delivery;
mod identity;
mod jobs;
mod web;
use laravel::config::{
    self, Env,
    redis::{ConnectionConfig, Redis},
};
use tokio::sync::OnceCell;

fn env(key: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| panic!("Missing {key}. Use infra/run."))
}
fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis() as i64
}
struct Services {
    sales: &'static sales::Service<sales_infra::Postgres>,
    fulfillment: fulfillment::Service<fulfillment_infra::Postgres>,
}
async fn sales_service() -> anyhow::Result<&'static sales::Service<sales_infra::Postgres>> {
    static SALES: OnceCell<sales::Service<sales_infra::Postgres>> = OnceCell::const_new();
    SALES
        .get_or_try_init(|| async {
            sales_infra::Postgres::open(&env("SALES_DB"))
                .await
                .map(sales::Service)
        })
        .await
}

async fn services() -> anyhow::Result<&'static Services> {
    static CELL: OnceCell<Services> = OnceCell::const_new();
    CELL.get_or_try_init(|| async {
        Ok(Services {
            sales: sales_service().await?,
            fulfillment: fulfillment::Service(
                fulfillment_infra::Postgres::open(&env("FULFILLMENT_DB")).await?,
            ),
        })
    })
    .await
}
#[config::section]
fn redis(env: &Env) -> Redis {
    let mut r = Redis::from_env(env);
    r.add_connection(
        "jobs",
        ConnectionConfig::new(env.require::<String>("REDIS_URL")).database(2),
    );
    r
}

fn main() -> std::process::ExitCode {
    laravel::Application::configure()
        .with_auth(|auth, _| {
            auth.session::<identity::Users>();
        })
        .with_routing(|r, _| {
            r.web(web::routes)
                .api(web::api)
                .channels(identity::channels);
        })
        .run()
}
