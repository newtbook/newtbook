# Design

## Context

Newtbook provides a full-featured Obsidian-compatible notebook server with a Svelte + CodeMirror 6 frontend, an Axum Rust backend, and offline-first local asset architecture. Currently, new installations start with either an empty vault or a minimal single-line placeholder note. To effectively showcase Newtbook's capabilities to users and provide a reproducible environment for visual and integration testing, we need an organized, multi-note example vault containing realistic notes, interactive checklists, cross-note wikilinks, local vector and raster media embeds, multi-language code highlighting, and YAML frontmatter.

## Goals / Non-Goals

**Goals:**
- Create an organized example notebook vault located at `notebooks/Showcase/` with realistic, cross-linked notes.
- Include a `.newtbook/config.yaml` that exercises per-vault settings (`name`, `default_note`, `git`).
- Cover all core features: typography (H1-H6, bold, italic, strikethrough, blockquote, hr), interactive tasks (`- [ ]`, `- [x]`), wikilinks, local media (`assets/newtbook-logo.svg`), syntax-highlighted codeblocks, and YAML frontmatter.
- Update instance initialization in `src/config.rs` to register the Showcase vault whenever fresh storage is initialized.

**Non-Goals:**
- External network-dependent media embeds (all assets must remain 100% local/offline).
- Proprietary or non-standard file formats (all notes must remain pure standard Markdown and Obsidian-compatible).

## Decisions

### 1. Vault Directory Structure
The showcase vault will be structured as follows:
```text
notebooks/Showcase/
├── .newtbook/
│   └── config.yaml                     # Vault override: title and default_note
├── assets/
│   ├── newtbook-logo.svg               # Local vector graphic
│   └── newtbook-logo.png               # Local raster image
├── 00 - Start Here.md                  # Landing page & interactive table of contents
├── 01 - Typography & Styling.md        # Headings, bold, italic, code pills, blockquotes
├── 02 - Interactive Tasks.md           # Checklists and workflow tracking
├── 03 - Wikilinks & Knowledge Graph.md # Cross-note navigation and aliases
├── 04 - Code & Highlighting.md         # Rust, TypeScript, Python, Shell codeblocks
├── 05 - Media & Attachments.md         # Local image embeds and figures
├── 06 - Frontmatter & Metadata.md      # Rich YAML attributes and tags
├── Reference/
│   ├── Markdown Cheat Sheet.md         # Quick syntax guide
│   └── Keyboard Shortcuts.md           # Editor navigation tips
└── Plugins/
    └── Custom Codeblocks.md            # Demonstrating plugin codeblock widgets
```
*Rationale*: A numbered prefix order provides a clear guided tour while subdirectories (`Reference/`, `Plugins/`) verify sidebar folder collapsing and path traversal.

### 2. Local Media Embedding
*Decision*: Notes in `notebooks/Showcase/` will reference media using standard Markdown image syntax pointing to `assets/newtbook-logo.svg` and `assets/newtbook-logo.png`.
*Rationale*: This exercises Newtbook's local asset serving and verifies offline rendering without external dependencies.

### 3. Backend Provisioning Integration
*Decision*: In `src/config.rs`, when initializing a fresh server configuration or Docker mount where `/data/notebooks` exists and has no configured vaults, auto-seed the `Showcase` vault alongside `Default`.
*Rationale*: Guarantees that first-time users running `docker compose up` immediately land on the interactive showcase.

### 4. Plugin-Contributed Showcase Pages
*Decision*: When plugins are installed in the plugins directory (`~/.config/newtbook/plugins/<plugin_id>/`), the system enables them to contribute pages to the showcase notebook:
- **Static Templates**: If an installed plugin directory includes a `showcase/` folder (or declares notes in `manifest.json`), Newtbook synchronizes these notes into `notebooks/Showcase/Plugins/<plugin_id>/` upon vault resolution or startup.
- **Dynamic Worker Generation**: A plugin's server-side background worker (invoked with `NEWTBOOK_VAULT_PATH`) can generate or asynchronously update pages within `Plugins/` (e.g., dynamic statistics, graphs, or visualizers).
- **Sample Showcase Plugin**: Provide an example installed plugin in the configuration directory demonstrating a contributed showcase note and custom codeblock renderer.
*Rationale*: Enables third-party extensions to be immediately discoverable and self-documenting inside the showcase notebook without manual copying by the user.

## Risks / Trade-offs

- **[Risk] Media routing within vaults** → *Mitigation*: Ensure backend static asset handler or note asset API properly serves vault-relative files (e.g. `/api/notebooks/:id/notes/assets/...` or public asset fallback).
- **[Risk] File permissions in Docker container** → *Mitigation*: Store showcase template notes within the repository and copy them into the mounted volume if absent, preserving read/write access for the user.
