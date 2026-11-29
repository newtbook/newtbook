# Tasks

## 1. Workflow Updates

- [x] 1.1 Update `.github/workflows/docker.yml` `build` job to extract `[package].version` from `Cargo.toml`, set `org.opencontainers.image.version`, and include `matrix.arch` in the exported digest artifact.
- [x] 1.2 Update `.github/workflows/docker.yml` `merge` job to generate Cargo version tags on `main` builds and publish both multi-arch manifest tags and per-architecture `-amd64` / `-arm64` tags.

## 2. Validation & Verification

- [x] 2.1 Validate the OpenSpec change with `openspec validate docker-version-arch-tags --strict`.
- [x] 2.2 Validate `.github/workflows/docker.yml` syntax and tag generation logic locally, then commit and push to `origin/main` and verify the GitHub Actions run succeeds.
