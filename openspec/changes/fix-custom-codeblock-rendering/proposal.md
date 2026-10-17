# Proposal

## Why

When viewing notes that contain plugin-contributed custom codeblocks (such as `Plugins/YouTube Integration` and `Plugins/Custom Codeblocks`), CodeMirror 6 threw `RangeError: Decorations that replace line breaks may not be specified via plugins`. This uncaught exception crashed the editor's update cycle, causing the note content to remain frozen on previously viewed notes. Additionally, the built-in YouTube codeblock renderer failed on raw 11-character video IDs (such as `dQw4w9WgXcQ`).

## What Changes

- Modify `FencedCode` visitor in `frontend/src/lib/editor/livePreview.ts` to decorate custom codeblocks line-by-line instead of spanning multiple lines across line breaks:
  - First line: replace opening line with `CustomCodeblockWidget` and mark with `.cm-custom-codeblock-line`.
  - Content and closing lines: replace line text with empty decoration and mark with `.cm-custom-codeblock-hidden` (`display: none !important;`).
- Add CSS rules in `frontend/src/app.css` for `.cm-custom-codeblock-line` and `.cm-custom-codeblock-hidden`.
- Update `frontend/src/lib/plugins/registry.ts` to accept raw 11-character YouTube video IDs as well as full YouTube URLs.

## Capabilities

### New Capabilities
- `plugin-system`: Reliable rendering of custom codeblock plugin widgets in live preview without line-break decoration errors.

### Modified Capabilities

## Impact

- Frontend editor: `frontend/src/lib/editor/livePreview.ts` (custom codeblock decoration).
- Frontend styles: `frontend/src/app.css` (custom codeblock line display).
- Frontend plugin registry: `frontend/src/lib/plugins/registry.ts` (YouTube video ID resolution).
