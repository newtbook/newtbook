# Tasks

## 1. Backend MCP Configuration & Core Protocol

- [x] 1.1 Add `mcp` namespace setting definitions (`mcp.enabled`, `mcp.read_only`, `mcp.default_notebook`) in `src/config.rs`, verifying with config unit tests
- [x] 1.2 Implement MCP session manager, JSON-RPC 2.0 message parsing, and `initialize` / `ping` handlers in `src/mcp.rs`, verifying with unit tests

## 2. MCP Tool Suite Implementation

- [x] 2.1 Implement `list_notebooks`, `list_notes`, and `read_note` tools in `src/mcp.rs` integrated with `AppState`, verifying with unit tests
- [x] 2.2 Implement `write_note` tool with read-only enforcement in `src/mcp.rs`, verifying with unit tests for write and read-only rejection
- [x] 2.3 Implement `list_tags` and `filter_notes_by_tags` tools with AND intersection logic in `src/mcp.rs`, verifying with unit tests

## 3. Server Integration & HTTP Testing

- [x] 3.1 Mount `GET /mcp` (SSE stream) and `POST /mcp/message` routes in `src/server.rs` with `McpSessionManager` in `AppState`
- [x] 3.2 Add integration tests in `tests/api_tests.rs` verifying SSE connection handshake, endpoint event emission, tool listing, and tool calls over HTTP

## 4. Frontend Settings MCP Section

- [x] 4.1 Add an "MCP Server" section in `frontend/src/lib/components/SettingsModal.svelte` displaying live endpoint status, Claude Desktop & Cursor JSON snippets, and copy buttons
- [x] 4.2 Add interactive setting controls in `SettingsModal.svelte` for `mcp.enabled`, `mcp.read_only`, and `mcp.default_notebook` persisting via `/api/settings`

## 5. End-to-End Verification & Container Build

- [x] 5.1 Verify clean frontend build (`npm run build`) and backend tests (`cargo test`)
- [x] 5.2 Rebuild Docker container with `docker compose up -d --build` and verify the MCP settings tab and live `/mcp` SSE endpoint
