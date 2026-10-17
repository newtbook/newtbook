# Spec Delta

## Purpose

Provides a secure, extensible plugin architecture supporting custom codeblocks, views, settings, and contextual page action hooks with fine-grained access control and error isolation.

## ADDED Requirements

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
