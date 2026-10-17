# Design

## Context

Newtbook's editor utilizes CodeMirror 6 with a custom live preview plugin in `frontend/src/lib/editor/livePreview.ts` and a theme in `frontend/src/lib/components/Editor.svelte`. Currently, fenced code blocks are only styled with a plain line background class (`.cm-codeblock-line`), leaving markdown backticks visible at all times and lacking nested multi-language syntax coloring.

See `proposal.md` for user motivation and problem definition.

## Goals / Non-Goals

**Goals:**
- Provide a clean, full-width header bar above fenced code blocks in live preview viewing mode.
- Display the detected language name on the left (e.g., `Rust`, `Bash`, `TypeScript`, `Python`), or italicized `plain text` when no language tag is provided.
- Include a "Copy" button in the header bar with temporary feedback ("Copied!") on click.
- Seamlessly reveal opening and closing backtick fence lines for in-place editing when the user navigates into the code block.
- Enable syntax highlighting across popular languages (`shell`/`bash`, `js`, `ts`, `rust`, `md`, `json`, `yaml`, `toml`, `python`, etc.) by integrating `@codemirror/language-data`.
- Maintain full offline operation within Docker without remote CDN or runtime network dependencies.

**Non-Goals:**
- Interfering with custom plugin codeblock renderers (e.g. `youtube` or `mermaid`), which remain full widget replacements.
- Adding in-editor code execution, linters, or REPL execution runners.

## Decisions

### 1. Code Block Header Bar as a CodeMirror Widget
- **Choice**: Implement `CodeBlockHeaderWidget extends WidgetType` in `livePreview.ts`.
- **Rationale**: An interactive widget can host DOM event listeners (such as the "Copy" button), display localized language labels, and maintain consistent styling across browsers.
- **Alternatives Considered**:
  - *CSS pseudo-elements (`::before` / `::after`)*: Cannot host interactive click handlers for clipboard copying or dynamic feedback states.

### 2. Multi-Language Syntax Coloring via `@codemirror/language-data`
- **Choice**: Install and configure `@codemirror/language-data` as `codeLanguages` in `markdown({ codeLanguages: languages })`.
- **Rationale**: Provides automatic parser resolution for 100+ languages and their aliases (e.g., `sh`, `bash`, `js`, `ts`, `rs`, `md`, `yml`). CodeMirror 6 parses the inner code tokens and automatically applies matching tags that our existing `newtbookHighlightStyle` colors.
- **Alternatives Considered**:
  - *Manual single-language imports*: Importing individual packages (`@codemirror/lang-rust`, etc.) individually requires redundant wiring and fails to support common aliases.

### 3. Fenced Code Decoration & Cursor Toggling
- **Choice**: In `livePreview.ts`, when iterating over `FencedCode` nodes:
  - Check whether `selection.from <= node.to && selection.to >= node.from`.
  - **When cursor touches the block (editing mode)**:
    - Retain line styling (`.cm-codeblock-line`) and show raw backtick fence lines styled with `cm-formatting`.
  - **When cursor is outside the block (viewing mode)**:
    - Replace the opening fence line with `Decoration.replace({ widget: new CodeBlockHeaderWidget(lang, code) })`.
    - Replace the closing fence line with `Decoration.replace({})` to hide the trailing backticks.
    - Style inner code lines with `.cm-codeblock-line`.

## Risks / Trade-offs

- **[Risk]** Dynamic chunk loading in offline/containerized environments.
  → **Mitigation**: Vite bundles all imported `@codemirror/language-data` parser assets during `npm run build`, producing local assets embedded directly into the Rust server binary. No external network access is needed at runtime.
- **[Risk]** Browser clipboard API restrictions on non-secure origins (HTTP).
  → **Mitigation**: Implement `navigator.clipboard?.writeText(code)` with a fallback to a temporary `textarea` selection and `document.execCommand('copy')` if clipboard API is unavailable.
- **[Risk]** Line height or cursor jumping when toggling between header bar and backticks.
  → **Mitigation**: Align padding and margins on `.cm-codeblock-header` and `.cm-codeblock-line` in `app.css` to prevent layout shift.
