# Design

## Context

Newtbook's editor workspace currently renders the active note title above the frontmatter panel or editor. Note management actions (rename, delete) are not directly accessible from the open note view. Additionally, plugins have hooks for custom codeblocks (`registerCodeblockRenderer`), custom views (`registerCustomView`), and settings, but no mechanism to attach note-scoped operations (such as sharing, publishing, or transforming note content). See `proposal.md` for motivation.

## Goals / Non-Goals

**Goals:**
- Provide a responsive kebab menu (`⋮`) positioned to the right of the note title heading.
- Provide a Rename modal supporting simultaneous editing of the frontmatter display title and file system slug/path.
- Provide a Delete confirmation modal preventing accidental data loss.
- Expose `window.newtbook.registerPageAction` in the client plugin API with explicit `'read'` and `'readwrite'` permissions.
- Provide `updateFrontmatter`, `updateBody`, and `updateContent` mutation helpers to `'readwrite'` actions.
- Support `isVisible(ctx)` predicates for conditional display based on tags, status, or path.
- Isolate execution failures with client-side toast notifications and server-side `tracing::error!` logging via `POST /api/plugins/:id/logs`.

**Non-Goals:**
- Modifying arbitrary files outside the currently active note from a page action.
- Automatic link graph refactoring across the entire vault on file rename (can be introduced as an optional follow-up).

## Decisions

### 1. Unified Note Header Component with Kebab Menu
- **Decision**: Create a dedicated `NoteHeader.svelte` component (or integrate into `App.svelte`) rendering the `h1` title and the kebab button in a flex container (`flex items-center justify-between`). The dropdown uses click-outside detection and Escape key listener to close gracefully.
- **Alternatives considered**: Placing the kebab menu in the top application bar. Rejected because top bar actions are notebook-scoped, whereas rename/delete/page-actions are strictly note-scoped.

### 2. Rename Modal for Title and Slug
- **Decision**: Present a unified modal containing two fields: "Display Title" (updates frontmatter `title: ...`) and "File Name / Slug" (invokes `POST /api/notebooks/:id/rename`). A checkbox allows automatic syncing of the slug from the title.
- **Alternatives considered**: Inline click-to-edit heading. Rejected because inline editing makes distinguishing between frontmatter title changes and disk file renames ambiguous.

### 3. Read vs. Read-Write Action Permissions
- **Decision**: Actions declare `access: 'read'` or `access: 'readwrite'`. Read-only actions receive immutable note context (`title`, `notePath`, `frontmatter`, `body`, `content`). Read-write actions additionally receive `updateFrontmatter(patch)`, `updateBody(newBody)`, and `updateContent(rawText)` functions that trigger note persistence and UI sync.
- **Alternatives considered**: Allowing all plugins unrestricted write access. Rejected because explicit declaration clarifies intent and prevents accidental mutations by read-only sharing tools.

### 4. Visibility Predicates Evaluated at Menu Open
- **Decision**: When the kebab menu button is clicked, all registered actions are filtered using `action.isVisible ? action.isVisible(ctx) : true`. The dropdown then displays only matching actions, grouped into built-in actions, plugin actions, and danger actions.
- **Alternatives considered**: Static registration without context. Rejected because plugins like social sharing or publishing need to target specific note types (e.g. `tags: [blog]` or `status: draft`).

### 5. Dual-Layer Error Reporting
- **Decision**: The action runner wraps execution in `try { await action.run(ctx) } catch (err)`. On error, it displays a user toast and sends an error telemetry payload to `POST /api/plugins/:id/logs`.
- **Alternatives considered**: Silently logging to `console.error`. Rejected because users receive no feedback when an action fails, and server administrators cannot diagnose plugin errors from logs.

## Risks / Trade-offs

- **[Risk] Long-running or hanging async plugin actions** → **Mitigation**: Execute actions asynchronously without blocking the UI thread; display a loading indicator on the action while executing.
- **[Risk] Rapid concurrent frontmatter mutations** → **Mitigation**: Route `updateFrontmatter` through the same debounced `assembleNoteContent` and `saveNote` pipeline used by manual editing.
- **[Risk] Server-side log spam from malfunctioning plugins** → **Mitigation**: The backend endpoint validates payload structure and logs via standard `tracing::error!` with plugin identifiers.
