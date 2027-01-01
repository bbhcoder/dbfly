FROM rust:1-bookworm AS builder
RUN apt-get update && apt-get install -y protobuf-compiler && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY . .
RUN cargo build --release --bin dbfly

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/dbfly /usr/local/bin/dbfly
COPY packaging/dbfly.toml /etc/dbfly/dbfly.toml
ENV DBFLY_CONFIG=/etc/dbfly/dbfly.toml
VOLUME ["/var/lib/dbfly"]
EXPOSE 8080 50051
ENTRYPOINT ["/usr/local/bin/dbfly"]
