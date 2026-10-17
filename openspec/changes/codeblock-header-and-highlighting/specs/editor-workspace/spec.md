# Spec Delta

## ADDED Requirements

### Requirement: Fenced code block header bar in live preview
The system SHALL render a full-width header bar above fenced code blocks in live preview viewing mode while hiding the opening and closing markdown backtick fence lines.

#### Scenario: Viewing a tagged code block
- **WHEN** a note containing a tagged fenced code block (e.g. ` ```rust `) is viewed in live preview with the cursor outside the block
- **THEN** the opening and closing backtick fence lines are hidden, and a header bar is displayed above the code displaying the language name and a "Copy" button

#### Scenario: Viewing an untagged code block
- **WHEN** a note containing an untagged fenced code block (e.g. ` ``` ` without a language tag) is viewed in live preview with the cursor outside the block
- **THEN** the opening and closing backtick fence lines are hidden, and a header bar is displayed above the code displaying an italicized "plain text" label and a "Copy" button

#### Scenario: Copying code to clipboard
- **WHEN** the user clicks the "Copy" button in a code block header bar
- **THEN** the code block content is copied to the system clipboard and the button displays brief visual confirmation (e.g. "Copied!")

### Requirement: Interactive code block fence reveal on edit
The system SHALL reveal raw markdown fence backticks and the language tag for editing when the user moves the cursor onto the fence lines or enters the code block.

#### Scenario: Cursor entering the code block
- **WHEN** the user clicks or navigates the editor cursor into a fenced code block or its fence lines
- **THEN** the raw opening and closing backtick fence lines are displayed with formatting token styling, allowing direct editing of the language tag and code content

#### Scenario: Cursor moving outside the code block
- **WHEN** the user moves the editor cursor outside of the code block and its fence lines
- **THEN** the raw backtick fence lines are hidden again, and the header bar is restored above the code block

### Requirement: Multi-language syntax highlighting for fenced code blocks
The system SHALL apply syntax highlighting to fenced code blocks for shell/bash, js, ts, rust, md, json, yaml, toml, python, and other supported programming languages based on the specified language tag.

#### Scenario: Highlighting a supported language
- **WHEN** a fenced code block specifies a supported language identifier or alias (e.g. `rust`, `bash`, `ts`, `json`, `yaml`, `toml`)
- **THEN** CodeMirror tokenizes and styles keywords, strings, types, and comments using the active theme palette

#### Scenario: Handling untagged or unknown languages
- **WHEN** a fenced code block has no language identifier or specifies an unrecognized language tag
- **THEN** the code is rendered using default monospaced typography and coloring without syntax parsing errors
