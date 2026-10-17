# Spec Delta

## Purpose

Provides a responsive note editing interface featuring an Obsidian-compatible markdown workspace, note header controls, and contextual page lifecycle operations.

## ADDED Requirements

### Requirement: Note header kebab menu
The system SHALL display a kebab menu button (`⋮`) to the right of the active note title, providing access to note-level operations and registered plugin actions.

#### Scenario: Opening the kebab menu
- **WHEN** the user clicks the kebab menu button adjacent to the note title
- **THEN** a dropdown menu displays built-in actions and all active plugin page actions whose visibility conditions are met

#### Scenario: Closing the kebab menu
- **WHEN** the user clicks outside the dropdown menu or presses the Escape key
- **THEN** the kebab menu dropdown closes without executing any actions

### Requirement: Note rename operation for title and slug
The system SHALL provide a rename dialog allowing users to update the note's display title and/or file system slug.

#### Scenario: Renaming display title and file slug
- **WHEN** the user selects Rename from the kebab menu, modifies the title and slug, and confirms
- **THEN** the system updates the frontmatter `title` property, renames the disk file via the backend API, and updates the workspace navigation path

### Requirement: Confirmed note deletion
The system SHALL require explicit user confirmation before permanently deleting a note from the vault.

#### Scenario: Confirming note deletion
- **WHEN** the user selects Delete from the kebab menu and confirms the deletion prompt
- **THEN** the note file is removed from disk, the file tree updates, and the workspace selects the next note or displays an empty state
