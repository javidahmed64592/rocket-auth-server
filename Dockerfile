# Stage 1: Frontend build
FROM node:24-alpine AS frontend-builder

WORKDIR /frontend

ARG VITE_AUTH_COOKIE_DOMAIN
ENV VITE_AUTH_COOKIE_DOMAIN=${VITE_AUTH_COOKIE_DOMAIN}

COPY frontend/package*.json ./
RUN npm ci

COPY frontend/ ./
RUN npm run build

# Stage 2: Backend build
FROM rust:1-slim AS backend-builder

WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY src/ src/
COPY --from=frontend-builder ../static ./static

RUN cargo build --release --bin rocket-auth-server --bin create-user

# Stage 3: Runtime
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y ca-certificates curl && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=backend-builder /app/target/release/rocket-auth-server ./
COPY --from=backend-builder /app/target/release/create-user ./
COPY --from=backend-builder /app/static ./static

EXPOSE ${ROCKET_PORT}

HEALTHCHECK --interval=30s --timeout=10s --start-period=10s --retries=3 \
    CMD curl -f http://localhost:${ROCKET_PORT}/api/health || exit 1

CMD ["./rocket-auth-server"]
