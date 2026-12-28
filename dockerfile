FROM rust:1 AS builder

WORKDIR /app

COPY Cargo.toml Cargo.lock ./

COPY src ./src
COPY migrations ./migrations

RUN cargo build --release

FROM debian:bookworm-slim

WORKDIR /app

COPY --from=builder /app/target/release/chat_ws /app/chat_ws

EXPOSE 3000

CMD ["/app/chat_ws"]