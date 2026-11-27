# Container Distribution Specification

## Purpose

Defines automated container image building, multi-architecture GitHub Container Registry (`ghcr.io/newtbook/newtbook`) publishing, and native source build asset orchestration so documented Docker and Cargo deployment workflows work out of the box.

## ADDED Requirements

### Requirement: Automated GHCR Container Image Publishing
The repository SHALL include a GitHub Actions workflow that builds the production Newtbook Docker image for `linux/amd64` and `linux/arm64` architectures and publishes it to `ghcr.io/newtbook/newtbook`.

#### Scenario: Publishing latest image on main branch push
- **WHEN** commits are pushed to the `main` branch
- **THEN** GitHub Actions builds the multi-architecture Docker image from `Dockerfile` and pushes `ghcr.io/newtbook/newtbook:latest` (along with branch/SHA metadata tags and OCI repository source labels) to GitHub Container Registry

#### Scenario: Publishing versioned tags on release tag push
- **WHEN** a Git tag matching `v*` (e.g., `v0.1.0`) is pushed to the repository
- **THEN** GitHub Actions builds and pushes the multi-architecture Docker image tagged with the corresponding semantic version tags and `latest`

#### Scenario: Pull request container build verification
- **WHEN** a pull request targeting `main` is opened or updated
- **THEN** GitHub Actions executes the Docker image build to verify container compilation without pushing tags to the registry

### Requirement: Native Cargo Frontend Asset Build Orchestration
The Cargo build process SHALL ensure compiled frontend assets exist in `frontend/dist/` prior to `rust-embed` compilation so a fresh repository clone can be built and run directly via `cargo run --release` or `cargo build --release`.

#### Scenario: Fresh clone native build without prebuilt dist
- **WHEN** a developer clones the repository (where `frontend/dist/` is absent) and runs `cargo build --release` or `cargo run --release` with Node.js and `npm` installed
- **THEN** `build.rs` installs frontend dependencies if needed and runs `npm run build` in `frontend/` before Rust embeds `frontend/dist/`

#### Scenario: Prebuilt frontend assets inside multi-stage Docker build
- **WHEN** `cargo build --release` executes inside the Rust builder container stage where `frontend/dist/index.html` was already copied from the Node frontend builder stage
- **THEN** `build.rs` detects the prebuilt `frontend/dist/index.html` and completes without invoking `npm`
