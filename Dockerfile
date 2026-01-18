# Build stage
FROM rust:1.92.0-slim-bookworm as builder

WORKDIR /app

# Install build dependencies
RUN apt-get update && apt-get install -y pkg-config libssl-dev && rm -rf /var/lib/apt/lists/*

# Copy manifests first for caching dependency layer
COPY Cargo.toml Cargo.lock ./

# Create dummy src/main.rs to build dependencies
# This is a trick to cache compiled dependencies
RUN mkdir src && \
    echo "fn main() {println!(\"if you see this, the build broke\")}" > src/main.rs && \
    cargo build --release && \
    rm -rf src

# Now copy actual source code
COPY src src

# Touch main.rs to ensure it's rebuilt (cargo is timestamp based)
RUN touch src/main.rs

# Build the actual application
RUN cargo build --release

# Runtime stage
FROM debian:bookworm-slim

# Install runtime dependencies (OpenSSL is needed for reqwest/https)
# ca-certificates is needed to verify SSL certs of cached images
RUN apt-get update && \
    apt-get install -y --no-install-recommends openssl ca-certificates && \
    rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy binary from builder
COPY --from=builder /app/target/release/image-service /app/image-service

# Create non-root user for security
RUN useradd -m -u 1000 -U appuser && \
    chown -R appuser:appuser /app

USER appuser

# Environment variables
ENV RUST_LOG=info
ENV PORT=3000

# Expose port
EXPOSE 3000

# Run the binary
CMD ["./image-service"]
