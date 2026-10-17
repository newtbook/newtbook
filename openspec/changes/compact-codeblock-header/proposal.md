# Proposal

## Why

The current code block header bar consumes excessive vertical spacing due to loose padding and margins above and below. Furthermore, the copy button contains an icon that clutters the interface; simplifying it to a clean, text-only button creates a more compact, distraction-free reading experience.

## What Changes

- **Compact Header Spacing**: Tighten the vertical padding, margins, and line heights of the codeblock header bar (`.cm-codeblock-header-line`) and code container boundaries.
- **Text-Only Copy Button**: Remove the icon (`📋` / `✅`) from the copy button in `CodeBlockHeaderWidget`, rendering concise text labels ("Copy" / "Copied!").
- **Proportional Container Padding**: Balance top and bottom padding of the codeblock container to ensure code snippets feel tightly integrated within the note without wasting vertical space.

## Capabilities

### New Capabilities
<!-- None -->

### Modified Capabilities
- `editor-workspace`: Refines live preview code block styling to be compact and changes the copy button to text-only.

## Impact

- **Frontend Code**: Updates `CodeBlockHeaderWidget` in `frontend/src/lib/editor/livePreview.ts`.
- **Styles**: Tightens spacing rules in `frontend/src/app.css`.
