# Proposal

## Why

Note-taking in markdown vaults (such as Obsidian) offers local ownership and portability, but lacks a clean, lightweight, self-hosted web interface that can run natively from any browser while maintaining full vault compatibility. Users need a solution that preserves their existing Obsidian structure, provides an Obsidian-like WYSIWYG editing experience on the web, automates Git synchronization safely with conflict resolution, and supports full-stack plugins for background data generation and custom visualizations.

## What Changes

- Initialize the **Newtbook** platform as a unified application: a high-performance Rust backend embedding a responsive Svelte + Vite web interface.
- Implement hierarchical configuration supporting global config (`~/.config/newtbook/config.yaml`) and vault-specific overrides (`<vault>/.newtbook/config.yaml`), leaving `.obsidian/` metadata untouched.
- Build an Obsidian-like Live Preview editor using CodeMirror 6 within Svelte, featuring markdown syntax decoration, wikilinks (`[[...]]`), and frontmatter handling.
- Build an automated yet safe Git sync engine: background fast-forward pulling, explicit user commit triggering automatic push, and a 2-pane conflict resolution UI with an editable merged preview.
- Implement an extensible full-stack plugin system in `~/.config/newtbook/plugins/` supporting client UI/editor hooks (custom markdown rendering, virtual pages like family tree visualizations) and server-side hooks (background data sync, external API access, selective auto-commit).

## Capabilities

### New Capabilities
- `notebook-management`: Configuration loading (`~/.config/newtbook/config.yaml` and `<vault>/.newtbook/`), vault listing, note file operations, and non-destructive coexistence with Obsidian structures.
- `editor-workspace`: Web-based Svelte interface with an Obsidian-feel CodeMirror 6 Live Preview markdown editor, file tree navigation, wikilinks, and frontmatter editing.
- `git-synchronization`: Optional per-vault Git operations including automatic background pull, explicit commit with automatic push, and a 2-pane conflict resolution interface with editable preview.
- `plugin-system`: Full-stack plugin engine supporting client-side editor/view extensions and server-side background tasks with external integrations and selective auto-commit control.

### Modified Capabilities

None (initial greenfield proposal).

## Impact

- **New Codebase**: Sets up the Rust backend crate (Axum, Tokio, git CLI integration, asset embedding) and the Svelte frontend application.
- **Filesystem**: Reads and creates configuration at `~/.config/newtbook/` and optional `.newtbook/` directories within user vaults.
- **Dependencies**: Introduces Rust dependencies (`axum`, `tokio`, `notify`, `serde_yaml`, `rust-embed`) and frontend npm packages (`svelte`, `vite`, `@codemirror/*`).
- **Compatibility**: Preserves Obsidian vault formats and `.obsidian/` folders completely intact.
