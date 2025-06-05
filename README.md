# GoLinks - Self-Hosted URL Shortener

A fast, self-hosted URL shortener service written in Rust that allows you to create and manage short links that redirect to longer URLs. Similar to Google's internal go/ links, but ready for local or server deployment.

> Motto: keep it as simple as possible, so we can make normal people as productive as possible.

## Features

- 🚀 **Fast redirects** - Sub-millisecond redirects with SQLite backend
- 💾 **Persistent storage** - Links stored in SQLite database
- 🎨 **Web UI** - Beautiful admin panel for managing links
- 📊 **Usage statistics** - Track click counts and last used timestamps
- 🔍 **Search functionality** - Quickly find links in the admin panel
- 📦 **Import/Export** - Backup and restore your links
- 🐳 **Docker ready** - One-command deployment with Docker
- 🔧 **Configurable** - Environment variables for all settings
- 🔒 **Security features** - IP allowlist and HTTP Basic Auth for admin panel
- 🏥 **Health checks** - Built-in endpoint for monitoring

## Performance

- **Redirect latency**: < 100µs (0.1ms)
- **Throughput**: 10,000+ redirects/second
- **Memory usage**: ~50MB base + 200 bytes per link
- **Startup time**: < 100ms with 10,000 links
- See [BENCHMARKS.md](BENCHMARKS.md) for detailed performance analysis

## Milestones Completed

- ✅ Simple go-links service from a config
- ✅ Web interface for adding new/changing them
- ✅ Feature to see stats around how much every go link has been used
- ✅ Import/Export functionality for backup

## Quick Start

### Option 1: Docker (Recommended)

```bash
# Clone the repository
git clone https://github.com/yourusername/golinks-rs.git
cd golinks-rs

# Start with Docker Compose
docker-compose up -d

# Access the service
# - Main: http://localhost:8080
# - Admin: http://localhost:8080/_/admin
```

### Option 2: Docker (One-liner)

```bash
docker run -d \
  --name golinks \
  -p 8080:8080 \
  -v golinks_data:/app/data \
  ghcr.io/yourusername/golinks:latest
```

### Option 3: Build from Source

```bash
# Clone and build
git clone https://github.com/yourusername/golinks-rs.git
cd golinks-rs
cargo build --release

# Run with default settings
./target/release/golinks

# Or with custom configuration
GOLINKS_HOST=0.0.0.0 GOLINKS_PORT=3000 ./target/release/golinks
```

The server will start on `http://localhost:8080` (or your configured address).
Access the admin panel at `http://localhost:8080/_/admin`.

## Usage

### Creating Links

1. Go to the admin panel: `http://localhost:8080/_/admin`
2. Enter a short name (e.g., "docs", "mail", "github")
3. Enter the destination URL
4. Click "Create Link"

### Using Links

Once created, you can access your links by going to:
- `http://localhost:8080/docs` → redirects to your documentation
- `http://localhost:8080/mail` → redirects to your email
- `http://localhost:8080/github` → redirects to GitHub

### Browser Integration

#### Option 1: Custom Search Engine (Recommended)
Add a custom search engine to your browser:
- **Chrome**: Settings → Search engine → Manage search engines
- **Firefox**: Settings → Search → Add search engine
- **URL**: `http://localhost:8080/%s`
- **Keyword**: `go`

Now you can type `go docs` in your address bar to go to your docs link!

#### Option 2: Bookmark Keyword
Create bookmarks with keywords:
1. Bookmark `http://localhost:8080/%s`
2. Edit the bookmark and set keyword to `go`
3. Now type `go docs` in the address bar

#### Option 3: Browser Extension
You can create a simple browser extension that intercepts `go/` URLs and redirects them.

## API Endpoints

The server provides a REST API for managing links:

- `GET /_/api/links` - List all links
- `POST /_/api/links` - Create a new link
- `PUT /_/api/links/{short}` - Update a link
- `DELETE /_/api/links/{short}` - Delete a link
- `GET /_/api/export` - Export all links as JSON
- `POST /_/api/import` - Import links from JSON

## Configuration

GoLinks can be configured using environment variables:

| Variable | Default | Description |
|----------|---------|-------------|
| `GOLINKS_HOST` | `127.0.0.1` | Host to bind to (use `0.0.0.0` for all interfaces) |
| `GOLINKS_PORT` | `8080` | Port to listen on |
| `DATABASE_URL` | `sqlite:golinks.db` | SQLite database path |
| `GOLINKS_IP_ALLOWLIST` | _(none)_ | Comma-separated IP addresses/CIDR blocks |
| `GOLINKS_AUTH_USER` | _(none)_ | Username for admin panel (requires AUTH_PASS) |
| `GOLINKS_AUTH_PASS` | _(none)_ | Password for admin panel (requires AUTH_USER) |
| `GOLINKS_TRUST_PROXY` | _(none)_ | Set to `true` when behind reverse proxy |
| `RUST_LOG` | `info` | Log level (trace, debug, info, warn, error) |

See `.env.example` for a complete configuration template.

## Data Storage

