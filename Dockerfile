FROM node:24-bookworm AS frontend
WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci
COPY resources ./resources
COPY tsconfig.json vite.config.ts ./
RUN npm run build

FROM rust:1-bookworm AS backend
WORKDIR /app
RUN apt-get update && apt-get install -y --no-install-recommends cmake clang pkg-config && rm -rf /var/lib/apt/lists/*
COPY Cargo.toml Cargo.lock build.rs ./
COPY database ./database
COPY src ./src
RUN cargo build --release --locked --bin my-rust-app

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates libssl3 && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=backend /app/target/release/my-rust-app /usr/local/bin/my-rust-app
COPY --from=frontend /app/public/build ./public/build
COPY public/favicon.ico ./public/favicon.ico
COPY resources/views ./resources/views
COPY scripts/start-trial.sh ./
RUN mkdir -p storage/app/private storage/app/public storage/logs && chown -R 65534:65534 storage
USER 65534:65534
ENV APP_BASE_PATH=/app
CMD ["bash", "start-trial.sh"]
