FROM node:24-bookworm-slim AS frontend
WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci
COPY vite.config.ts tsconfig.json ./
COPY resources ./resources
RUN npm run build

FROM rust:1.100-bookworm AS backend
WORKDIR /app
COPY Cargo.toml Cargo.lock build.rs ./
COPY database ./database
COPY src ./src
RUN cargo build --locked --release

FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=backend /app/target/release/utakata-laravel-rust-learn /usr/local/bin/utakata-laravel-rust-learn
COPY public ./public
COPY --from=frontend /app/public/build ./public/build
COPY resources/views ./resources/views
RUN mkdir -p storage/app/private storage/app/public storage/logs \
    && chown -R 65532:65532 storage

ENV APP_ENV=production APP_DEBUG=false LOG_CHANNEL=stderr SERVER_HOST=0.0.0.0
USER 65532:65532
CMD export SERVER_PORT="${PORT:-10000}" \
        APP_URL="${APP_URL:-${RENDER_EXTERNAL_URL:-http://localhost:${PORT:-10000}}}" \
        APP_KEY="${APP_KEY:-base64:${APP_KEY_BASE64:?Set APP_KEY or APP_KEY_BASE64}}" \
    && utakata-laravel-rust-learn migrate --force \
    && exec utakata-laravel-rust-learn
