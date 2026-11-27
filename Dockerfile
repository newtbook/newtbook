# ==========================================
# Stage 1: Build Frontend (Svelte + Vite)
# ==========================================
FROM node:20-slim AS frontend-builder
WORKDIR /app/frontend

COPY frontend/package.json frontend/package-lock.json ./
RUN npm ci

COPY frontend/ ./
RUN npm run build

# ==========================================
# Stage 2: Build Rust Backend + Embed Assets
# ==========================================
FROM rust:1-slim-bookworm AS backend-builder
WORKDIR /app

# Install build dependencies
RUN apt-get update && apt-get install -y --no-install-recommends pkg-config libssl-dev && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml build.rs ./
COPY src/ ./src/
COPY tests/ ./tests/

# Copy compiled frontend assets from Stage 1 into the location expected by rust-embed
COPY --from=frontend-builder /app/frontend/dist ./frontend/dist

RUN cargo build --release

# ==========================================
# Stage 3: Minimal Production Runtime
# ==========================================
FROM debian:bookworm-slim AS runtime

# Install Git and CA certificates for Git operations and SSH remotes
RUN apt-get update && apt-get install -y --no-install-recommends \
    git \
    openssh-client \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Default directories for notebooks and configuration
RUN mkdir -p /data/notebooks /root/.config/newtbook

# Copy the compiled standalone executable from backend-builder
COPY --from=backend-builder /app/target/release/newtbook /usr/local/bin/newtbook

# Environment defaults
ENV NEWTBOOK_HOST=0.0.0.0
ENV NEWTBOOK_PORT=8080

EXPOSE 8080

ENTRYPOINT ["/usr/local/bin/newtbook"]
