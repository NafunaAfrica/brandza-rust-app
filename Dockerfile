# syntax=docker/dockerfile:1

# ---- Build stage: compiles the release binary and the Tailwind stylesheet ----
FROM rust:1-bookworm AS builder
WORKDIR /app

# Tailwind standalone CLI (no Node.js needed) to compile the stylesheet.
ADD https://github.com/tailwindlabs/tailwindcss/releases/download/v3.4.17/tailwindcss-linux-x64 /usr/local/bin/tailwindcss
RUN chmod +x /usr/local/bin/tailwindcss

# Pre-build dependencies so they cache independently of source changes.
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs \
    && cargo build --release \
    && rm -rf src

# Build the real application.
COPY . .
RUN tailwindcss -i assets-src/input.css -o static/css/app.css --minify
RUN touch src/main.rs && cargo build --release

# ---- Runtime stage: minimal image with just the binary + static assets ----
FROM debian:bookworm-slim AS runtime
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app

COPY --from=builder /app/target/release/brandza /usr/local/bin/brandza
COPY --from=builder /app/static ./static

ENV PORT=8080 \
    BRANDZA_DATA=/data/brandza.db
VOLUME ["/data"]
EXPOSE 8080

CMD ["brandza"]
