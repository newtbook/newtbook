# Spec Delta

## Purpose

Enables plugin extensions to contribute custom UI widgets and codeblock renderers to the live preview editor.

## ADDED Requirements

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
