use x402_gateway::store::Store;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let database_url = std::env::var("X402_DATABASE_URL")
        .unwrap_or_else(|_| "sqlite:./data/ledger.db".to_string());
    let store = Store::connect(&database_url).await?;
    sqlx::migrate!("./migrations").run(store.pool()).await?;
    println!("migrated to version {}", store.schema_version().await?);
    Ok(())
}
