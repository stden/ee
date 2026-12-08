FROM rust:1.100.1-bookworm AS builder
WORKDIR /srv/ee/backend
COPY backend/Cargo.toml backend/Cargo.lock ./
COPY backend/core ./core
COPY backend/eesti-trainer-backend ./eesti-trainer-backend
COPY backend/eesti-trainer-mcp ./eesti-trainer-mcp
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    --mount=type=cache,target=/srv/ee/backend/target \
    cargo build --locked --release --bin eesti-trainer-backend --bin eesti-trainer-mcp \
    && cp target/release/eesti-trainer-backend /tmp/eesti-trainer-backend \
    && cp target/release/eesti-trainer-mcp /tmp/eesti-trainer-mcp

FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl libgcc-s1 \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --home-dir /srv/ee --shell /usr/sbin/nologin eesti \
    && mkdir -p /srv/ee/backend/eesti-trainer-backend /srv/ee/backend/eesti-trainer-mcp
WORKDIR /srv/ee
COPY --from=builder /tmp/eesti-trainer-backend /usr/local/bin/eesti-trainer-backend
COPY --from=builder /tmp/eesti-trainer-mcp /usr/local/bin/eesti-trainer-mcp
USER eesti
CMD ["/usr/local/bin/eesti-trainer-backend"]
