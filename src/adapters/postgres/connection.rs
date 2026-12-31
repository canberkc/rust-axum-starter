use anyhow::Context;
use sqlx::{ConnectOptions, PgPool, postgres::PgConnectOptions};
pub async fn connect(database_url: &str) -> anyhow::Result<PgPool> {
    let options = database_url
        .parse::<PgConnectOptions>()
        .context("invalid DATABASE_URL")?
        .disable_statement_logging();
    PgPool::connect_with(options)
        .await
        .context("could not connect to PostgreSQL")
}