Links are stored in a SQLite database (`golinks.db` by default). The database is automatically created on first run and includes:
- Link metadata (short name, URL, creation time)
- Usage statistics (click count, last accessed time)
- Full-text search capabilities

## Building for Production

```bash
cargo build --release
```

The optimized binary will be in `target/release/golinks`

## Deployment

### Production with Docker

```yaml
# docker-compose.yml
version: '3.8'

services:
  golinks:
    image: ghcr.io/yourusername/golinks:latest
    ports:
      - "80:8080"  # Expose on port 80
    volumes:
      - ./data:/app/data
    environment:
      # Restrict to VPN network
      - GOLINKS_IP_ALLOWLIST=10.8.0.0/24
      # Secure admin panel
      - GOLINKS_AUTH_USER=admin
      - GOLINKS_AUTH_PASS=secure-password-here
      # If behind reverse proxy
      - GOLINKS_TRUST_PROXY=true
      - RUST_LOG=info
    restart: always
```

### Systemd Service

```ini
# /etc/systemd/system/golinks.service
[Unit]
Description=GoLinks URL Shortener
After=network.target

[Service]
Type=simple
User=golinks
WorkingDirectory=/opt/golinks
ExecStart=/opt/golinks/golinks
Restart=always
Environment="DATABASE_URL=sqlite:/opt/golinks/data/golinks.db"
Environment="GOLINKS_HOST=127.0.0.1"
Environment="GOLINKS_PORT=8080"

[Install]
WantedBy=multi-user.target
```

### Reverse Proxy (Nginx)

```nginx
server {
    listen 80;
    server_name go.yourdomain.com;
    
    location / {
        proxy_pass http://localhost:8080;
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
    }
}
```

## Tips

1. **Common short names**: Use memorable, short names like:
   - `cal` → Calendar
   - `mail` → Email
   - `drive` → Cloud storage
   - `jira` → Project tracker
   - `gh` → GitHub

2. **Organize with prefixes**:
   - `doc/api` → API documentation
   - `doc/guide` → User guide
   - `proj/frontend` → Frontend repository
   - `proj/backend` → Backend repository

3. **Use the statistics**: The admin panel shows usage counts to help you identify rarely used links that can be cleaned up.

## Future Ideas

- [ ] Tracking of the most visited websites and suggestions into creation of go links for certain things
- [ ] Browser extension for seamless `go/` link support
- [ ] Categories/tags for organizing links
- [ ] Bulk operations in the admin panel

## Architecture

### Overview

GoLinks is built with a simple, efficient architecture:

```
┌─────────────┐     ┌──────────────┐     ┌─────────────┐
│   Browser   │────▶│  Web Server  │────▶│   SQLite    │
│             │     │  (Actix-web) │     │  Database   │
└─────────────┘     └──────────────┘     └─────────────┘
                            │
                            ▼
                    ┌──────────────┐
                    │  Admin UI    │
                    │   (HTML/JS)  │
                    └──────────────┘
```

### Components

1. **Web Server (Actix-web)**
   - High-performance async web framework
   - Handles HTTP requests and routing
   - Serves both API endpoints and static HTML

2. **Database (SQLite)**
   - Lightweight, embedded database
   - ACID compliant with full transaction support
   - Fast queries with proper indexing
   - Supports concurrent reads

3. **Admin Interface**
   - Single-page application embedded in Rust binary
   - Pure JavaScript (no framework dependencies)
   - Real-time search and filtering

### Request Flow

1. **Redirect Request** (`GET /{short}`)
   - Lookup in DashMap (microseconds)
   - Update usage statistics
   - Return 302 redirect or 404 page

2. **Admin Operations**
   - All CRUD operations through REST API
   - Automatic persistence to disk
   - In-memory cache updated instantly

### Directory Structure

```
golinks-rs/
├── Cargo.toml           # Rust dependencies and metadata
├── Cargo.lock           # Locked dependency versions
├── README.md            # This file
├── .env.example         # Environment configuration template
├── Dockerfile           # Docker build instructions
├── docker-compose.yml   # Docker Compose configuration
├── .dockerignore        # Docker ignore rules
├── golinks.db           # SQLite database (created at runtime)
└── src/
    ├── main.rs          # Application entry point
    ├── lib.rs           # Library exports
    ├── handlers.rs      # HTTP request handlers
    ├── models.rs        # Data models
    ├── db.rs            # Database operations
    └── admin.html       # Admin UI template
```

### Design Decisions

1. **Modular Architecture**: Separated into logical modules for maintainability
2. **SQLite Database**: Reliable, embedded database with ACID compliance
3. **Embedded UI**: Admin panel served directly from the binary
4. **Environment Config**: All settings configurable via environment variables
5. **Docker First**: Designed for easy containerized deployment

### Performance Characteristics

- **Startup Time**: < 100ms (including loading links from disk)
- **Redirect Latency**: < 1ms for cache hits
- **Memory Usage**: ~50MB base + ~1KB per link
- **Concurrent Requests**: Handles 10,000+ req/sec on modern hardware

## License

MIT