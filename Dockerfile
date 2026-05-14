FROM rust:1.91 AS builder

WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY crates/optimus-core ./crates/optimus-core
COPY crates/optimus-server ./crates/optimus-server

RUN cargo build --release -p optimus-server

FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY --from=builder /app/target/release/optimus-server /app/optimus-server

ENV OPTIMUS_HOST=0.0.0.0
ENV OPTIMUS_PORT=3000

EXPOSE 3000

CMD ["/app/optimus-server"]
