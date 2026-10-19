# Editor Workspace Specification

## Purpose

Delivers a responsive web interface featuring an Obsidian-compatible WYSIWYG Live Preview markdown editor, file navigation, and metadata visualization.

## Requirements

### Requirement: WYSIWYG Live Preview editing
The system SHALL provide a rich-text editing experience where markdown formatting tokens are rendered visually and hidden unless the cursor or selection is inside the token.

#### Scenario: Editing formatted text
- **WHEN** the user types `**bold text**` and moves the cursor away
- **THEN** the editor displays the text in bold weight without showing the asterisks until the cursor re-enters the span

### Requirement: Wikilink navigation and resolution
The system SHALL render wikilinks in `[[target]]`, `[[target|alias]]`, and `[[target#heading]]` format as navigable interactive links within the editor and preview.

#### Scenario: Clicking a wikilink
- **WHEN** the user clicks a wikilink targeting an existing note `[[Projects/Alpha]]`
- **THEN** the system navigates to and loads `Projects/Alpha.md` in the editor workspace

#### Scenario: Clicking an unresolved wikilink
- **WHEN** the user clicks a wikilink targeting a non-existent note
- **THEN** the system prompts or offers to create the new note at the referenced path

### Requirement: YAML frontmatter preservation
The system SHALL render YAML frontmatter blocks (`--- ... ---`) at the top of notes in a dedicated metadata panel or collapsible widget without stripping or corrupting keys and values upon save.

#### Scenario: Opening and saving a note with frontmatter
- **WHEN** a note containing custom YAML frontmatter properties is opened, edited in the body, and saved
- **THEN** the frontmatter block remains intact and correctly formatted at the beginning of the saved file

### Requirement: Vault file explorer navigation
The system SHALL provide an interactive file tree sidebar representing the vault hierarchy, allowing users to browse folders, select notes, and switch active notebooks.

#### Scenario: Switching notebooks
- **WHEN** the user selects a different notebook from the notebook switcher
- **THEN** the file tree and editor reload to show the selected notebook's directory hierarchy and default or active note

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
