# GoLinks Project Context for AI Agents

## Project Overview

GoLinks is a self-hosted URL shortener service written in Rust, similar to Google's internal `go/` links system. It allows users to create short, memorable links that redirect to longer URLs. The project is designed for easy deployment either locally or on servers.

## Key Features

- **Self-hosted**: Can run locally or on any server
- **Web UI**: Admin panel at `http://localhost:8080/_/admin` for managing links
- **API-driven**: Full REST API for programmatic access
- **Fast redirects**: SQLite database with indexed lookups
- **Persistent**: Links stored in SQLite database
- **Statistics**: Tracks usage count and last access time
- **Docker ready**: One-command deployment with Docker
- **Configurable**: Environment variables for all settings

## Architecture Summary

- **Single binary**: Everything compiled into one executable
- **Web framework**: Actix-web for high-performance async HTTP
- **Database**: SQLite for reliable, embedded storage
- **UI**: Embedded HTML served directly from the binary
- **Configuration**: Environment variables (GOLINKS_HOST, GOLINKS_PORT, DATABASE_URL, etc.)

## Code Structure

```
src/
├── main.rs       # Application entry point and server setup
├── lib.rs        # Library exports and shared types
├── handlers.rs   # HTTP request handlers for API and redirects
├── models.rs     # Data models (GoLink, AppState, etc.)
├── db.rs         # Database operations and migrations
└── admin.html    # Admin UI template (embedded in binary)
```

The application is modularly structured for maintainability while keeping deployment simple.

## Key Components

1. **Data Models** (in `models.rs`):
   - `GoLink`: Main struct with short name, URL, timestamps, usage count
   - `GoLinkRequest`: API request struct for creating/updating links
   - `AppState`: Shared application state with database pool

2. **Database** (in `db.rs`):
   - SQLite with SQLx for async operations
   - Automatic schema migrations on startup
   - Connection pooling for concurrent access
   - Indexed columns for fast lookups

3. **API Endpoints** (in `handlers.rs`):
   - `GET /{short}` - Redirect to full URL
   - `GET /_/admin` - Admin panel UI
   - `GET /_/api/links` - List all links
   - `POST /_/api/links` - Create new link
   - `PUT /_/api/links/{short}` - Update existing link
   - `DELETE /_/api/links/{short}` - Delete link
   - `GET /_/api/export` - Export all links as JSON
   - `POST /_/api/import` - Import links from JSON

4. **Admin UI**:
   - Embedded HTML served from the binary
   - Pure HTML/CSS/JavaScript, no framework dependencies
   - Real-time search and filtering
   - Import/export functionality

## Common Tasks

### Running the Server

```bash
# Option 1: Docker (recommended)
docker-compose up -d

# Option 2: From source
cargo run

# Option 3: With custom configuration
GOLINKS_HOST=0.0.0.0 GOLINKS_PORT=3000 cargo run
```

Server starts at http://localhost:8080 (or configured address)
Admin panel at http://localhost:8080/_/admin

### Building for Production
```bash
# Build optimized binary
cargo build --release
# Binary at target/release/golinks

# Build Docker image
docker build -t golinks .
```

### Testing API
```bash
# Create a link
curl -X POST http://localhost:8080/_/api/links \
  -H "Content-Type: application/json" \
  -d '{"short":"gh","url":"https://github.com"}'

# Use the link
curl -L http://localhost:8080/gh  # Redirects to GitHub

# With authentication (if GOLINKS_AUTH_TOKEN is set)
curl -X POST http://localhost:8080/_/api/links \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer your-token" \
  -d '{"short":"gh","url":"https://github.com"}'
```

## Important Configuration

1. **Database**: SQLite database at `golinks.db` (or `DATABASE_URL` path)
2. **Port**: Default 8080, configurable via `GOLINKS_PORT`
3. **Host**: Default 127.0.0.1, use `GOLINKS_HOST=0.0.0.0` for external access
4. **Authentication**: Optional via `GOLINKS_AUTH_TOKEN` environment variable
5. **Docker Volume**: Database persisted in Docker volume for data safety

## Future Improvements (Not Yet Implemented)

- Full authentication/authorization system (basic auth token exists)
- Browser extension for `go/` URL interception
- Categories/tags for organizing links
- Bulk operations in admin panel
- Analytics dashboard with charts
- PostgreSQL support for high-scale deployments
- Webhook notifications for link changes

## Dependencies

Main dependencies from Cargo.toml:
- `actix-web`: Web framework
- `sqlx`: Async SQL toolkit with SQLite support
- `serde`/`serde_json`: JSON serialization
- `chrono`: Timestamp handling
- `tokio`: Async runtime
- `env_logger`: Logging

## Development Tips

- Code is modularly organized in separate files
- Admin UI is in `src/admin.html` (embedded in binary)
- Database schema changes go in `db.rs` migrations
- Use `cargo watch -x run` for auto-restart during development
- Enable debug logging with `RUST_LOG=debug`
- SQLite database can be inspected with any SQLite client

## Testing

The project includes comprehensive test coverage:

### Integration Tests (`tests/integration_tests.rs`)
- Full API endpoint testing (create, read, update, delete)
- Import/export functionality tests
- Dynamic link pattern testing
- Error handling and 404 responses
- Uses temporary SQLite databases for test isolation

### Performance Benchmarks (`benches/golinks_benchmark.rs`)
- Redirect performance with various database sizes
- CRUD operation benchmarks
- Concurrent access testing
- Dynamic link resolution performance
- Run with: `cargo bench`

### Running Tests
```bash
# Run all tests
cargo test

# Run tests with output
cargo test -- --nocapture

# Run benchmarks
cargo bench
```

## Deployment

### Docker (Recommended)
```bash
docker-compose up -d
```

### Systemd Service
1. Build release binary: `cargo build --release`
2. Copy binary and create systemd service file
3. Configure environment variables in service file
4. Enable and start service

### Cloud Platforms
- Works on any platform supporting Docker
- Single binary deployment possible on VPS
- Database file should be on persistent volume

### Backups
- SQLite database file can be copied while running
- Use `/_/api/export` endpoint for JSON backups
- Consider automated backup scripts for production

## Marketing & Launch

See `marketing.md` for:
- Competitive analysis of existing GoLinks implementations
- Target audience identification
- Detailed launch strategy across multiple platforms
- Key messaging and positioning
- Success metrics and post-launch plans