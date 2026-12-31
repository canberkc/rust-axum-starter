use anyhow::Context;
use std::env;
pub struct Config {
    pub database_url: String,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        let database_url = match env::var("DATABASE_URL") {
            Ok(url) => url,
            Err(env::VarError::NotPresent) => "postgres://test:test@localhost:5432/test".into(),
            Err(error) => return Err(error).context("could not read DATABASE_URL"),
        };
        Ok(Self { database_url })
    }
}
