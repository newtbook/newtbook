# Proposal

## Why

The initial Newtbook mascot logo (`logo.svg` / `newtbook-logo.svg` and PNG exports) included external feathery gill branches resembling an axolotl rather than a smooth-headed newt. Updating the main application, README, and Showcase vault assets to match the new smooth-headed newt mascot keeps branding consistent across the app, GitHub organization, and documentation website.

## What Changes

- Replace `assets/newtbook-logo.svg` and `assets/newtbook-logo.png` with the smooth-headed newt logo, and add `assets/newtbook-corner.svg` and `assets/newtbook-peek.svg` to the brand assets directory.
- Replace `frontend/public/logo.svg` and `frontend/public/logo.png` (used by the top app bar, browser favicon, and embedded `/logo.*` routes) and rebuild `frontend/dist/`.
- Replace `notebooks/Showcase/assets/newtbook-logo.svg` and `notebooks/Showcase/assets/newtbook-logo.png` in the Showcase vault.

## Capabilities

### New Capabilities
<!-- None -->

### Modified Capabilities
- `example-notebook`: Update bundled Showcase media assets to use the smooth-headed newt mascot logo.

## Impact

- Updates static branding assets in `assets/`, `frontend/public/`, and `notebooks/Showcase/assets/`.
- Rebuilds `frontend/dist/` so `rust-embed` packages the updated assets into the standalone Rust executable.
