# Time to Rust

A starter for Rust web services with Axum, Tokio, SQLx, and PostgreSQL. The project uses Rust 1.101.0, Rust edition 2024, and Axum 0.8.9.

[Read the hexagonal architecture guide](HEXAGONAL.md) to trace a request, add a feature, or remove the Players example.

## Run with Docker Compose

From the project directory, start the app and PostgreSQL:

```sh
docker compose up --build
```

The app listens on port 8080. PostgreSQL loads the example `player` table from `database/data/data.sql` when it initializes a fresh data directory.

## Run the app locally

Install Rust with rustup and start PostgreSQL:

```sh
docker compose -f docker-compose-db-only.yaml up --build --wait
cargo run --locked
```

The pinned toolchain in `rust-toolchain.toml` is selected automatically. The local database URL defaults to `postgres://test:test@localhost:5432/test`. Set `DATABASE_URL` to use another PostgreSQL instance and apply `database/data/data.sql` there before running the app.

## Try the API

```sh
curl -fsS http://localhost:8080/healthcheck
curl -fsS http://localhost:8080/players
curl -fsS http://localhost:8080/players/player \
  -H 'Content-Type: application/json' \
  -d '{"name":"Marcin","lastname":"Gortat","team":"Magic","nationality":"Poland"}'
```

The POST response contains the player's UUID as a JSON string. Use that UUID in `DELETE /players/{id}`. The `bruno` directory also contains example requests.

## Check changes

```sh
cargo fmt --check
cargo check --locked --all-targets
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

## Roadmap

- JWT authentication with Keycloak or Azure AD
- Tower middleware examples
- Service Bus or queue example
- gRPC communication between services
