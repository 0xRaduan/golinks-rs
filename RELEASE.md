# Release Guide for GoLinks

This document outlines the process for releasing new versions of GoLinks, including building binaries, creating Docker images, and publishing to GitHub Container Registry.

## Release Checklist

- [ ] Update version in `Cargo.toml`
- [ ] Update CHANGELOG (if exists)
- [ ] Run tests: `cargo test`
- [ ] Run benchmarks: `cargo bench`
- [ ] Build release binary: `cargo build --release`
- [ ] Create git tag: `git tag v1.0.0`
- [ ] Push tag: `git push origin v1.0.0`
- [ ] Build and push Docker image to GHCR
- [ ] Create GitHub release with binaries
- [ ] Update documentation if needed

## Docker Publishing with GitHub Container Registry

GitHub Container Registry (ghcr.io) is free for public repositories with no limits.

### Manual Publishing

```bash
# 1. Create Personal Access Token (PAT)
# Go to: GitHub Settings → Developer settings → Personal access tokens → Tokens (classic)
# Required permissions: write:packages, read:packages, delete:packages (optional)

# 2. Login to GHCR
echo "YOUR_PAT" | docker login ghcr.io -u YOUR_GITHUB_USERNAME --password-stdin

# 3. Build with GHCR tag
docker build -t ghcr.io/YOUR_GITHUB_USERNAME/golinks:latest .
docker build -t ghcr.io/YOUR_GITHUB_USERNAME/golinks:v1.0.0 .

# 4. Push to GHCR
docker push ghcr.io/YOUR_GITHUB_USERNAME/golinks:latest
docker push ghcr.io/YOUR_GITHUB_USERNAME/golinks:v1.0.0
```

### Automated Publishing with GitHub Actions

Create `.github/workflows/docker-publish.yml`:

```yaml
name: Build and Push Docker Image

on:
  push:
    branches: [ main, master ]
    tags: [ 'v*' ]
  pull_request:
    branches: [ main, master ]

env:
  REGISTRY: ghcr.io
  IMAGE_NAME: ${{ github.repository }}

jobs:
  build:
    runs-on: ubuntu-latest
    permissions:
      contents: read
      packages: write

    steps:
      - name: Checkout repository
        uses: actions/checkout@v4

      - name: Log in to Container Registry
        uses: docker/login-action@v3
        with:
          registry: ${{ env.REGISTRY }}
          username: ${{ github.actor }}
          password: ${{ secrets.GITHUB_TOKEN }}

      - name: Extract metadata
        id: meta
        uses: docker/metadata-action@v5
        with:
          images: ${{ env.REGISTRY }}/${{ env.IMAGE_NAME }}
          tags: |
            type=ref,event=branch
            type=ref,event=pr
            type=semver,pattern={{version}}
            type=semver,pattern={{major}}.{{minor}}
            type=raw,value=latest,enable={{is_default_branch}}

      - name: Build and push Docker image
        uses: docker/build-push-action@v5
        with:
          context: .
          push: true
          tags: ${{ steps.meta.outputs.tags }}
          labels: ${{ steps.meta.outputs.labels }}
```

This workflow will automatically:
- Build and push on every push to main/master
- Create version tags when you push git tags (e.g., `v1.0.0`)
- Label pull request builds


## Binary Releases with GitHub Releases

1. Build binaries for multiple platforms:
```bash
# Linux x86_64
cargo build --release --target x86_64-unknown-linux-gnu

# macOS x86_64
cargo build --release --target x86_64-apple-darwin

# macOS ARM64 (Apple Silicon)
cargo build --release --target aarch64-apple-darwin

# Windows
cargo build --release --target x86_64-pc-windows-msvc
```

2. Create GitHub release:
   - Go to your repo → Releases → Create new release
   - Choose your tag (e.g., `v1.0.0`)
   - Upload the compiled binaries
   - Add release notes


## Version Numbering

Follow Semantic Versioning (SemVer):
- MAJOR version for incompatible API changes
- MINOR version for backwards-compatible functionality
- PATCH version for backwards-compatible bug fixes

Example: `v1.2.3` where:
- 1 = Major version
- 2 = Minor version  
- 3 = Patch version

## Post-Release

1. Update README.md with new version if needed
2. Announce release (if applicable):
   - GitHub Discussions
   - Reddit (r/rust, r/selfhosted)
   - Hacker News
   - Twitter/Mastodon
3. Monitor issues for any problems
4. Thank contributors