# Design

## Context

Newtbook stores notes on disk as standard markdown files with optional YAML frontmatter delimiters (`---`). Previously, the full file content including frontmatter was fed into the main CodeMirror markdown editor, causing the frontmatter delimiters to render as horizontal rule widgets (`<hr>`) and leading to confusing editing workflows. See `proposal.md` for motivation.

## Goals / Non-Goals

**Goals:**
- Decouple frontmatter editing from the markdown body editor so that the main editor handles pure markdown.
- Provide an in-panel CodeMirror YAML editor with syntax highlighting (`@codemirror/lang-yaml`), line numbers, and dark theme support.
- Render note titles contextually: as an `h1` above the panel in View mode, and inside the panel YAML editor during Edit mode.
- Render a one-line summary (`Author`, `Created`, `Updated`) when the panel is collapsed via `[Hide]`.
- Maintain `created` and `updated` timestamps automatically, preventing manual edits in the frontmatter editor.

**Non-Goals:**
- Introducing custom proprietary frontmatter formats that deviate from standard YAML delimiters (`---`).
- Enforcing strict schemas on arbitrary user metadata properties beyond standard fields (`title`, `tags`, `aliases`, `author`, `created`, `updated`).

## Decisions

### 1. Separation of Frontmatter and Markdown Body in Frontend State
- **Decision**: `App.svelte` maintains `activeFrontmatter` and `activeBody` separately. The markdown `Editor` receives only `activeBody`, while `FrontmatterPanel` receives `activeFrontmatter`. On save, `assembleNoteContent` rejoins them with standard `---\n${frontmatter}\n---\n\n${body}` syntax.
- **Alternatives considered**: Passing full note content to the markdown editor and attempting to conceal frontmatter with custom line decorations. Rejected because syntax highlighting, cursor movements, and line widgets across delimiters create complex edge cases.

### 2. In-Panel CodeMirror YAML Editor with Svelte Action
- **Decision**: Mount a CodeMirror 6 editor instance using a Svelte action (`use:setupYamlEditor`) when `isEditing` is true. Configure it with `@codemirror/lang-yaml`, `HighlightStyle`, line numbers, and dark theme.
- **Alternatives considered**: Using a plain `<textarea>` for YAML. Rejected because it lacks syntax highlighting, monospace gutters, and undo/redo keyboard commands.

### 3. Automatic Timestamps via Backend Metadata and Frontend Assembler
- **Decision**: Backend `read_note` extracts filesystem creation and modification timestamps (`created_at` and `updated_at`). Frontend `assembleNoteContent` automatically injects `created` on initial save and updates `updated` to the current timestamp on every save. In Edit mode, `created` and `updated` lines are filtered out of the CodeMirror editor and displayed in a read-only banner.
- **Alternatives considered**: Allowing users to manually type dates into the YAML editor. Rejected because manual edits conflict with automatic tracking and can result in invalid date formats.

### 4. Dynamic One-Line Summary on Panel Collapse
- **Decision**: When `!isOpen`, render a compact summary row beneath the header bar showing `Author: <author> • Created: <date> • Updated: <date>`.
- **Alternatives considered**: Placing the summary inside the header bar next to the button. Rejected because long author names or smaller screens cause header wrapping and displace the action buttons.

## Risks / Trade-offs

- **[Risk] Accidental duplication of YAML delimiters if user types `---`** → **Mitigation**: `assembleNoteContent` and `getEditableYaml` strip leading/trailing `---` delimiters before saving or mounting the editor.
- **[Risk] Filesystem lack of creation time support on older Linux kernels** → **Mitigation**: Backend `read_note` falls back from `meta.created()` to `meta.modified()`, and frontend preserves any existing `created` frontmatter entry.
