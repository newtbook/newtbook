# Spec Delta

## Purpose

Provides a responsive and compact Markdown editor workspace with live preview decorations.

## ADDED Requirements

### Requirement: Snug code block header line height
The system SHALL render the code block header line with a snug vertical line height without extraneous empty vertical gaps above or below the header content.

#### Scenario: Viewing a snug code block header in live preview
- **WHEN** a note containing a fenced code block is viewed in live preview
- **THEN** the code block header line renders with its contents vertically centered and a snug line height matching its content and padding, without phantom buffer gaps on top or bottom
