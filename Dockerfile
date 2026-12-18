# syntax=docker/dockerfile:1

# 1) Frontend: build the Vite assets into public/build
FROM node:24-slim AS frontend
WORKDIR /app
COPY package.json package-lock.json .npmrc ./
RUN --mount=type=cache,target=/root/.npm npm ci
COPY vite.config.ts tsconfig.json ./
COPY resources ./resources
RUN npm run build

# 2) Rust: build the release binary (migrations are compiled into it)
FROM rust:1.100-slim-trixie AS build
WORKDIR /app
COPY Cargo.toml Cargo.lock build.rs ./
COPY .cargo ./.cargo
COPY database ./database
COPY src ./src
# target/ and the Cargo registry live in cache mounts, so the binary is copied out in the same step
RUN --mount=type=cache,target=/app/target \
    --mount=type=cache,target=/var/cache/cargo \
    CARGO_HOME=/var/cache/cargo cargo build --release --locked \
    && cp target/release/hello-laravel /usr/local/bin/hello-laravel

# 3) Runtime: only what the deployment guide says goes on the server
FROM debian:trixie-slim AS runtime
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --user-group --home-dir /app laravel

WORKDIR /app
COPY --from=build /usr/local/bin/hello-laravel ./hello-laravel
COPY public ./public
COPY --from=frontend /app/public/build ./public/build
COPY resources/views ./resources/views
COPY --chown=laravel:laravel storage ./storage

ENV APP_ENV=production \
    APP_DEBUG=false \
    LOG_CHANNEL=stderr \
    SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8000

USER laravel
EXPOSE 8000

HEALTHCHECK --interval=10s --timeout=3s --start-period=10s --retries=3 \
    CMD curl -fsS "http://127.0.0.1:${SERVER_PORT}/up" > /dev/null || exit 1

# No arguments serves the app; `docker run <image> migrate --force` runs other commands with the same binary
ENTRYPOINT ["./hello-laravel"]
