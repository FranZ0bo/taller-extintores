# Imagen multi-stage lista para Railway, Fly.io, Render o cualquier VPS con volumen en /data

FROM rust:1-slim-bookworm AS builder
WORKDIR /app

RUN apt-get update && apt-get install -y --no-install-recommends \
    pkg-config \
    gcc \
    libc6-dev \
    && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock ./
COPY migrations ./migrations
COPY src ./src

RUN cargo build --release --locked

FROM debian:bookworm-slim AS runtime
WORKDIR /app

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    tzdata \
    && rm -rf /var/lib/apt/lists/* \
    && mkdir -p /data

COPY --from=builder /app/target/release/taller-extintores /usr/local/bin/taller-extintores
COPY frontend ./frontend

ENV DATABASE_URL=sqlite:///data/taller_extintores.db
ENV PORT=8080
ENV FRONTEND_DIR=/app/frontend
ENV TZ=America/Mexico_City
ENV RUST_LOG=taller_extintores=info,tower_http=info

EXPOSE 8080

CMD ["taller-extintores"]
