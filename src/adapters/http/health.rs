pub async fn root() -> &'static str {
    "Rust AXUM"
}

pub async fn healthcheck() -> &'static str {
    "Hi I am great, don't worry :)"
}
