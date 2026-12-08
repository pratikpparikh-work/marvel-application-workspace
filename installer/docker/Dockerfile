FROM rust:latest AS builder

WORKDIR /app

RUN apt-get update && apt-get install -y pkg-config libssl-dev

COPY . .
RUN cargo build --release -p marvel-api

FROM ubuntu:24.04

RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/marvel-api /usr/local/bin/marvel-api

EXPOSE 8080

CMD ["marvel-api"]
