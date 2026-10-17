# Design

## Context

Newtbook is a greenfield project combining a Rust web server backend with an embedded Svelte frontend. The core constraints are:
1. Complete fidelity with existing Obsidian vaults (Markdown, YAML frontmatter, wikilinks, `.obsidian/` non-interference).
2. Frictionless, conflict-safe Git synchronization across devices.
3. Extensible full-stack plugin architecture supporting UI enhancements and background data processing.
4. Single-binary distribution model for effortless local execution.

See `proposal.md` for broader background and motivation.

## Goals / Non-Goals

**Goals:**
- Package the entire web application inside a single executable using `rust-embed`.
- Deliver an Obsidian-like WYSIWYG Live Preview editor using CodeMirror 6 within Svelte.
- Support hierarchical configuration: `~/.config/newtbook/config.yaml` for global settings and `<vault>/.newtbook/config.yaml` for vault overrides.
- Provide automatic background fast-forward pulling and manual commit with automatic push.
- Implement an interactive two-pane conflict resolution view with an editable preview pane.
- Provide a full-stack plugin engine allowing client UI hooks and server-side background automation with selective auto-commit.

**Non-Goals:**
- Full emulation of Obsidian's entire internal Electron/Node API surface on day one (a clean Newtbook plugin API is prioritized, with compatibility shims for core codeblock/markdown processors).
- Multi-user authenticated tenancy (designed as a personal workstation/local server app).
- Native mobile builds (the web UI will be responsive for mobile browser access).

## Decisions

### 1. Backend Framework: Axum on Tokio
- **Choice**: Axum (v0.7+) with Tokio asynchronous runtime.
- **Rationale**: Axum integrates cleanly with the Tower ecosystem, provides WebSocket support for file watching and sync events, and compiles fast with minimal dependencies.
- **Alternatives considered**: Actix-web (heavier, less idiomatic Tower integration), Rocket (less flexible async ecosystem).

### 2. Git Engine: CLI Subprocess Wrapper (`tokio::process::Command`)
- **Choice**: Execute standard `git` CLI commands asynchronously rather than linking against `libgit2` (via `git2-rs`).
- **Rationale**: CLI execution automatically inherits the user's `~/.ssh/config`, `ssh-agent`, system credential helpers (e.g. GitHub CLI, 1Password), and GPG signing without needing custom transport and auth configuration. It also exposes standard merge markers and diff outputs directly.
- **Alternatives considered**: `git2-rs` (lacks seamless SSH agent and credential helper support out of the box).

### 3. Frontend Architecture: Svelte (Vite + TypeScript)
- **Choice**: Svelte with Vite and TypeScript.
- **Rationale**: Svelte compiles down to minimal, reactive vanilla JavaScript without a virtual DOM layer. This eliminates re-render conflicts with CodeMirror 6's internal state and provides lightning-fast note transitions and low bundle overhead.
- **Alternatives considered**: React (heavier bundle, VDOM reconciliation often fights with CodeMirror 6 view state), SolidJS (smaller editor plugin ecosystem).

### 4. Editor Implementation: CodeMirror 6 Live Preview
- **Choice**: CodeMirror 6 with custom ViewPlugins, decorations, and widgets.
- **Rationale**: CodeMirror 6 is the same foundational engine used by Obsidian for Live Preview. Raw Markdown remains the authoritative text format, avoiding AST-to-markdown serialization discrepancies common in rich-text editors like TipTap/ProseMirror.
- **Alternatives considered**: TipTap / ProseMirror (HTML-centric document model that mutates markdown whitespace and formatting).

### 5. Conflict Resolution: Two-Pane ("Ours" vs "Theirs") with Editable Preview
- **Choice**: Side-by-side comparison of local ("Ours") and incoming ("Theirs") changes with one-click block adoption, paired with an editable CodeMirror preview below for fine-tuning.
- **Rationale**: 3-pane views ("Base", "Ours", "Theirs") are often overwhelming for note-takers. A 2-pane view with a live merged preview gives clarity and control without cognitive overload.

### 6. Full-Stack Plugin Architecture
- **Choice**: 
  - Client plugins loaded dynamically via ES module imports into the Svelte application, exposing hooks for CodeMirror extensions, custom codeblock renderers, and virtual views.
  - Server plugins executing in an embedded sandboxed runtime (or subprocess runner) with an injected Host API (`vault`, `git`, `http`, `scheduler`), allowing background note generation and selective auto-commit flags (`git.commitAndPush`).
- **Alternatives considered**: Client-only plugins (cannot perform background fetching or schedule tasks while the browser is closed).

## Architecture Diagram

```
+--------------------------------------------------------------------------+
|                         NEWTBOOK ARCHITECTURE                            |
+--------------------------------------------------------------------------+

  CONFIG LAYER:
    ~/.config/newtbook/config.yaml       <vault>/.newtbook/config.yaml
                 \                                     /
                  +-----------------+-----------------+
                                    |
                                    v
  RUST BACKEND:
    +-------------------------------------------------------------------+
    | Axum Web Server & WebSocket Hub                                   |
    |  - Static Assets (rust-embed)                                     |
    |  - Vault REST API (notes, folders, frontmatter)                   |
    |  - Git Manager (status, pull, commit, push, conflict diff)        |
    |  - File Watcher (notify crate)                                    |
    |  - Plugin Host (Server-side background tasks & scheduler)         |
    +-------------------------------------------------------------------+
                                    |
                          REST & WebSockets
                                    |
                                    v
  SVELTE FRONTEND:
    +-------------------------------------------------------------------+
    | App Shell & Layout                                                |
    |  - Notebook Switcher & Vault File Tree                            |
    |  - CodeMirror 6 Live Preview (Wikilinks, Frontmatter, Embeds)     |
    |  - Git Sync Status Bar & Commit Trigger                           |
    |  - 2-Pane Conflict Resolver with Editable Merged Preview          |
    |  - Plugin UI Registry (Codeblock renderers & custom views)        |
    +-------------------------------------------------------------------+
```

## Risks / Trade-offs

- **[Risk] Remote divergence while editing notes** → **Mitigation**: When auto-push fails due to non-fast-forward status, the system runs an auto-fetch and checks for merge conflicts. If clean, it completes the merge and pushes; if conflicting, it suspends auto-sync and displays the Conflict Resolution view.
- **[Risk] Background plugin modifies a note currently being edited** → **Mitigation**: Server sends WebSocket file-update events with timestamps/hashes. The editor detects concurrent modifications and prompts before overwriting.
- **[Risk] Corrupting Obsidian configuration** → **Mitigation**: Filesystem scanners and watchers explicitly blacklist the `.obsidian/` directory from destructive operations.
