# syntax=docker/dockerfile:1

# The built assets are the same on every platform, so build them on the machine that runs the build...
FROM --platform=$BUILDPLATFORM node:24-slim AS assets
WORKDIR /build/web
COPY web/package.json web/package-lock.json ./
RUN --mount=type=cache,target=/root/.npm npm ci
COPY web/ ./
RUN npm run build

FROM rust:1.100-slim-trixie AS binary
WORKDIR /build
COPY Cargo.toml Cargo.lock ./
COPY crates crates
COPY web web
# The caches keep compiled dependencies between builds, so an upgrade only recompiles Pitwall itself...
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/build/target,sharing=locked \
    cargo build --release --locked --package web \
    && cp target/release/web /usr/local/bin/pitwall

FROM debian:trixie-slim
RUN apt-get update \
    && apt-get install --yes --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/*
RUN groupadd --system --gid 10001 pitwall \
    && useradd --system --uid 10001 --gid pitwall --no-create-home --home-dir /nonexistent --shell /usr/sbin/nologin pitwall

WORKDIR /app
COPY --from=binary /usr/local/bin/pitwall /usr/local/bin/pitwall
COPY --from=assets /build/web/public public
COPY web/resources/views resources/views
RUN install --directory --owner=pitwall --group=pitwall storage storage/app storage/logs

# Every container of one install shares the database, so sessions, cache and queue live there too...
ENV APP_NAME=Pitwall \
    APP_ENV=production \
    APP_DEBUG=false \
    LOG_CHANNEL=stderr \
    LOG_LEVEL=info \
    SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8000 \
    DB_CONNECTION=postgres \
    SESSION_DRIVER=database \
    CACHE_STORE=database \
    QUEUE_CONNECTION=database \
    MAIL_MAILER=log

USER pitwall
EXPOSE 8000
ENTRYPOINT ["pitwall"]
