# Design

## Context

See `proposal.md` for background on the CodeMirror 6 `RangeError` triggered by cross-line replacement decorations in `ViewPlugin`.

## Goals / Non-Goals

**Goals:**
- Eliminate `RangeError: Decorations that replace line breaks may not be specified via plugins`.
- Allow notes containing custom codeblocks (like `Plugins/YouTube Integration` and `Plugins/Custom Codeblocks`) to load and render cleanly.
- Ensure raw 11-character YouTube video IDs (`dQw4w9WgXcQ`) are recognized and rendered by the default YouTube plugin.

**Non-Goals:**
- Refactoring the entire `createLivePreviewPlugin` into a `StateField`.
- Modifying standard multi-language syntax highlighting code blocks.

## Decisions

### 1. Line-by-Line Decoration for Custom Codeblocks
- **Choice**: Instead of a single `Decoration.replace` from `node.from` to `node.to`, decompose the decoration into line-scoped pieces:
  - Opening fence line: `Decoration.replace({ widget: new CustomCodeblockWidget(...) })` replacing `firstLine.from` to `firstLine.to`, with line class `cm-custom-codeblock-line`.
  - Body and closing fence lines: `Decoration.replace({})` replacing each line's text from `curLine.from` to `curLine.to`, with line class `cm-custom-codeblock-hidden` (`display: none !important;`).
- **Rationale**: CodeMirror 6 forbids `ViewPlugin` decorations from spanning line breaks (`\n`). By keeping replacements within individual line boundaries, all operations are completely legal within `ViewPlugin`.

### 2. Flexible Video ID Resolution in YouTube Plugin
- **Choice**: Check if the codeblock body matches `/^[\w-]{11}$/`. If so, use it directly as the `videoId`; otherwise parse the YouTube URL.
- **Rationale**: Supports both raw IDs (`dQw4w9WgXcQ`) as used in the showcase notebook and full URLs (`https://youtube.com/watch?v=...`).

## Risks / Trade-offs

- [Risk: Cursor interaction with hidden lines] → When `cursorTouches` is true (`selection.from <= node.to && selection.to >= node.from`), the live preview custom codeblock logic is bypassed and standard edit-mode lines are rendered, exposing the full editable fence block.
