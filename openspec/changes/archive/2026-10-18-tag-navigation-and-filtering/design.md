# Design

## Context

See `proposal.md` for background and motivation. Newtbook serves vaults as local directories of Markdown files with frontmatter and body content. The backend is written in Rust (Axum, Tokio) and already includes an SPA fallback handler in `src/assets.rs`. The frontend is built with Svelte 5 and TypeScript. Notes frequently contain metadata tags in frontmatter and inline `#tag` annotations in markdown paragraphs, but the application lacked an aggregation endpoint, sidebar tag browser, and browser history synchronization.

## Goals / Non-Goals

**Goals:**
- Extract tags accurately from both YAML frontmatter and inline markdown body across all notes in a vault.
- Exclude markdown headings (`# Heading`) and codeblock content from tag extraction.
- Expose a performant `GET /api/notebooks/:id/tags` endpoint returning unique tags, note counts, and note references.
- Present a stacked accordion `TAGS` explorer in `Sidebar.svelte` alongside `FILES`.
- Support multi-tag selection with boolean AND filtering (matching only notes that contain all selected tags).
- Present a clean, dedicated `TagResultsView.svelte` in the workspace body when tags are active.
- Synchronize active note and tag filter selections with the browser URL and HTML5 History API (`pushState` and `popstate`), ensuring bookmarking, page refresh, and the browser Back button work seamlessly.

**Non-Goals:**
- Complex boolean query operators (OR, NOT, nested parentheses) in this phase.
- Persistent database indexing (in-memory aggregation of Markdown files on request is fast and maintains offline-first simplicity).
- Renaming or deleting tags across notes on disk.

## Decisions

### 1. Tag Extraction & Normalization
- **Frontmatter parsing**: Extract YAML `tags` and `tag` fields. Handle array of strings, bullet lists, or comma-separated strings.
- **Body parsing**: Scan markdown body with regular expression matching `(?:^|\s)#([a-zA-Z0-9_\-\/]+)`. Ignore lines beginning with markdown heading hashes (`# `) and strip code blocks.
- **Normalization**: Tags are normalized to lowercase without leading `#` (e.g. `#Plugins/Audio` becomes `plugins/audio`). Within a note, duplicate tags are deduplicated into a `HashSet`.

### 2. Backend Indexing API
- Add `build_tag_index` in `src/vault.rs` that traverses the vault root (skipping `.obsidian`, `.git`, `.newtbook`, `.trash`), reads `.md` files, parses frontmatter and body tags, and builds:
  ```rust
  #[derive(Debug, Clone, Serialize, Deserialize)]
  pub struct TagNoteRef {
      pub path: String,
      pub title: String,
      pub tags: Vec<String>,
  }

  #[derive(Debug, Clone, Serialize, Deserialize)]
  pub struct TagSummary {
      pub tag: String,
      pub count: usize,
      pub notes: Vec<TagNoteRef>,
  }
  ```
- Expose `GET /api/notebooks/:id/tags` in `src/server.rs`.

### 3. Sidebar Accordion Layout (Layout A)
- In `Sidebar.svelte`, introduce collapsible sections:
  - `FILES`: Existing file tree explorer.
  - `TAGS`: List of available tags sorted by note count / alphabetically, with checkboxes and count badges.
- Users can collapse either section to optimize vertical screen space.

### 4. Tag Results View & AND Filtering
- When `selectedTags.length > 0`, `App.svelte` renders `<TagResultsView />` instead of the note editor.
- The view calculates the intersection of matching notes (notes containing every tag in `selectedTags`).
- Displays active tag chips with individual remove buttons, a "Clear all" button, and note cards showing title, vault path, tags, and last updated time.
- Clicking a note card transitions to that note in `<Editor />`.

### 5. Client-Side Routing & Browser History
- Define friendly URLs:
  - Note view: `/vault/:vaultId/notes/:notePath`
  - Tag filter: `/vault/:vaultId?tags=tag1,tag2`
- When the user selects a note or applies tag filters, Newtbook calls `history.pushState`.
- Listen for `window.addEventListener('popstate', ...)`:
  - If navigating back to a URL with `?tags=...`, restore `selectedTags` and display `TagResultsView`.
  - If navigating to a note URL, open that note in the editor.
- On initial page load or page refresh (F5), parse `window.location.pathname` and `searchParams` to rehydrate state seamlessly via the SPA fallback handler in `src/assets.rs`.

## Risks / Trade-offs

- [Risk: Large vaults with thousands of notes causing scan latency] → Vault directory walk only reads Markdown files; text parsing in Rust is sub-10ms for hundreds of notes. Tag summaries can be re-fetched on file change events.
- [Risk: Collision with codeblock syntax or color hex codes] → Fenced code blocks and inline code spans are stripped prior to body regex scanning; tag regex requires preceding whitespace or start of line and non-numeric initial segment.
