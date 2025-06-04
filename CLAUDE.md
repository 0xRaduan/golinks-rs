# GoLinks Project Context for AI Agents

## Project Overview

GoLinks is a local URL shortener service written in Rust, similar to Google's internal `go/` links system. It allows users to create short, memorable links that redirect to longer URLs.

## Key Features

- **Local-first**: Runs entirely on localhost, no cloud dependencies
- **Web UI**: Admin panel at `http://localhost:8080/_/admin` for managing links
- **API-driven**: Full REST API for programmatic access
- **Fast redirects**: In-memory storage with O(1) lookup times
- **Persistent**: Links saved to `golinks.json` file
- **Statistics**: Tracks usage count and last access time

## Architecture Summary

- **Single binary**: Everything compiled into one executable
- **Web framework**: Actix-web for high-performance async HTTP
- **Storage**: DashMap (concurrent HashMap) for in-memory storage
- **UI**: Embedded HTML/CSS/JS in the binary (no separate frontend build)
- **Data format**: JSON file for persistence

## Code Structure

```
src/
├── main.rs    # Contains entire application (web server, API, storage, UI)
└── lib.rs     # Empty, can be removed
```

The entire application is intentionally kept in a single file (`main.rs`) for simplicity.

## Key Components in main.rs

1. **Data Models**:
   - `GoLink`: Main struct with short name, URL, timestamps, usage count
   - `GoLinkRequest`: API request struct for creating/updating links
   - `AppState`: Shared application state with DashMap and file path

2. **API Endpoints**:
   - `GET /{short}` - Redirect to full URL
   - `GET /_/admin` - Admin panel UI
   - `GET /_/api/links` - List all links
   - `POST /_/api/links` - Create new link
   - `PUT /_/api/links/{short}` - Update existing link
   - `DELETE /_/api/links/{short}` - Delete link
   - `GET /_/api/export` - Export all links as JSON
   - `POST /_/api/import` - Import links from JSON

3. **Admin UI**:
   - Embedded as a string literal in `admin_panel()` function
   - Pure HTML/CSS/JavaScript, no framework dependencies
   - Auto-refreshes every 30 seconds
   - Search, edit, delete, import/export functionality

## Common Tasks

### Running the Server
```bash
cargo run
# Server starts at http://localhost:8080
# Admin panel at http://localhost:8080/_/admin
```

### Building for Production
```bash
cargo build --release
# Binary at target/release/golinks
```

### Testing API
```bash
# Create a link
curl -X POST http://localhost:8080/_/api/links \
  -H "Content-Type: application/json" \
  -d '{"short":"gh","url":"https://github.com"}'

# Use the link
curl -L http://localhost:8080/gh  # Redirects to GitHub
```

## Important Notes

1. **Data File**: `golinks.json` is created automatically in the working directory
2. **Port**: Default is 8080, hardcoded in main.rs
3. **No Authentication**: Currently no auth, suitable for local/trusted networks only
4. **Thread Safety**: DashMap handles concurrent access automatically
5. **Error Handling**: Most errors are logged but don't crash the server

## Future Improvements (Not Yet Implemented)

- Browser extension for `go/` URL interception
- Categories/tags for organizing links
- Bulk operations in admin panel
- Authentication/authorization
- Analytics dashboard
- Configurable port via CLI args or env vars

## Dependencies

Main dependencies from Cargo.toml:
- `actix-web`: Web framework
- `dashmap`: Concurrent HashMap
- `serde`/`serde_json`: JSON serialization
- `chrono`: Timestamp handling
- `tokio`: Async runtime
- `env_logger`: Logging

## Development Tips

- All code changes go in `src/main.rs`
- Admin UI changes require updating the HTML string in `admin_panel()`
- No separate frontend build process needed
- Use `cargo watch -x run` for auto-restart during development
- Logs are printed to stdout with `env_logger`

## Testing

Currently no automated tests. To add tests:
1. Move core logic to lib.rs or separate modules
2. Add unit tests for data structures and business logic
3. Use `actix-web::test` for integration tests

## Deployment

For production deployment:
1. Build release binary: `cargo build --release`
2. Copy binary to server
3. Run with systemd service or supervisor
4. Consider reverse proxy (nginx) for HTTPS
5. Backup `golinks.json` regularly

## Marketing & Launch

See `marketing.md` for:
- Competitive analysis of existing GoLinks implementations
- Target audience identification
- Detailed launch strategy across multiple platforms
- Key messaging and positioning
- Success metrics and post-launch plans