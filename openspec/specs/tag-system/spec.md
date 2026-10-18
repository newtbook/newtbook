# Tag System Specification

## Purpose

Provides vault-wide tag extraction, indexing, sidebar exploration, and multi-tag filtering with synchronized browser history navigation.

## Requirements

### Requirement: Vault tag extraction and indexing
The system SHALL extract unique tags from YAML frontmatter and inline markdown body across all notes in a vault, aggregate them, and expose them via a dedicated API endpoint.

#### Scenario: Extracting tags from frontmatter and body
- **WHEN** a client requests tags for a vault containing notes with frontmatter tags and inline `#tag` tokens
- **THEN** the system returns an aggregated list of unique tags, their occurrence counts, and associated note paths and titles

#### Scenario: Exclusion of code blocks and markdown headings
- **WHEN** a note contains `# Heading 1` or `#` characters inside fenced code blocks
- **THEN** the system excludes these headings and code characters from the extracted tag set

### Requirement: Sidebar tag navigation panel
The system SHALL render a collapsible TAGS explorer section in the left navigation sidebar alongside the file tree, displaying all tags present in the active vault with note counts.

#### Scenario: Displaying tags in sidebar
- **WHEN** an active notebook is loaded in the workspace
- **THEN** the sidebar displays the list of tags alphabetically with their corresponding note counts

#### Scenario: Multi-tag selection
- **WHEN** a user selects multiple tags in the TAGS explorer
- **THEN** the system marks the selected tags as active filters using boolean AND logic

### Requirement: Main body tag filter results view
The system SHALL render a filtered notes view in the workspace main body when one or more tags are selected, listing all notes matching every selected tag.

#### Scenario: Viewing filtered notes
- **WHEN** one or more tags are selected in the sidebar
- **THEN** the main body displays the active tag badges and a list of notes containing all selected tags

#### Scenario: Opening note from tag results
- **WHEN** a user clicks a note card in the filtered results list
- **THEN** the system opens that note directly in the live preview editor

### Requirement: URL routing and browser history integration
The system SHALL synchronize the active note and tag filter selections with the browser URL and history stack, allowing bookmarking, page refresh, and back/forward navigation.

#### Scenario: Navigating back to tag filter view
- **WHEN** a user selects tags, opens a note from the filtered list, and clicks the browser Back button
- **THEN** the system restores the previous tag filter view with all previously selected tags active

#### Scenario: Page refresh on friendly URLs
- **WHEN** a user refreshes the browser on a note URL (`/vault/:vaultId/notes/:notePath`) or tag filter URL (`/vault/:vaultId?tags=tag1,tag2`)
- **THEN** the application reloads the exact vault, note, or tag filter view specified in the URL
