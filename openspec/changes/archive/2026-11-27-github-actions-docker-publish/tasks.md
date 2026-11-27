# Tasks

## 1. Configuration & Native Build Support

- [x] 1.1 Update `ConfigManager` in `src/config.rs` to resolve `NEWTBOOK_CONFIG_DIR`, mounted `/data/config`, and `~/.config/newtbook` fallback, and verify unit tests pass with `cargo test --lib`
- [x] 1.2 Add `build.rs` to automatically build `frontend/dist` via `npm` when missing on native source checkouts while skipping when prebuilt assets exist, and verify `cargo check` and `cargo test` succeed

## 2. Docker & GitHub Actions Pipeline

- [x] 2.1 Update `Dockerfile` to copy `frontend/package-lock.json` for deterministic `npm ci` and copy `build.rs` into the backend builder stage, and verify `docker build` succeeds locally
- [x] 2.2 Create `.github/workflows/docker.yml` to build `linux/amd64` and `linux/arm64` images and publish `ghcr.io/newtbook/newtbook:latest` and version tags on `main`/`v*` pushes (and build-only on PRs), verifying workflow YAML validity
- [x] 2.3 Align `docker-compose.yml` and `README.md` with `ghcr.io/newtbook/newtbook:latest` and `/data/config` volume mount conventions documented in `../newtbook-site`, and verify container startup serves the web UI on port 8080

## Workflow follow-up

- Sync delta specs and archive `github-actions-docker-publish` once verified.
- Commit with `dsample@users.noreply.github.com`, push to `github.com/newtbook/newtbook`, and verify the GitHub Actions Docker workflow run.
