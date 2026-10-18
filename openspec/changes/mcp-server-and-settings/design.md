# Design

## Context

Newtbook runs as an Axum-based Rust backend serving embedded frontend assets in Docker. It manages markdown notes on disk across one or more notebook vaults. The backend already provides robust file tree building, tag indexing, note reading/writing with frontmatter parsing, and a hierarchical configuration system. External AI agents require access via the Model Context Protocol (MCP) using Server-Sent Events (SSE) directly at `http://localhost:8080/mcp`.

See `proposal.md` for motivation and `specs/mcp-server/spec.md` for requirements.

## Goals / Non-Goals

**Goals:**
- Provide a standard Model Context Protocol (MCP) SSE transport at `GET /mcp` with message reception at `POST /mcp/message`.
- Expose a clean, focused suite of tools (`list_notebooks`, `list_notes`, `read_note`, `write_note`, `list_tags`, `filter_notes_by_tags`) that directly reuse Newtbook's note and vault modules.
- Add an intuitive "MCP Server" section to the Settings modal displaying endpoint connection details, ready-to-copy Claude Desktop and Cursor JSON configs, and operational toggles (`enabled`, `read_only`, `default_notebook`).
- Ensure full offline capability and compatibility with Docker-hosted instances without external dependencies.

**Non-Goals:**
- Stdio transport in this phase (SSE over HTTP provides zero-configuration access to the Docker container).
- Multi-user authentication, OAuth, or cloud tunneling (local open access confirmed for this milestone).

## Decisions

### 1. Endpoint Structure and SSE Session Management
- **Decision**: Route `GET /mcp` as the SSE streaming endpoint and `POST /mcp/message` as the JSON-RPC message endpoint.
- **Mechanism**:
  - `GET /mcp`: Generates a random session UUID, registers an unbounded `tokio::sync::mpsc::unbounded_channel()` in a thread-safe `McpSessionManager`, and emits the standard MCP initial event:
    `event: endpoint\ndata: /mcp/message?sessionId=<uuid>\n\n`
  - Keeps the stream active with periodic keepalive pings (`KeepAlive::default()`).
  - `POST /mcp/message`: Extracts `sessionId` query parameter, parses JSON-RPC 2.0 payload, dispatches request, and sends the JSON-RPC response via the session's MPSC channel to the active SSE stream.
- **Alternatives considered**:
  - Websockets (`/ws/mcp`): Not natively supported by primary MCP desktop clients like Claude Desktop, which expect SSE or stdio.
  - Separate port for MCP: Adds port mapping complexity to `docker-compose.yml`; co-hosting on port 8080 keeps deployment clean and transparent.

### 2. JSON-RPC 2.0 Dispatcher and Tool Execution
- **Decision**: Implement a lightweight MCP protocol module in `src/mcp.rs`.
- **Supported Methods**:
  - `initialize`: Returns server capabilities, server name `"newtbook"`, and protocol version `"2024-11-05"`.
  - `notifications/initialized`: Acknowledged.
  - `ping`: Returns empty result.
  - `tools/list`: Returns schemas for all 6 tools formatted according to JSON Schema draft-07.
  - `tools/call`: Validates arguments against schema, checks `read_only` flag for `write_note`, executes against `AppState`, and formats results as `{ "content": [{ "type": "text", "text": "..." }] }`.
- **Reusing Core Logic**:
  - Tool handlers call directly into `crate::vault::build_file_tree`, `crate::vault::build_tag_index`, `crate::note::read_note`, and `crate::note::write_note`. This guarantees identical tag extraction and frontmatter behavior between web UI and AI agents.

### 3. MCP Configuration Settings
- **Decision**: Add an `mcp` namespace to `SettingDefinition` in `src/config.rs`:
  - `mcp.enabled` (Boolean, default: `true`): Master switch for the `/mcp` endpoint.
  - `mcp.read_only` (Boolean, default: `false`): Disallows write/modification tools.
  - `mcp.default_notebook` (String, default: `""`): Default notebook ID if tool call omits `notebook_id`.
- Settings are evaluated via existing `ConfigManager` and persist to `~/.config/newtbook/config.yaml`.

### 4. Settings UI in Frontend
- **Decision**: Add a dedicated "MCP Server" navigation tab in `SettingsModal.svelte`.
- **UI Elements**:
  - **Live Status Header**: Displays connection URL (`http://<host>:<port>/mcp`), protocol version, and running state.
  - **Client Configuration Cards**:
    - Pre-formatted, copyable JSON snippet for `claude_desktop_config.json`.
    - Pre-formatted, copyable JSON snippet for Cursor MCP settings.
    - Copy buttons with visual confirmation ("Copied!").
  - **Configuration Controls**:
    - Toggle switches for `mcp.enabled` and `mcp.read_only`.
    - Dropdown for `mcp.default_notebook`.

## Risks / Trade-offs

- **[Risk] External AI writes cause UI desynchronization**
  - *Mitigation*: Newtbook already has a file watcher (`src/watcher.rs`) that detects note file changes on disk and broadcasts `VaultChangeEvent` via WebSocket (`/ws`). Frontend auto-refreshes when files change.
- **[Risk] Client disconnects or leaves hanging SSE connections**
  - *Mitigation*: Dropping the SSE connection automatically closes the receiver end of the MPSC channel. When the dispatcher next attempts to send a message, it detects channel closure and purges the session ID from memory.
