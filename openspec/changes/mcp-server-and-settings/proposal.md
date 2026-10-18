# Proposal

## Why

External AI assistants and editor agents (such as Claude Desktop, Cursor, Antigravity, and custom LLM workflows) need a standardized, secure way to discover, read, search, and update markdown notes and tags stored in Newtbook vaults. Providing a native Model Context Protocol (MCP) server directly inside Newtbook unlocks frictionless AI pairing, knowledge retrieval, and note organization without requiring manual copy-pasting or file-system-level hacks.

## What Changes

- Add a native Model Context Protocol (MCP) server layer to the Axum backend communicating over Server-Sent Events (SSE) at `GET /mcp` and JSON-RPC 2.0 messages at `POST /mcp/message`.
- Expose a focused suite of read and write tools for AI clients:
  - `list_notebooks`: list configured notebooks/vaults and their metadata.
  - `list_notes`: enumerate markdown notes with titles, relative paths, and tags in a vault.
  - `read_note`: read raw markdown content and frontmatter metadata for a note.
  - `write_note`: create a new note or update an existing note's content.
  - `list_tags`: list all extracted tags with frequency counts for a vault.
  - `filter_notes_by_tags`: filter notes matching a set of tags using AND intersection logic.
- Add an **MCP Server** section to the Newtbook Settings modal:
  - Display live connection status, host/port, and endpoint URL (`http://localhost:8080/mcp`).
  - Provide copyable configuration snippets for quick setup in Claude Desktop, Cursor, and custom clients, with one-click copy buttons.
  - Expose server customization options: master toggle to enable/disable the MCP endpoint, a read-only toggle to prevent accidental note modifications, and a default notebook selector.

## Capabilities

### New Capabilities
- `mcp-server`: Native Model Context Protocol (MCP) server endpoint (`/mcp`), JSON-RPC 2.0 message dispatching, note/tag tool suite, and settings UI for client connection instructions and customizations.

### Modified Capabilities
*(None; no existing capability specs in project)*

## Impact

- **Backend (`src/server.rs`, `src/mcp.rs`, `src/config.rs`)**:
  - Adds `GET /mcp` and `POST /mcp/message` routes to Axum router.
  - Implements session management and SSE event streaming.
  - Adds `mcp` namespace configuration settings (`mcp.enabled`, `mcp.read_only`, `mcp.default_notebook`).
- **Frontend (`frontend/src/lib/components/SettingsModal.svelte`, `frontend/src/lib/types.ts`)**:
  - Adds dedicated "MCP Server" section in Settings modal with status indicator, client connection instructions (JSON config snippets), and customization toggles.
- **Dependencies**: No external network dependencies; uses Axum's built-in SSE and standard `serde_json`. Offline-first architecture preserved.
