# Tasks

## 1. Project Scaffolding & Configuration

- [x] 1.1 Initialize Rust Cargo project with Axum, Tokio, Serde, and error handling dependencies, and verify `cargo check` compiles cleanly.
- [x] 1.2 Implement configuration loader supporting `~/.config/newtbook/config.yaml` and `<vault>/.newtbook/config.yaml`, and verify unit tests pass for parsing, default creation, and hierarchy merging.
- [x] 1.3 Scaffold Svelte + Vite + TypeScript frontend project with Tailwind/CSS styling, and verify `npm run build` succeeds.

## 2. Vault Services & Obsidian Compatibility

- [x] 2.1 Implement vault scanner and file tree model that safely isolates and preserves `.obsidian/` and `.trash/` directories, and verify unit tests confirm `.obsidian` is never mutated.
- [x] 2.2 Implement REST API endpoints for note reading, writing, renaming, and deleting with YAML frontmatter preservation, and verify API integration tests pass for note CRUD.
- [x] 2.3 Integrate `notify` filesystem watcher and Axum WebSocket handler to broadcast file changes to connected clients, and verify test events are received over WebSocket.

## 3. Editor Workspace & Live Preview

- [x] 3.1 Build the Svelte workspace layout featuring vault switcher, collapsible file tree, and note tabs, and verify switching vaults loads the appropriate file hierarchy.
- [x] 3.2 Implement CodeMirror 6 markdown editor with live preview decorations (hiding formatting tokens outside active cursor selection), and verify headings, bold, and list formatting render visually.
- [x] 3.3 Implement wikilink parsing (`[[note]]`, `[[note|alias]]`, `[[note#heading]]`) and navigation handler, and verify clicking a wikilink navigates to the target note.
- [x] 3.4 Build frontmatter display and metadata editor, and verify saving a note preserves YAML frontmatter formatting exactly.

## 4. Git Synchronization & Conflict Resolution

- [x] 4.1 Implement async Git CLI wrapper executing `status`, `fetch`, `merge`, `commit`, and `push`, and verify status detection passes against sample clean and dirty git repositories.
- [x] 4.2 Implement background pull worker that automatically performs fast-forward pulls on interval and vault open, and verify fast-forward merge pulls incoming commits.
- [x] 4.3 Build Git status bar in the web UI with manual Commit button and commit message input, and verify committing automatically triggers push to the remote tracking branch.
- [x] 4.4 Build 2-pane conflict resolution interface ("Ours" vs "Theirs" with editable merged preview below), and verify resolving a merge conflict saves the merged file and completes push.

## 5. Full-Stack Plugin System

- [x] 5.1 Implement plugin discovery and manifest parsing for `~/.config/newtbook/plugins/`, and verify installed plugin manifests are loaded and returned via API.
- [x] 5.2 Build client-side plugin registry with hook points for CodeMirror custom codeblock renderers (e.g. YouTube embed) and custom virtual views, and verify sample codeblock renders correctly.
- [x] 5.3 Implement server-side plugin background scheduler for asynchronous tasks, and verify registered background task runs on schedule without blocking server requests.
- [x] 5.4 Implement plugin programmatic note generation and selective auto-commit API, and verify a background worker updates a note and triggers an automatic Git commit and push.

## 6. Single Binary Packaging & Integration Verification

- [x] 6.1 Configure `rust-embed` to embed Vite's `dist/` output into the Rust binary, and verify running the compiled single binary serves the full web application on localhost.
- [x] 6.2 Execute end-to-end integration test: open a simulated Obsidian vault, edit notes in Live Preview, trigger manual commit/push, and test background plugin note generation.
