# Design

## Context

Newtbook embeds `frontend/dist/` directly into the Rust binary via `rust-embed` and serves `/logo.svg` and `/logo.png` offline for the app header, favicon, and Showcase notebook media notes.

## Decisions

### 1. Asset Synchronization Across Repository Surfaces
- Copy `newtbook-logo.svg` and `newtbook-logo.png` (`512x512` transparent RGBA) to `assets/`, `frontend/public/logo.{svg,png}`, and `notebooks/Showcase/assets/newtbook-logo.{svg,png}`.
- Include `newtbook-corner.svg` and `newtbook-peek.svg` in `assets/` so all three canonical vector poses live in the main repository.
- Run `npm run build` in `frontend/` followed by `cargo test` to verify embedded asset serving end-to-end.
