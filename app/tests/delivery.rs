//! Isolated local integration fixture. No production operator command injects invalid bytes.
#[tokio::test]
#[ignore = "requires a disposable local broker"]
async fn malformed_delivery() -> anyhow::Result<()> {
    let client = async_nats::ConnectOptions::with_user_and_password(
        "shop".into(),
        std::env::var("BROKER_SECRET")?,
    )
    .connect(std::env::var("NATS_URL")?)
    .await?;
    async_nats::jetstream::new(client)
        .publish_with_headers(
            "shop.sales",
            async_nats::HeaderMap::new(),
            b"invalid fixture"[..].to_vec().into(),
        )
        .await?
        .await?;
    Ok(())
}
