# List available recipes
help:
    @just --list

# Lint the Rust code
clippy:
    cargo clippy --locked

# Format the Rust code
format:
    cargo fmt

# Stop the containers
kill:
    docker compose down

# Start the app and PostgreSQL
local:
    docker compose up --build

# Start PostgreSQL
dev-db:
    docker compose -f docker-compose-db-only.yaml up --build
