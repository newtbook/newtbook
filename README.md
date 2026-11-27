# 🦎 Newtbook

<p align="center">
  <img src="assets/newtbook-logo.svg" alt="Newtbook Logo" width="220" />
</p>

<p align="center">
  <strong>An Obsidian-compatible notebook app and self-hosted web workspace built in Rust & Svelte.</strong>
</p>

---

## Highlights

- **Obsidian Compatible**: Reads and writes standard Markdown vaults, handles YAML frontmatter, resolves wikilinks (`[[Note]]`, `[[Note|Alias]]`, `[[Note#Heading]]`), and preserves internal `.obsidian/` metadata intact.
- **WYSIWYG Live Preview**: Modern CodeMirror 6 markdown editor inside a lightweight, responsive Svelte 5 frontend with dynamic syntax decoration and interactive checkboxes.
- **Automated & Safe Git Sync**:
  - Automatic background fast-forward pulling on interval and vault open.
  - One-click **Commit & Push** action with custom commit messages.
  - Interactive **Two-Pane Conflict Resolver** ("Ours" vs "Theirs") with an editable merged preview pane.
- **Hierarchical Configuration**: Global settings in `~/.config/newtbook/config.yaml` and optional vault-level overrides in `<vault>/.newtbook/config.yaml`.
- **Full-Stack Plugins**: Install extensions in `~/.config/newtbook/plugins/` with client-side editor hooks (e.g., custom codeblock renderers like YouTube embeds) and server-side background schedulers with selective auto-commit capabilities.
- **Single Binary Distribution**: The compiled Svelte web app is embedded directly into the Rust executable via `rust-embed`—no external runtime or web server required.

---

## Prerequisites

- **Rust & Cargo** (1.75+ or newer)
- **Node.js** (v18+) and **npm**

---

## Building from Source

Newtbook packages the compiled frontend into the backend executable:

### 1. Build the Frontend
```bash
cd frontend
npm install
npm run build
cd ..
```
This compiles the Svelte + Vite application into `frontend/dist/`.

### 2. Build the Rust Binary
```bash
cargo build --release
```
The standalone executable will be located at:
```bash
target/release/newtbook
```

---

## Running with Docker & Docker Compose

You can run the prebuilt multi-arch container image from GitHub Container Registry (`ghcr.io/newtbook/newtbook:latest`) or build locally from source:

### 1. Configure `docker-compose.yml`
Save the following as `docker-compose.yml` (pointing `./notebooks` to your local Obsidian vaults directory):
```yaml
services:
  newtbook:
    image: ghcr.io/newtbook/newtbook:latest
    container_name: newtbook
    restart: unless-stopped
    ports:
      - "8080:8080"
    volumes:
      - ./notebooks:/data/notebooks
      - ./config:/data/config
    environment:
      - RUST_LOG=info
```

### 2. Start with Docker Compose
```bash
docker compose up -d
# Or to build locally from this repository's Dockerfile:
docker compose up -d --build
```
Newtbook will be accessible at `http://localhost:8080` (or `http://<server-ip>:8080`).

---

## Running the Service (Native)

### Default Run (Localhost)
By default, Newtbook binds to `127.0.0.1:8080`:
```bash
./target/release/newtbook
```
*(If port 8080 is already occupied by another service, Newtbook will automatically log a message and attempt binding to the next available port).*

### Hosting on `0.0.0.0` (LAN / Remote Access)
To make Newtbook accessible across your local network or server IP, host on `0.0.0.0`:

#### Method A: Environment Variable
```bash
NEWTBOOK_HOST=0.0.0.0 ./target/release/newtbook
```

#### Method B: Configuration File
Edit `~/.config/newtbook/config.yaml`:
```yaml
server:
  host: "0.0.0.0"
  port: 8080
notebooks:
  - id: "personal"
    name: "Personal Notes"
    path: "/home/user/Documents/Obsidian/Personal"
    git:
      enabled: true
      remote: "origin"
      branch: "main"
```

#### Specifying a Custom Port
You can specify a custom port via flag or environment variable:
```bash
NEWTBOOK_HOST=0.0.0.0 NEWTBOOK_PORT=9000 ./target/release/newtbook
# or
NEWTBOOK_HOST=0.0.0.0 ./target/release/newtbook --port 9000
```

---

## Running Tests

Execute the full suite of unit, API, Git, WebSocket, and end-to-end integration tests:

```bash
cargo test
```

### Running Specific Test Suites
```bash
# Vault & config unit tests
cargo test --lib

# REST API CRUD integration tests
cargo test --test api_tests

# Git sync, push, pull, and conflict tests
cargo test --test git_tests

# Real-time WebSocket change event tests
cargo test --test ws_tests

# End-to-end embedded asset serving tests
cargo test --test e2e_tests
```

---

## Configuration Hierarchy

Newtbook loads configuration hierarchically:

1. **Global Configuration** (`~/.config/newtbook/config.yaml`):
   Defines server binding settings and registered notebooks:
   ```yaml
   server:
     host: "127.0.0.1"
     port: 8080
   notebooks:
     - id: "work"
       name: "Work Vault"
       path: "/path/to/work/vault"
       git:
         enabled: true
         remote: "origin"
         branch: "main"
         auto_pull_interval_secs: 300
   ```

2. **Vault-Local Configuration** (`<vault>/.newtbook/config.yaml`):
   Overrides notebook settings locally without affecting other machines:
   ```yaml
   name: "Custom Vault Name"
   default_note: "Dashboard.md"
   git:
     enabled: true
     remote: "origin"
     branch: "dev"
   ```

3. **Obsidian Safety**:
   The `.obsidian/` and `.trash/` directories within user vaults are protected and will never be altered or mutated by Newtbook.

---

## Plugin System

Plugins live in `~/.config/newtbook/plugins/<plugin-id>/` and contain a `manifest.json`:

```json
{
  "id": "youtube-embed",
  "name": "YouTube Embedder",
  "version": "1.0.0",
  "client_entry": "client.js",
  "server_entry": "worker.sh",
  "schedule_secs": 3600,
  "auto_commit": true
}
```

- **Client Hooks**: Registered via `window.newtbook.registerCodeblockRenderer(lang, renderer)` to render custom syntax (e.g. ````youtube https://...```) or `registerCustomView` for custom routes.
- **Server Background Workers**: Scheduled via `schedule_secs` to run background scripts (e.g., automated note generation, external API fetchers) with optional `auto_commit` to automatically commit and push generated updates.

---

## License

MIT or Apache 2.0.
