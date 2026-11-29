# Spec Delta

## MODIFIED Requirements

### Requirement: Automated GHCR Container Image Publishing
The repository SHALL include a GitHub Actions workflow that builds the production Newtbook Docker image for `linux/amd64` and `linux/arm64` architectures and publishes it to `ghcr.io/newtbook/newtbook` with version- and architecture-relevant tags.

#### Scenario: Publishing latest image on main branch push
- **WHEN** commits are pushed to the `main` branch
- **THEN** GitHub Actions extracts the package version from `Cargo.toml`, builds `linux/amd64` and `linux/arm64` images, pushes multi-architecture manifest tags (`latest`, `<version>`, `v<version>`, `<major>.<minor>`, `main`, `sha-<sha>`), and tags each compiled platform image with `-amd64` and `-arm64` suffixes (e.g., `<version>-amd64`, `<version>-arm64`, `latest-amd64`, `latest-arm64`)

#### Scenario: Publishing versioned tags on release tag push
- **WHEN** a Git tag matching `v*` (e.g., `v0.1.0`) is pushed to the repository
- **THEN** GitHub Actions builds and pushes the multi-architecture Docker image tagged with the corresponding semantic version tags, `latest`, and `-amd64`/`-arm64` architecture-specific tags

#### Scenario: Pull request container build verification
- **WHEN** a pull request targeting `main` is opened or updated
- **THEN** GitHub Actions executes the Docker image build to verify container compilation without pushing tags to the registry
