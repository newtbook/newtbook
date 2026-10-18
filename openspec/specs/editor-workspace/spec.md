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
