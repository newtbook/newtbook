# Notebook Management Specification

## Purpose

Provides discovery, configuration management, and non-destructive filesystem operations for Obsidian-compatible notebooks across global and vault-local scopes.

## Requirements

### Requirement: Global configuration storage and parsing
The system SHALL resolve the global configuration directory by checking `NEWTBOOK_CONFIG_DIR` first, `/data/config` second (when present, such as a mounted Docker volume), and `~/.config/newtbook` by default, reading `config.yaml` upon startup to define server settings and registered notebook paths, and SHALL create a default configuration if none exists.

#### Scenario: Startup with missing configuration
- **WHEN** the application starts and `config.yaml` does not exist in the resolved global configuration directory
- **THEN** the system creates the directory if needed and writes a default valid `config.yaml` with server port and empty notebooks list

#### Scenario: Startup with mounted /data/config volume
- **WHEN** the application starts inside a container where `/data/config` is mounted and `NEWTBOOK_CONFIG_DIR` is unset
- **THEN** the system uses `/data/config/config.yaml` and `/data/config/plugins` for global configuration and plugins

#### Scenario: Startup with NEWTBOOK_CONFIG_DIR override
- **WHEN** `NEWTBOOK_CONFIG_DIR` is set to a custom directory path
- **THEN** the system reads and writes `config.yaml` and `plugins/` inside that directory

#### Scenario: Loading registered notebooks
- **WHEN** the application loads a valid `config.yaml` containing registered notebooks
- **THEN** the system exposes each notebook by unique identifier, display name, and local directory path

### Requirement: Vault-local configuration
The system SHALL inspect each notebook directory for an optional `.newtbook/config.yaml` file and merge vault-specific settings over global defaults.

#### Scenario: Vault contains local configuration
- **WHEN** a notebook contains `.newtbook/config.yaml` with custom vault settings
- **THEN** the system applies the vault-specific overrides for that notebook without altering global configuration

### Requirement: Obsidian vault structure preservation
The system SHALL preserve existing Obsidian vault contents and metadata, and MUST NOT modify, corrupt, or delete files inside `.obsidian/` or `.trash/` directories.

#### Scenario: Browsing vault with Obsidian metadata
- **WHEN** the user views the file tree of a vault containing `.obsidian/` and note files
- **THEN** the system displays the markdown notes and asset files while excluding or protecting `.obsidian/` internal metadata from accidental edits

### Requirement: Note CRUD operations
The system SHALL support creating, reading, updating, renaming, and deleting markdown notes and directories within the active vault.

#### Scenario: Creating and saving a new note
- **WHEN** the user creates a note named `Daily/Today.md` with markdown content
- **THEN** the system creates parent directories if needed and writes the file to the vault filesystem in UTF-8
