# Example Notebook Specification

## Purpose

Provides a complete, pre-configured showcase notebook demonstrating all core Newtbook capabilities including rich live preview typography, interactive checklists, cross-note wikilinks, local media embeds, multi-language code highlighting, YAML frontmatter, and vault configuration.

## Requirements

### Requirement: Showcase Vault Structure
The system SHALL provide a structured showcase notebook vault containing interrelated notes, subdirectories, and local assets illustrating practical notebook organization.

#### Scenario: Opening the showcase vault
- **WHEN** the user selects or opens the Showcase vault
- **THEN** the sidebar displays the organized file tree with folders, markdown notes, and local assets

### Requirement: Editor and Typography Demonstration
The showcase notebook SHALL contain a dedicated formatting guide exhibiting H1 through H6 headings, bold text, italic text, strikethrough text, blockquotes, and horizontal rules.

#### Scenario: Viewing typography guide
- **WHEN** the user navigates to the typography guide note
- **THEN** the editor renders all heading levels with proportional typography and folds markup delimiters when the cursor is outside each block

### Requirement: Interactive Checklists Demonstration
The showcase notebook SHALL contain interactive task lists with checked and unchecked items that can be toggled directly from the live editor view.

#### Scenario: Toggling a showcase checklist item
- **WHEN** the user clicks an unchecked task item checkbox
- **THEN** the checkbox state visually updates to checked and the underlying markdown updates to `- [x]`

### Requirement: Wikilinks and Cross-Note Navigation Demonstration
The showcase notebook SHALL demonstrate internal wikilinks with both direct target syntax (`[[Target]]`) and custom display labels (`[[Target|Label]]`), enabling seamless navigation between showcase notes.

#### Scenario: Clicking an internal wikilink
- **WHEN** the user clicks a rendered wikilink in the showcase note
- **THEN** the editor navigates directly to the target note and updates the file tree selection

### Requirement: Local Media and Asset Embeds Demonstration
The showcase notebook SHALL demonstrate local image and media embedding using markdown syntax pointing to local assets within the notebook repository without external network requests.

#### Scenario: Rendering an embedded local image
- **WHEN** the user opens a note containing a local image embed
- **THEN** the image is rendered locally within the live preview workspace without external network calls

### Requirement: Code Blocks and Syntax Highlighting Demonstration
The showcase notebook SHALL exhibit fenced code blocks with syntax highlighting across multiple programming languages including Rust, JavaScript, Python, and Shell.

#### Scenario: Viewing a highlighted code block
- **WHEN** the user views a fenced code block with a specified language identifier
- **THEN** the code block is rendered with language-specific token colors and monospace font styling

### Requirement: Frontmatter Metadata Demonstration
The showcase notebook notes SHALL incorporate valid YAML frontmatter blocks defining metadata such as tags, aliases, author, and status.

#### Scenario: Inspecting note metadata
- **WHEN** a note containing YAML frontmatter is active
- **THEN** the frontmatter metadata panel displays the parsed attributes above the editor

### Requirement: Vault Configuration and Presets Demonstration
The showcase notebook SHALL include a `.newtbook/config.yaml` file demonstrating vault-specific customization including custom vault display name and default note selection.

#### Scenario: Applying vault local configuration
- **WHEN** the Showcase vault is loaded by the application
- **THEN** the system applies the custom display name and automatically selects the specified default landing note

### Requirement: Plugin-Contributed Showcase Pages
When plugins are installed, the system SHALL allow them to contribute pages to the showcase notebook, either by provisioning showcase templates declared by the plugin or generating dynamic notes into the showcase vault.

#### Scenario: Installed plugin contributes showcase page
- **WHEN** an installed plugin provides showcase notes or a background page generator
- **THEN** the plugin's contributed page appears in the Showcase vault file tree under `Plugins/` and is accessible for reading and editing
