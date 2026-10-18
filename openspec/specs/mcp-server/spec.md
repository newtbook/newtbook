# MCP Server Specification

## Purpose

Enables external AI assistants and editor agents to securely inspect, search, and update Newtbook notes and tags via the Model Context Protocol (MCP) over Server-Sent Events (SSE).

## Requirements

### Requirement: MCP Server SSE Handshake
The system SHALL provide a Model Context Protocol endpoint at `GET /mcp` supporting Server-Sent Events (SSE). Upon connection, the server SHALL generate a unique session identifier and emit an initial `endpoint` event directing the client to the message submission URL.

#### Scenario: Client initiates SSE handshake
- **WHEN** an MCP client issues an HTTP `GET /mcp` request with `Accept: text/event-stream`
- **THEN** the server returns an HTTP 200 response with `Content-Type: text/event-stream` and emits an event named `endpoint` containing `/mcp/message?sessionId=<sessionId>`

### Requirement: JSON-RPC Message Processing
The system SHALL process JSON-RPC 2.0 requests sent via HTTP `POST /mcp/message?sessionId=<sessionId>` and deliver corresponding JSON-RPC responses over the active SSE session stream.

#### Scenario: Initialize handshake
- **WHEN** a client sends a JSON-RPC `initialize` request with client capabilities
- **THEN** the server returns server metadata (`newtbook`, version) and declares support for tools

#### Scenario: Tool listing
- **WHEN** a client sends a JSON-RPC `tools/list` request
- **THEN** the server returns definitions and input schemas for `list_notebooks`, `list_notes`, `read_note`, `write_note`, `list_tags`, and `filter_notes_by_tags`

### Requirement: Note Discovery and Read Tools
The system SHALL provide read tools allowing AI clients to enumerate notebooks, list notes with frontmatter and body tags, and read note content.

#### Scenario: List notebooks
- **WHEN** a client invokes the `list_notebooks` tool
- **THEN** the server returns a JSON list of all configured notebooks including their IDs, names, and paths

#### Scenario: List notes in notebook
- **WHEN** a client invokes the `list_notes` tool for a valid notebook ID
- **THEN** the server returns an array of notes containing relative paths, note titles, and associated tags

#### Scenario: Read note content
- **WHEN** a client invokes the `read_note` tool with a valid relative note path
- **THEN** the server returns the raw markdown text and metadata for the requested note

### Requirement: Note Writing and Editing Tool
The system SHALL provide a `write_note` tool allowing AI clients to create or update markdown note files within a specified or default notebook, unless read-only mode is active.

#### Scenario: Successful note write
- **WHEN** a client invokes `write_note` with a note path and markdown content while read-only mode is false
- **THEN** the server saves the file to the vault and returns a success confirmation

#### Scenario: Write rejected in read-only mode
- **WHEN** a client invokes `write_note` while the MCP read-only setting is enabled
- **THEN** the server rejects the tool execution and returns an error explaining that MCP is operating in read-only mode

### Requirement: Tag Discovery and Multi-Tag Filter Tools
The system SHALL provide tools for listing all tags in a notebook and filtering notes matching a set of tags using AND intersection logic.

#### Scenario: List tags
- **WHEN** a client invokes `list_tags` for a notebook
- **THEN** the server returns an array of unique tag names with their corresponding note occurrence counts

#### Scenario: Filter notes by multiple tags
- **WHEN** a client invokes `filter_notes_by_tags` with an array of tags (e.g. `["plugins", "media"]`)
- **THEN** the server returns only the notes that possess ALL specified tags

### Requirement: MCP Settings and Connection Section
The system SHALL display an MCP Server section within the Settings modal displaying endpoint status, ready-to-copy client configuration snippets, and operational settings.

#### Scenario: View connection details and copy config
- **WHEN** a user opens Settings and navigates to the MCP Server tab
- **THEN** the system displays the running endpoint URL and copyable JSON configurations for Claude Desktop and Cursor

#### Scenario: Toggle MCP operational settings
- **WHEN** a user modifies the MCP enabled toggle or read-only toggle in Settings
- **THEN** the system updates the global configuration and immediately applies the change to the MCP server
