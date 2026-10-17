# Proposal

## Why

Editing frontmatter directly in the markdown editor was confusing and error-prone because triple-hyphen delimiters (`---`) conflicted with markdown horizontal rule widgets, and notes displayed frontmatter redundantly in a static box above the editor. Additionally, users need a seamless way to inspect, edit, and collapse frontmatter with clear title display rules, automatic creation/modification timestamps, and a concise summary when the panel is hidden.

## What Changes

- Rename the metadata panel from "Metadata Properties" to `frontmatter`.
- Add an `[Edit]` / `[View]` toggle to the frontmatter panel.
- In Edit mode:
  - Edit frontmatter directly inside the panel using a CodeMirror editor with YAML syntax highlighting (`@codemirror/lang-yaml`), line numbers, and dark theme support.
  - Render the note title inside the panel within the editable YAML (`title: ...`), hiding the title heading above the panel.
  - Automatically maintain `created` and `updated` timestamps as non-editable properties (displaying a read-only banner in the editor).
- In View mode:
  - Render the note title as an `h1` heading above the panel.
  - Exclude the `title` property from the panel's internal properties list to avoid duplicate headers.
  - Render tags and aliases as interactive pill badges alongside custom key-value properties.
- When hidden:
  - Display a clean one-line summary in the collapsed panel showing `Author`, `Created date`, and `Updated date`.
- Backend support:
  - Return `created_at` and `updated_at` timestamps in `NoteDetail` based on filesystem metadata (`modified()` and `created()`).
- Editor decoupling:
  - The markdown editor receives and edits only the note `body`, eliminating frontmatter delimiter conflicts in live preview. Frontmatter and body are reassembled cleanly on note save.

## Capabilities

### New Capabilities
- `editor-workspace`: WYSIWYG live preview editor, wikilink navigation, and interactive frontmatter management with YAML editing, automatic timestamp tracking, and collapsed summaries.

## Impact

- Frontend: `FrontmatterPanel.svelte`, `App.svelte`, `types.ts`, `@codemirror/lang-yaml`, `js-yaml`.
- Backend: `src/note.rs` (`NoteDetail` timestamps).
- Documentation: Showcase notebook (`06 - Frontmatter & Metadata.md`).
