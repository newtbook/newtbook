# Proposal

## Why

The official website and deployment documentation (`newtbook.github.io`) instruct users to self-host Newtbook via Docker Compose pulling `ghcr.io/newtbook/newtbook:latest` with `/data/notebooks` and `/data/config` volume mounts, or natively via `git clone` followed by `cargo run --release`. Adding an automated GitHub Actions container build-and-publish pipeline alongside `/data/config` directory resolution and automatic frontend compilation ensures every documented deployment path works out of the box.

## What Changes

- Add a GitHub Actions workflow (`.github/workflows/docker.yml`) that builds multi-architecture (`linux/amd64` and `linux/arm64`) container images and publishes `ghcr.io/newtbook/newtbook:latest` (as well as semantic version and commit SHA tags) to GitHub Container Registry on `main` pushes and `v*` release tags, while validating Docker builds without pushing on pull requests.
- Enhance configuration directory resolution in `src/config.rs` (`ConfigManager::new`) to honor `NEWTBOOK_CONFIG_DIR` and detect containerized `/data/config` volume mounts before falling back to `~/.config/newtbook`, aligning with the `docker-compose.yml` snippet documented on the website.
- Add a Cargo build script (`build.rs`) and update `Dockerfile` / `docker-compose.yml` / `README.md` so fresh source checkouts automatically build `frontend/dist` during `cargo build` or `cargo run --release` when prebuilt assets are absent, while keeping multi-stage Docker builds fast and deterministic.

## Capabilities

### New Capabilities
- `container-distribution`: Automated multi-architecture container image builds, GitHub Container Registry (`ghcr.io/newtbook/newtbook`) publishing, and native `cargo` frontend asset build orchestration.

### Modified Capabilities
- `notebook-management`: Extends global configuration directory discovery to support `NEWTBOOK_CONFIG_DIR` and `/data/config` container volume mounts alongside `~/.config/newtbook`.

## Impact

- **CI/CD**: Introduces `.github/workflows/docker.yml` publishing public container images to `ghcr.io/newtbook/newtbook`.
- **Backend Configuration**: Updates `ConfigManager::new` in `src/config.rs` with unit tests covering environment variable, `/data/config`, and user config fallbacks.
- **Build & Container Tooling**: Adds `build.rs`, refines `Dockerfile` (`npm ci` and `build.rs` support), and aligns `docker-compose.yml` and `README.md` with `ghcr.io/newtbook/newtbook:latest` and `/data/config`.
