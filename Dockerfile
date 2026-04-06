# Stage 1: Build frontend
FROM node:20-alpine AS frontend-builder
WORKDIR /frontend
COPY frontend/package*.json ./
RUN npm ci
COPY frontend/ ./
RUN npm run build

# Stage 2: Build backend
FROM rust:1.80-alpine AS backend-builder
RUN apk add --no-cache musl-dev sqlite-dev
WORKDIR /app
COPY backend/Cargo.toml backend/Cargo.lock ./
# Cache deps
RUN mkdir src && echo "fn main(){}" > src/main.rs && cargo build --release && rm -f target/release/kanban-backend
COPY backend/ ./
RUN cargo build --release

# Stage 3: Runtime
FROM alpine:3.19
RUN apk add --no-cache sqlite-libs ca-certificates
WORKDIR /app

COPY --from=backend-builder /app/target/release/kanban-backend ./
COPY --from=backend-builder /app/migrations ./migrations
COPY --from=frontend-builder /frontend/build ./static

RUN mkdir -p /app/data /app/uploads

EXPOSE 3000
CMD ["./kanban-backend"]
