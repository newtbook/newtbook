# Plugin System Specification

## Purpose

Enables full-stack extensions stored in the configuration directory with client-side UI hooks and server-side background tasks and integrations.

## Requirements

### Requirement: Plugin discovery and manifest registration
The system SHALL discover plugins installed in `~/.config/newtbook/plugins/`, parse their `manifest.json`, and register their client and server entry points.

#### Scenario: Registering installed plugins
- **WHEN** a plugin directory containing a valid `manifest.json` exists in `~/.config/newtbook/plugins/`
- **THEN** the system loads the plugin metadata, initializes server hooks, and delivers client scripts and styles to the browser

### Requirement: Client-side editor and view hooks
The system SHALL allow plugins to register custom markdown syntax renderers, inline or block editor widgets, and custom virtual views or routes.

#### Scenario: Custom markdown codeblock rendering
- **WHEN** a plugin registers a codeblock renderer for `youtube` and a note contains a ```youtube codeblock
- **THEN** the editor renders the interactive video embed instead of raw text when in preview mode

#### Scenario: Custom virtual page route
- **WHEN** a plugin registers a custom view such as a family tree visualizer
- **THEN** the application provides a route and navigation entry to view the custom visualizer rendered from note metadata

### Requirement: Server-side background execution
The system SHALL support server-side plugin execution for asynchronous tasks, external API integrations, scheduled recurring tasks, and metadata indexing.

#### Scenario: Running scheduled background task
- **WHEN** a plugin defines a scheduled task interval
- **THEN** the server runtime executes the task in the background without blocking interactive web requests

### Requirement: Controlled background note generation and auto-commit
The system SHALL allow server-side plugins to generate or update vault notes programmatically and specify whether those changes trigger an automatic Git commit and push.

#### Scenario: Background generation with auto-commit
- **WHEN** a plugin background worker updates a note and requests an automatic commit
- **THEN** the system writes the updated note to the vault and invokes the Git engine to commit and push the change
