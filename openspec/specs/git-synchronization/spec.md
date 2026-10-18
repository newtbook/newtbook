# Git Synchronization Specification

## Purpose

Provides Git repository tracking for notebooks, supporting automatic pulling, manual committing with automatic pushing, and interactive two-pane conflict resolution.

## Requirements

### Requirement: Repository detection and status tracking
The system SHALL detect whether an active notebook contains an initialized Git repository with configured remotes, and SHALL expose the current branch, dirty working state, and sync status to the UI.

#### Scenario: Vault with active Git repository
- **WHEN** a notebook directory contains a valid `.git` directory and remote origin
- **THEN** the system displays the active branch name and sync status indicators in the user interface

### Requirement: Automatic background pull
The system SHALL periodically and upon vault opening attempt to fetch remote changes and fast-forward the local branch if no conflicts exist.

#### Scenario: Clean remote changes available
- **WHEN** the remote tracking branch has new commits and the local branch can fast-forward cleanly
- **THEN** the system fast-forwards local HEAD and reloads updated notes in the workspace

### Requirement: User-initiated commit with automatic push
The system SHALL provide an explicit commit action that prompts or defaults a commit message, commits dirty changes, and automatically pushes committed changes to the remote branch.

#### Scenario: Committing note changes
- **WHEN** the user invokes the commit action with a commit message
- **THEN** the system stages modified files, creates a commit, and immediately pushes the commit to the tracking remote

### Requirement: Two-pane conflict resolution interface
The system SHALL detect merge or pull conflicts, halt automatic operations, and present a two-pane conflict interface displaying local ("Ours") and remote ("Theirs") versions alongside an editable merged preview.

#### Scenario: Conflict encountered during sync
- **WHEN** pulling or reconciling remote changes produces a conflict in a note file
- **THEN** the system opens the conflict resolution interface showing the local version, the incoming remote version, and an editable preview pane

#### Scenario: Finalizing conflict resolution
- **WHEN** the user resolves conflicted sections in the preview pane and clicks resolve
- **THEN** the system saves the merged result, marks the conflict resolved, commits the resolution, and pushes to remote
