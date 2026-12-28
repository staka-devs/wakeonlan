# ─── Stage 1: Build ──────────────────────────────────────────────────────────
FROM rust:1-slim-bookworm AS builder

RUN apt-get update && apt-get install -y --no-install-recommends \
	pkg-config libssl-dev \
	&& rm -rf /var/lib/apt/lists/*

WORKDIR /app

# 依存関係だけを先にキャッシュ (ソースが変わっても再利用可能)
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo 'fn main() {}' > src/main.rs
RUN cargo build --release --locked 2>/dev/null; rm -f target/release/deps/wakeonlan*

# アプリ本体をビルド
COPY src ./src
# 仮の main.rs より新しくしないと再ビルドされない
RUN touch src/main.rs && cargo build --release --locked

# ─── Stage 2: Runtime ────────────────────────────────────────────────────────
FROM debian:bookworm-slim AS runtime

RUN apt-get update && apt-get install -y --no-install-recommends \
	libssl3 ca-certificates iputils-ping \
	&& rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/wakeonlan-backend /usr/local/bin/app

EXPOSE 8080
CMD ["app"]
