# Design

## Context

See `proposal.md` for motivation. The marketing and documentation website (`../newtbook-site`) documents two primary installation paths:
1. **Docker Compose**: Pulling `ghcr.io/newtbook/newtbook:latest` with `- ./notebooks:/data/notebooks`, `- ./config:/data/config`, port `8080:8080`, and `RUST_LOG=info`.
2. **Native Rust Build**: Running `git clone https://github.com/newtbook/newtbook.git && cd newtbook && cargo run --release`.

Currently:
- No `.github/workflows/` pipeline exists in `newtbook/newtbook` to build and publish `ghcr.io/newtbook/newtbook:latest`.
- `ConfigManager::new(None)` in `src/config.rs` unconditionally resolves `dirs::config_dir()/newtbook` (`/root/.config/newtbook` in Docker), ignoring `/data/config` unless manually symlinked.
- `rust-embed` requires `frontend/dist/` at compile time, which is gitignored, causing `cargo run --release` on a clean checkout to fail unless the user manually builds `frontend/` first.

## Goals / Non-Goals

**Goals:**
- Publish multi-arch (`linux/amd64`, `linux/arm64`) images to `ghcr.io/newtbook/newtbook` using native GitHub-hosted runners (`ubuntu-latest` and `ubuntu-24.04-arm`) for fast CI builds without slow QEMU emulation of Rust release builds.
- Support `/data/config` and `NEWTBOOK_CONFIG_DIR` seamlessly while preserving backward compatibility with `~/.config/newtbook` (including `/root/.config/newtbook`).
- Automatically build `frontend/dist/` via `build.rs` when compiling from a fresh git checkout while skipping `npm` in Docker's Rust builder stage where `frontend/dist/` is already copied in.

**Non-Goals:**
- Publishing native OS binaries or Homebrew/apt packages (out of scope for this change).
- Changing runtime HTTP endpoints or note storage formats.

## Decisions

### 1. Multi-Arch Native Runner Matrix + Manifest Merge in GitHub Actions
- **Choice**: Use a 2-runner build matrix (`ubuntu-latest` for `linux/amd64` and `ubuntu-24.04-arm` for `linux/arm64`) pushing by digest on `main`/`v*` events, followed by a `merge` job using `docker/metadata-action@v5` and `docker buildx imagetools create` to publish unified multi-arch tags (`latest`, semver tags, and `sha-<short>`). On `pull_request`, build the image without pushing.
- **Rationale**: Compiling Rust (`axum`, `tokio`, `serde`) in `--release` mode under QEMU `arm64` emulation routinely takes 25–45 minutes on CI runners, whereas native `ubuntu-24.04-arm` + GitHub Actions BuildKit cache (`type=gha`) completes in ~3–5 minutes.
- **Alternatives considered**:
  - *Single-job QEMU `platforms: linux/amd64,linux/arm64`*: Simpler YAML, ~10x slower ARM64 Rust compilation.
  - *`linux/amd64` only*: Breaks `docker compose up -d` on Apple Silicon laptops and Raspberry Pi / ARM cloud servers advertised on the site.

### 2. Config Directory Precedence in `ConfigManager`
- **Choice**: Resolve config directory in `ConfigManager::resolve_default_config_dir()` with order:
  1. `NEWTBOOK_CONFIG_DIR` environment variable (if set and non-empty).
  2. `/data/config` if that directory exists on disk (and `/root/.config/newtbook/config.yaml` does not already exist, preserving backward compatibility for existing `/root/.config/newtbook` mounts). Note: `Dockerfile` will NOT pre-create `/data/config` so `/data/config` only exists when mounted by the user (e.g. `- ./config:/data/config`)!
  3. `dirs::config_dir()?.join("newtbook")` (`~/.config/newtbook`).
- **Rationale**: Ensures both `- ./config:/data/config` (website docs) and `- ./config:/root/.config/newtbook` (legacy compose mounts) work automatically without breaking native `~/.config/newtbook` users.

### 3. Conditional `build.rs` Frontend Build
- **Choice**: Add `build.rs` that watches `frontend/src`, `frontend/public`, `frontend/index.html`, and `frontend/package.json`. If `frontend/dist/index.html` does not exist and `frontend/package.json` exists, run `npm ci` (if `frontend/node_modules` is missing) and `npm run build` in `frontend/`. If `frontend/dist/index.html` already exists (such as in `Dockerfile` Stage 2 where `frontend/package.json` is not copied and `frontend/dist` is copied from Stage 1), exit immediately with success.
- **Rationale**: Makes `git clone && cargo run --release` work out of the box while keeping Stage 2 of `Dockerfile` slim (no Node.js installation needed in `rust:1-slim-bookworm`).

## Risks / Trade-offs

- **[Risk]** GHCR package visibility defaults on first push in an organization → **Mitigation**: Set `org.opencontainers.image.source=https://github.com/newtbook/newtbook` label via `docker/metadata-action` so GHCR links the package to the public repository, and verify package pullability once the workflow completes.
- **[Risk]** `npm ci` requires `package-lock.json` in `Dockerfile` Stage 1 → **Mitigation**: Copy both `frontend/package.json` and `frontend/package-lock.json` in `Dockerfile` Stage 1 before running `npm ci`.
