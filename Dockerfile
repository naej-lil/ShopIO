# syntax=docker/dockerfile:1

# ---------- Web (Astro estático) ----------
FROM node:26-slim AS web
RUN npm install -g pnpm@12.4.1
WORKDIR /app
COPY package.json pnpm-lock.yaml pnpm-workspace.yaml ./
COPY apps/web/package.json apps/web/
RUN pnpm install --frozen-lockfile --filter web
COPY apps/web apps/web
# Misma origen que la API: las llamadas van a /api relativo.
ENV PUBLIC_API_URL=""
RUN pnpm --filter web exec astro build

# ---------- API (Rust) ----------
FROM rust:1-slim-bookworm AS api
WORKDIR /app
COPY Cargo.toml Cargo.lock rust-toolchain.toml ./
COPY .cargo .cargo
COPY apps/api apps/api
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release -p api && cp target/release/api /usr/local/bin/api

# ---------- Runtime ----------
FROM debian:bookworm-slim
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates curl \
 && rm -rf /var/lib/apt/lists/* \
 && useradd --system --uid 10001 shopio
COPY --from=api /usr/local/bin/api /usr/local/bin/api
COPY --from=web /app/apps/web/dist /srv/web
ENV API_HOST=0.0.0.0 \
    API_PORT=8080 \
    STATIC_DIR=/srv/web \
    RUST_LOG=info
USER shopio
EXPOSE 8080
HEALTHCHECK --interval=15s --timeout=3s --start-period=20s --retries=3 \
  CMD curl -fsS http://127.0.0.1:8080/api/health || exit 1
CMD ["api"]
