# Spec Delta

## Purpose

Provides a responsive note editing interface featuring an Obsidian-compatible markdown workspace, WYSIWYG Live Preview, and an interactive frontmatter management panel with YAML syntax highlighting and automatic metadata summaries.

## ADDED Requirements

### Requirement: Interactive frontmatter panel with view and edit modes
The system SHALL provide a dedicated frontmatter panel with an Edit and View toggle, allowing users to toggle between structured property inspection and in-panel YAML source editing with syntax highlighting.

#### Scenario: Switching between View and Edit modes
- **WHEN** the user clicks the `[Edit]` button in the frontmatter panel
- **THEN** the panel switches to a CodeMirror YAML editor with syntax highlighting and line numbers, and the toggle button label changes to `[View]`

#### Scenario: Switching back to View mode
- **WHEN** the user clicks the `[View]` button while in Edit mode
- **THEN** the panel renders structured property badges and key-value rows based on the parsed YAML frontmatter

### Requirement: Contextual title display based on frontmatter mode
The system SHALL display the note title above the frontmatter panel when in View mode, and hide the heading above the panel so the title is edited directly within the YAML frontmatter in Edit mode.

#### Scenario: Viewing note title in View mode
- **WHEN** a note with frontmatter is opened in View mode
- **THEN** the note title is displayed as a primary heading above the frontmatter panel, and omitted from the panel's internal property list

#### Scenario: Editing note title in Edit mode
- **WHEN** the frontmatter panel is toggled to Edit mode
- **THEN** the title heading above the panel is hidden, and the title property is displayed and edited inside the frontmatter CodeMirror editor

### Requirement: Automatic non-editable creation and update timestamps
The system SHALL automatically track and maintain note creation and update timestamps without allowing manual user edits in the frontmatter editor.

#### Scenario: Displaying automatic timestamps in Edit mode
- **WHEN** the user edits frontmatter in Edit mode
- **THEN** created and updated timestamps are displayed in a read-only banner marked automatic, and excluded from the editable YAML text

#### Scenario: Updating timestamps on save
- **WHEN** a note is saved after content or metadata changes
- **THEN** the system automatically updates the note's `updated` timestamp to the current time while preserving the original `created` timestamp

### Requirement: Collapsed frontmatter summary
The system SHALL display a one-line metadata summary containing author, created date, and updated date when the frontmatter panel is collapsed.

#### Scenario: Collapsing the frontmatter panel
- **WHEN** the user clicks the `[Hide]` button on the frontmatter panel
- **THEN** the panel collapses its detailed properties or editor and displays a one-line summary showing author, created date, and updated date
