# Design

## Context

Newtbook's server architecture parses user global configuration from `~/.config/newtbook/config.yaml` (`GlobalConfig`) and per-vault configuration from `<vault>/.newtbook/config.yaml` (`VaultLocalConfig`). Plugins are discovered dynamically from `~/.config/newtbook/plugins/` by reading their `manifest.json`. Active browser sessions connect to `/ws` for live file and vault event notifications.

See `proposal.md` for motivation and `specs/settings-management/spec.md` for formal requirement contracts.

## Goals / Non-Goals

**Goals:**
- Provide a typed, declarative schema format for settings shared identically between core Newtbook and installed plugins.
- Support 3 distinct scoping behaviors: `global_only`, `global_with_override`, and `project_only`.
- Automatically compute and return evaluated setting values per notebook.
- Implement live reactivity: instantly propagate setting updates across WebSocket to live frontend components and plugin hooks without requiring page refreshes.
- Provide a clean, modal-based Settings UI in the Svelte frontend with category tabs, typed input controls, and clear inheritance/override indicators.

**Non-Goals:**
- Creating an external cloud sync service or user account authentication system for settings.
- Arbitrary code execution or runtime-compiled validation scripts in schemas (validation is schema-driven by type, range, and enum constraints).

## Decisions

### 1. Schema Definition & Registration
- **Choice**: Declarative schema objects defined in Rust for `core` and in `manifest.json` under `"settings"` for plugins.
- **Rationale**: Keeps plugin inspection fast and safe without executing untrusted JS at startup. The backend can validate incoming updates against schemas prior to disk persistence.
- **Alternatives Considered**:
  - *Dynamic JS registration (`newtbook.registerSettings`)*: Rejected because the backend wouldn't know the schema until client-side JS executes, making server-side validation and initial server-rendered state impossible.

### 2. YAML Storage Structure
- **Choice**: Store values in a `settings` mapping in both `GlobalConfig` and `VaultLocalConfig`:
  ```yaml
  settings:
    core:
      editor_font_size: 16
      line_wrapping: true
    youtube-embed:
      default_width: 800
  ```
- **Rationale**: Keeps human-readability, git friendliness, and compatibility with Obsidian vault conventions. If a notebook override is removed ("Reset to Global"), the key is deleted from the vault's `settings.<namespace>` mapping.

### 3. Resolution Algorithm
- When evaluating setting `S` for active notebook `N`:
  1. If `S.scope == "project_only"`:
     `return N.settings[S.namespace]?[S.key] ?? S.default`
  2. If `S.scope == "global_only"`:
     `return Global.settings[S.namespace]?[S.key] ?? S.default`
  3. If `S.scope == "global_with_override"`:
     If `N.settings[S.namespace]?[S.key]` is present, return it.
     Otherwise return `Global.settings[S.namespace]?[S.key] ?? S.default`.

### 4. Live Synchronization via Existing WebSocket
- **Choice**: Reuse the existing Axum `/ws` connection. When a setting is updated via `PATCH /api/settings`, the server persists the change and broadcasts:
  ```json
  {
    "kind": "setting_changed",
    "namespace": "core",
    "key": "editor_font_size",
    "notebook_id": "showcase",
    "evaluated_value": 16
  }
  ```
- **Rationale**: Avoids maintaining a secondary WebSocket or polling connection. The frontend socket listener already handles note update events and can route setting events with minimal overhead.

### 5. Frontend Svelte Store & Plugin Reactivity
- **Choice**: Maintain a single writable `settings` store in `frontend/src/lib/stores/settings.ts`.
- **Rationale**:
  - Components like `Editor.svelte` can bind CodeMirror extensions directly to `$settings.core.editor_font_size` and `$settings.core.line_wrapping`.
  - The plugin registry (`window.newtbook`) exposes `getSetting(key, namespace)` which reads from the active evaluated store, and `onSettingChange(key, callback)` which subscribes to store updates.

## Risks / Trade-offs

- **[Concurrent Config Writes]** → Multiple tabs editing settings simultaneously could cause lost updates if writing entire files naively.
  *Mitigation*: The backend synchronizes file writes with tokio `RwLock` and performs partial dictionary merges before serializing YAML to disk.
- **[Corrupted Plugin Manifests]** → A malformed `"settings"` block in a plugin manifest could fail to load.
  *Mitigation*: Schema validation logs warnings for invalid plugin settings entries while preserving remaining valid settings and core options.
- **[Client Script Timing]** → A plugin might query `newtbook.getSetting` before the initial settings payload finishes loading.
  *Mitigation*: Ensure settings are loaded or pre-fetched in `App.svelte` during initial mount before `pluginRegistry.loadInstalledPlugins()` executes.

## Migration Plan

1. Existing global `config.yaml` and vault `.newtbook/config.yaml` files will deserialize safely using Serde default values for the newly added `settings` fields (`#[serde(default)]`).
2. Existing vaults without settings will inherit all global settings and schema defaults automatically.
