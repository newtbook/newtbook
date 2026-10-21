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

### Requirement: Plugin page action registration with read and readwrite access
The system SHALL allow plugins to register contextual page actions declared with either read or readwrite access permissions.

#### Scenario: Registering a read-only page action
- **WHEN** a plugin registers a page action with `access: 'read'`
- **THEN** the action receives read-only note metadata and content, without content mutation helpers

#### Scenario: Registering a read-write page action
- **WHEN** a plugin registers a page action with `access: 'readwrite'`
- **THEN** the action receives mutation helpers including `updateFrontmatter`, `updateBody`, and `updateContent` that save changes to disk

### Requirement: Conditional page action visibility
The system SHALL evaluate action visibility conditions based on note frontmatter, tags, status, or path before displaying plugin actions in the kebab menu.

#### Scenario: Action matching visibility condition
- **WHEN** a note's frontmatter matches an action's `isVisible` predicate function
- **THEN** the action is rendered in the kebab menu dropdown

#### Scenario: Action failing visibility condition
- **WHEN** a note's frontmatter does not satisfy an action's `isVisible` predicate function
- **THEN** the action is hidden from the kebab menu dropdown

### Requirement: Plugin action error isolation and server logging
The system SHALL isolate plugin action runtime errors from crashing the user interface and forward failure details to the server log.

#### Scenario: Plugin action error handling
- **WHEN** an executed plugin page action throws an exception or rejects
- **THEN** the user interface displays a failure toast, the dropdown closes safely, and error details are reported to `POST /api/plugins/:id/logs` for server-side logging

### Requirement: Custom codeblock plugin rendering in live preview
The system SHALL render custom codeblock plugins in live preview using line-bounded decorations that do not replace multi-line ranges across line breaks.

#### Scenario: Viewing custom codeblock plugin widget
- **WHEN** a note containing a custom codeblock (such as `youtube`) is opened in live preview
- **THEN** the custom codeblock widget renders cleanly without throwing a RangeError exception and the note content displays immediately

#### Scenario: Interacting with custom codeblock in edit mode
- **WHEN** the cursor is placed inside a custom codeblock
- **THEN** the raw markdown fence lines and code block content are revealed for editing

### Requirement: YouTube codeblock video ID resolution
The YouTube codeblock renderer SHALL accept both raw 11-character YouTube video IDs and standard YouTube watch URLs.

#### Scenario: Rendering YouTube codeblock with raw video ID
- **WHEN** a `youtube` codeblock contains an 11-character video ID
- **THEN** an embedded YouTube iframe player is rendered for that video ID

### Requirement: YouTube embed player with privacy-enhanced and related-video parameters
The system SHALL embed YouTube videos using an interactive iframe pointing to youtube-nocookie.com by default with rel=0 to restrict recommendations to the current channel.

#### Scenario: Viewing a YouTube codeblock
- **WHEN** a note containing a `youtube` codeblock is rendered in live preview
- **THEN** the system renders an interactive `iframe` player utilizing the privacy-enhanced domain with `rel=0` and `playsinline=1`

### Requirement: Configurable YouTube plugin settings
The system SHALL expose configurable settings for privacy-enhanced mode, related video restrictions, player controls, autoplay, and player width in global and notebook settings.

#### Scenario: Customizing YouTube plugin settings
- **WHEN** a user modifies YouTube embed settings in the Settings Modal
- **THEN** existing and new YouTube embeds update their player dimensions and parameters accordingly

### Requirement: Video start offset parameter support
The system SHALL support start timestamp offsets specified in the codeblock input and pass them to the YouTube player via the start parameter.

#### Scenario: Video start offset
- **WHEN** a `youtube` codeblock includes a start time (e.g. `?t=90` or `?start=90`)
- **THEN** the embedded iframe player starts playback at the specified second offset
