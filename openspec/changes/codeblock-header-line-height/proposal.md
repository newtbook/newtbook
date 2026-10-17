# Proposal

## Why

In CodeMirror 6 live preview, replacing the opening fence line with `CodeBlockHeaderWidget` causes CodeMirror to inject inline `cm-widgetBuffer` image elements before and after the widget. Because the line was in a standard block formatting context, these inline buffer images formed separate 1em-tall anonymous line boxes above and below the header div, inflating the header line height to ~60px with ~1em of unwanted vertical gap around the text and copy button.

## What Changes

- Apply flex layout to `.cm-codeblock-header-line` (`display: flex !important; align-items: center !important;`) so child elements align on a single horizontal row without creating extraneous line boxes.
- Suppress the layout impact of CodeMirror's `.cm-widgetBuffer` images within `.cm-codeblock-header-line` (`display: none !important;`).
- Collapse the header line height from ~60px down to ~24px, snug with the header content and padding.

## Capabilities

### New Capabilities
- `editor-workspace`: Snug code block header line height without phantom widget buffer margins.

### Modified Capabilities

## Impact

- Frontend stylesheet: `frontend/src/app.css` (`.cm-codeblock-header-line` and child buffer rules).
- Visual editor presentation: Eliminates the 1em top and bottom vertical gaps around the code block header text and copy button.
