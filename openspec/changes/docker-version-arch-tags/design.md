# Design

## Context

`.github/workflows/docker.yml` builds `linux/amd64` and `linux/arm64` images in parallel on native runners (`ubuntu-latest` and `ubuntu-24.04-arm`), pushes each image by digest, and merges them in a `merge` job using `docker buildx imagetools create`.

## Decisions

### 1. Version Extraction from `Cargo.toml`
- Read `[package].version` from `Cargo.toml` in the `build` job using `python3` (`tomllib`), exposing `version` and `major_minor` as job outputs.
- On `main` branch pushes (or `workflow_dispatch`), include `<version>`, `v<version>`, and `<major>.<minor>` alongside `latest`, branch ref, and `sha-<sha>`.
- On `v*` Git tag pushes, `docker/metadata-action` continues to emit semver tags from the Git tag, deduplicated with any Cargo version tags.
- Include `org.opencontainers.image.version=<version>` in OCI labels for both per-arch images and the manifest index.

### 2. Architecture-Specific Tags (`-amd64`, `-arm64`)
- Preserve the architecture identifier (`amd64`, `arm64`) in the uploaded digest artifact filenames (`<arch>_<digest>`).
- In the `merge` job:
  1. Create the multi-architecture manifest list for all base tags (e.g. `latest`, `0.1.0`, `v0.1.0`, `0.1`, `main`, `sha-<sha>`).
  2. For each architecture (`amd64`, `arm64`), tag its specific image digest with `<tag>-<arch>` for every base tag (e.g. `0.1.0-amd64`, `0.1.0-arm64`, `latest-amd64`, `latest-arm64`).
