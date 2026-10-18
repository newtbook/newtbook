# Proposal

## Why

Notes in Newtbook currently support tags in frontmatter and inline markdown, but there is no mechanism to browse, inspect, or discover notes by tag. Users need a convenient way in the navigation panel to view all available tags, filter notes matching single or multiple tags simultaneously, and share or bookmark filtered views using friendly, browser-history-compatible URLs.

## What Changes

- Add backend tag extraction and indexing in Rust covering both YAML frontmatter (`tags: [...]`, bullet lists, `tag:`) and inline markdown body tags (`#tag`, `#tag/subtag`, excluding headings and codeblocks).
- Expose a `GET /api/notebooks/:id/tags` endpoint returning the vault's unique tags with note counts and note references.
- Update the left-hand navigation sidebar (`Sidebar.svelte`) to include a stacked, collapsible `TAGS` section alongside `FILES`.
- Support multi-tag selection with strict AND intersection filtering (notes containing all selected tags).
- Introduce a main body Filtered Notes Results view displayed when one or more tags are selected, listing matching notes with title, path, date, and tags. Clicking any note opens it directly in the editor.
- Introduce client-side URL routing and HTML5 History management (`/vault/:vaultId/notes/:notePath` and `/vault/:vaultId?tags=tag1,tag2`) so refreshing the page reloads the exact note or tag filter, and clicking browser **Back** returns to the tag filter results view.

## Capabilities

### New Capabilities
- `tag-system`: Tag indexing from frontmatter and markdown body, backend tag aggregation API, sidebar tag navigation, multi-tag AND filtering, and URL-based browser history navigation.

### Modified Capabilities
<!-- None -->

## Impact

- **Backend**:
  - `src/note.rs`: Add frontmatter and inline tag parsing logic.
  - `src/vault.rs`: Add vault-wide tag aggregation functionality.
  - `src/server.rs`: Add `GET /api/notebooks/:id/tags` route and handler.
- **Frontend**:
  - `frontend/src/lib/types.ts`: Define `TagSummary` and related types.
  - `frontend/src/lib/api.ts`: Add `fetchTags(notebookId)` API call.
  - `frontend/src/lib/components/Sidebar.svelte`: Add collapsible `TAGS` section with multi-select checkboxes/chips.
  - `frontend/src/lib/components/TagResultsView.svelte`: Create new view displaying filtered notes matching active tags.
  - `frontend/src/App.svelte`: Integrate tag fetching, filter state, view switching, and URL routing (`pushState` / `popstate`).
