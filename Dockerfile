# Build stage
FROM rust:1.75-alpine as builder

# Install build dependencies
RUN apk add --no-cache musl-dev sqlite-dev

WORKDIR /app

# Copy manifest files
COPY Cargo.toml Cargo.lock ./

# Copy source code
COPY src ./src

# Build the application
RUN cargo build --release

# Runtime stage
FROM alpine:3.19

# Install runtime dependencies
RUN apk add --no-cache libgcc sqlite-libs

# Create non-root user
RUN addgroup -g 1000 golinks && \
    adduser -D -u 1000 -G golinks golinks

WORKDIR /app

# Copy the binary from builder
COPY --from=builder /app/target/release/golinks /app/golinks

# Create data directory
RUN mkdir -p /app/data && chown -R golinks:golinks /app

# Switch to non-root user
USER golinks

# Expose port
EXPOSE 8080

# Set environment defaults
ENV GOLINKS_HOST=0.0.0.0 \
    GOLINKS_PORT=8080 \
    DATABASE_URL=sqlite:/app/data/golinks.db

# Run the application
CMD ["./golinks"]