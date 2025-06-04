# GoLinks - Local URL Shortener

A fast, local GoLinks server written in Rust that allows you to create and manage short links that redirect to longer URLs. Similar to Google's internal go/ links, but running entirely on your local machine.

> Motto: keep it as simple as possible, so we can make normal people as productive as possible.

## Features

- 🚀 **Fast redirects** - Sub-millisecond redirects (< 100µs) using in-memory storage
- 💾 **Persistent storage** - Links are saved to disk and survive restarts
- 🎨 **Web UI** - Beautiful admin panel for managing links
- 📊 **Usage statistics** - Track click counts and last used timestamps
- 🔍 **Search functionality** - Quickly find links in the admin panel
- 📦 **Import/Export** - Backup and restore your links
- 🖥️ **Fully local** - No external dependencies, runs entirely on your machine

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

1. Build and run the server:
```bash
cargo run
```

2. The server will start on `http://localhost:8080`
3. Access the admin panel at `http://localhost:8080/_/admin`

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

## Data Storage

Links are stored in `golinks.json` in the same directory as the executable. This file is automatically created and updated as you add/modify links.

## Building for Production

```bash
cargo build --release
```

The optimized binary will be in `target/release/golinks`

## Advanced Usage

### Running on a Different Port

Modify the bind address in `src/main.rs`:
```rust
.bind("127.0.0.1:3000")?  // Change to your desired port
```

### Custom Data File Location

Change the data file path in `src/main.rs`:
```rust
let data_file = "/path/to/your/golinks.json".to_string();
```

### Making it Accessible Network-wide

Change the bind address to:
```rust
.bind("0.0.0.0:8080")?  // Accessible from your local network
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
│   Browser   │────▶│  Web Server  │────▶│  DashMap    │
│             │     │  (Actix-web) │     │ (In-Memory) │
└─────────────┘     └──────────────┘     └─────────────┘
                            │                     │
                            ▼                     ▼
                    ┌──────────────┐     ┌─────────────┐
                    │  Admin UI    │     │   JSON      │
                    │   (HTML/JS)  │     │  Storage    │
                    └──────────────┘     └─────────────┘
```

### Components

1. **Web Server (Actix-web)**
   - High-performance async web framework
   - Handles HTTP requests and routing
   - Serves both API endpoints and static HTML

2. **In-Memory Storage (DashMap)**
   - Thread-safe concurrent HashMap
   - Provides O(1) lookups for instant redirects
   - Automatically synced to disk on changes

3. **Persistence Layer**
   - Simple JSON file storage (`golinks.json`)
   - Loaded on startup, saved on every modification
   - Human-readable format for easy backup/editing

4. **Admin Interface**
   - Single-page application embedded in Rust binary
   - Pure JavaScript (no framework dependencies)
   - Real-time updates every 30 seconds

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
├── CLAUDE.md            # AI agent context (if exists)
├── .gitignore           # Git ignore rules
├── golinks.json         # Data storage (created at runtime)
└── src/
    ├── main.rs          # Entire application in single file
    └── lib.rs           # Empty library file (can be removed)
```

### Design Decisions

1. **Single File Architecture**: All code in `main.rs` for simplicity
2. **Embedded UI**: Admin panel HTML/CSS/JS embedded as string literals
3. **No Build Step**: No npm, webpack, or frontend tooling required
4. **Zero Config**: Works out of the box with sensible defaults
5. **Atomic Operations**: All updates are atomic with immediate persistence

### Performance Characteristics

- **Startup Time**: < 100ms (including loading links from disk)
- **Redirect Latency**: < 1ms for cache hits
- **Memory Usage**: ~50MB base + ~1KB per link
- **Concurrent Requests**: Handles 10,000+ req/sec on modern hardware

## License

MIT