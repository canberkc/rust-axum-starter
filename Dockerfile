FROM rust:1.101.0-trixie AS builder

WORKDIR /usr/src/time_to_rust
COPY . .

RUN cargo build --release --locked

FROM gcr.io/distroless/cc-debian13:nonroot

COPY --from=builder /usr/src/time_to_rust/target/release/time_to_rust /usr/local/bin/time_to_rust
EXPOSE 8080

CMD ["/usr/local/bin/time_to_rust"]
