# Spec Delta

## ADDED Requirements

### Requirement: Compact code block header bar with text-only copy action
The system SHALL render a compact code block header bar with reduced vertical padding and a text-only copy button without graphical icons.

#### Scenario: Viewing a compact header bar
- **WHEN** a note containing a fenced code block is viewed in live preview
- **THEN** the header bar renders with compact vertical padding and margins, displaying the language identifier (or italicized "plain text") on the left and a text-only "Copy" button without icons on the right

#### Scenario: Copying code with text-only feedback
- **WHEN** the user clicks the "Copy" button in the compact header bar
- **THEN** the code is copied to the clipboard and the button temporarily updates to display "Copied!" using text only without emoji or graphical icons
