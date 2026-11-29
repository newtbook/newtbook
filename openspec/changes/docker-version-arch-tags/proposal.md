# Proposal

## Why

Currently, `.github/workflows/docker.yml` only produces semantic version tags when a `v*` Git tag is pushed, and only tags the combined multi-architecture manifest list (`latest`, `main`, `sha-<sha>`). As a result, regular `main` branch builds do not reflect the crate version in `Cargo.toml` (e.g. `0.1.0`), and the underlying `linux/amd64` and `linux/arm64` images remain untagged in GitHub Container Registry.

## What Changes

- Extract the package version from `Cargo.toml` during the Docker CI workflow and include version-based tags (`<version>`, `v<version>`, `<major>.<minor>`) on `main` branch builds as well as `v*` release tag builds.
- Tag each compiled platform image with architecture-suffixed tags (`<tag>-amd64` and `<tag>-arm64`) alongside the multi-architecture manifest list tags (`latest`, `<version>`, `v<version>`, `<major>.<minor>`, `<branch>`, `sha-<sha>`).
- Set the `org.opencontainers.image.version` OCI label on both per-architecture images and the multi-architecture manifest index.

## Capabilities

### New Capabilities
<!-- None -->

### Modified Capabilities
- `container-distribution`: Publish Cargo-versioned and architecture-specific GHCR container tags (`-amd64`, `-arm64`) alongside multi-architecture manifest tags.

## Impact

- Modifies `.github/workflows/docker.yml`.
- Updates `openspec/specs/container-distribution/spec.md` when synced/archived.
