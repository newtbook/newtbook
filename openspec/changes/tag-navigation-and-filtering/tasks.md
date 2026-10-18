# Tasks

## 1. Backend Tag Extraction & Indexing API

- [x] 1.1 Implement frontmatter and inline body tag extraction in `src/note.rs`, verifying with unit tests for YAML lists/strings, inline `#tag` tokens, and exclusion of markdown headings and code blocks
- [x] 1.2 Implement `build_tag_index` in `src/vault.rs` to traverse vault `.md` files and aggregate unique tags with note counts and note references, verifying with vault integration tests
- [x] 1.3 Add `GET /api/notebooks/:id/tags` endpoint and handler in `src/server.rs`, verifying with automated API tests

## 2. Frontend Tag Types, API, and Sidebar Accordion

- [x] 2.1 Define `TagSummary` and `TagNoteRef` in `frontend/src/lib/types.ts` and implement `fetchTags` in `frontend/src/lib/api.ts`
- [x] 2.2 Update `frontend/src/lib/components/Sidebar.svelte` with collapsible `FILES` and `TAGS` accordion sections, displaying tags with note counts and multi-selection toggle checkboxes

## 3. Tag Filter Results View & Browser History Routing

- [x] 3.1 Create `frontend/src/lib/components/TagResultsView.svelte` displaying active tag chips, clear filter action, result count, and matching note cards (AND intersection filter) with click-to-open navigation
- [x] 3.2 Update `frontend/src/App.svelte` to integrate tag fetching, filter state, view switching between note editor and tag results view, and URL history management (`pushState` and `popstate`) for note paths (`/vault/:id/notes/:path`) and tag queries (`/vault/:id?tags=...`)

## 4. End-to-End Verification & Build

- [x] 4.1 Verify clean frontend compilation with `npm run build` and backend tests with `cargo test`
- [x] 4.2 Rebuild Docker container with `docker compose up -d --build` and verify in Playwright that tag selection filters notes with AND logic, note navigation opens the editor, and the browser Back button preserves tag filters
