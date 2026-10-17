# Tasks

## 1. Backend Server-Side Plugin Error Logging

- [x] 1.1 Add `POST /api/plugins/:id/logs` endpoint in `src/server.rs` logging plugin errors via `tracing::error!` and verify with test
- [x] 1.2 Verify `cargo test` passes across all backend tests

## 2. Plugin Registry and Page Action API

- [x] 2.1 Define `PageAction`, `ReadPageActionContext`, and `ReadWritePageActionContext` types in `frontend/src/lib/plugins/registry.ts`
- [x] 2.2 Implement `registerPageAction` on `PluginRegistry` and expose on `window.newtbook`
- [x] 2.3 Implement guarded action runner with client toast notification and `POST /api/plugins/:id/logs` reporting

## 3. UI Kebab Menu and Modal Components

- [x] 3.1 Create `NoteHeader.svelte` rendering the title and kebab dropdown button (`⋮`) with click-outside and Escape key handling
- [x] 3.2 Implement `RenameModal.svelte` supporting editing display title and slug with file existence check
- [x] 3.3 Implement `DeleteConfirmModal.svelte` with confirmation prompt and permanent deletion warning
- [x] 3.4 Wire built-in actions and dynamic plugin actions into the dropdown with `isVisible` filtering and separators

## 4. End-to-End Verification

- [x] 4.1 Build frontend with `npm run build` and ensure zero TypeScript or Svelte compiler errors
- [x] 4.2 Rebuild and run Docker container with `docker compose up -d --build`
- [x] 4.3 Verify kebab menu, rename modal, delete confirmation, and a sample plugin action in Playwright
