# Proposal

## Why

Users currently lack contextual page-level operations directly from the note header, having to rely exclusively on external file tree actions for renaming or deleting notes. Furthermore, plugins currently have no hook to inject note-level actions (such as social sharing, publishing to webhooks, running AI summaries, or formatting content). Adding a title-adjacent kebab menu with extensible page actions bridges this gap, enabling both built-in note lifecycle management and dynamic third-party plugin capabilities.

## What Changes

- Add a kebab menu button (`⋮`) to the right of the note title header in the main workspace view.
- Built-in note actions:
  - **Rename (Title and Slug)**: Open a modal to rename the frontmatter display title and/or disk filename slug, updating the vault file and note frontmatter.
  - **Delete Note**: Present a confirmation modal warning that deletion is permanent, then remove the file from disk and navigate to the next available note.
- Extensible Plugin Page Action Hooks:
  - Expose `window.newtbook.registerPageAction(action)` in the plugin API.
  - Support explicit access levels: `'read'` (read-only note context) and `'readwrite'` (exposing `updateFrontmatter`, `updateBody`, and `updateContent` mutators).
  - Support conditional visibility via `isVisible(ctx)` based on frontmatter tags, status, or note path.
  - Implement client-side error isolation with user toasts, alongside server-side error logging via `POST /api/plugins/:id/logs` recorded in server tracing logs.

## Capabilities

### New Capabilities
- `editor-workspace`: Contextual note kebab menu in the note header providing note rename (title and slug) and confirmed note deletion.
- `plugin-system`: Dynamic page action hook registration with read/readwrite permissions, conditional visibility filtering, and server-side error logging.

## Impact

- Frontend:
  - `frontend/src/lib/components/NoteHeader.svelte` or `App.svelte` / `FrontmatterPanel.svelte` (kebab menu button & dropdown).
  - `frontend/src/lib/components/RenameModal.svelte` and `DeleteConfirmModal.svelte`.
  - `frontend/src/lib/plugins/registry.ts` (`PageAction` interface, `registerPageAction`).
- Backend:
  - `src/server.rs`: `POST /api/plugins/:id/logs` endpoint for client plugin error reporting.
- APIs:
  - Existing `POST /api/notebooks/:id/rename` and `DELETE /api/notebooks/:id/notes/*path` wired into the frontend UI.
