# Tasks

## 1. Backend Timestamp Metadata

- [x] 1.1 Add `created_at` and `updated_at` to `NoteDetail` in `src/note.rs` and verify unit tests pass with `cargo test`
- [x] 1.2 Extract file metadata creation and modification times in `read_note` and verify via API tests

## 2. Frontend Dependencies and State Separation

- [x] 2.1 Add `@codemirror/lang-yaml` and `js-yaml` dependencies and verify `npm run build` succeeds
- [x] 2.2 Update `frontend/src/lib/types.ts` to include `created_at` and `updated_at` on `NoteDetail`
- [x] 2.3 Refactor `App.svelte` to maintain `activeFrontmatter` and `activeBody` separately and verify note loading/saving

## 3. Frontmatter Panel Implementation

- [x] 3.1 Rename "Metadata Properties" to `frontmatter` and add `[Edit]` / `[View]` toggle in `FrontmatterPanel.svelte`
- [x] 3.2 Implement CodeMirror YAML editor with syntax highlighting, line numbers, and dark theme in `FrontmatterPanel.svelte`
- [x] 3.3 Implement title rendering above the panel in View mode and inside the YAML editor in Edit mode
- [x] 3.4 Implement automatic non-editable timestamps banner in Edit mode and auto-update in `assembleNoteContent`
- [x] 3.5 Implement one-line summary (`Author`, `Created`, `Updated`) when panel is collapsed via `[Hide]`

## 4. Verification and Documentation

- [x] 4.1 Update Showcase note `06 - Frontmatter & Metadata.md` with interactive panel documentation
- [x] 4.2 Verify frontend builds cleanly with `npm run build`
- [x] 4.3 Verify end-to-end functionality in running container using Playwright (View mode, Edit mode, and Collapsed summary)
