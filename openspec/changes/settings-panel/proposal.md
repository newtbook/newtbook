# Proposal

## Why

Newtbook currently lacks a centralized way for users to view and modify application settings, customize editor preferences (such as typography size or line wrapping), or manage vault-specific configurations. Furthermore, as plugins are introduced into Newtbook, they require a standardized, declarative mechanism to declare their configurable options, define scope policies (global vs notebook-override vs notebook-only), and query evaluated settings seamlessly while supporting live reactivity without page reloads.

## What Changes

- **Declarative Settings Schema Engine**: Introduce a unified settings schema format supporting multiple data types (`string`, `number`, `boolean`, `select`, `string_list`) and scoping models (`global_only`, `global_with_override`, `project_only`).
- **Unified Core & Plugin Settings**: Newtbook core options (such as editor font size, line wrapping, vim mode, git sync intervals, and default note) and installed plugin options are declared and processed through the exact same schema mechanics.
- **Hierarchical Settings Evaluation**: Provide a backend evaluation service that resolves settings based on their declared scope policy, checking project overrides, falling back to global settings, and defaulting to schema definitions.
- **Settings REST API & Live WebSocket Broadcast**: Provide endpoints to query schemas, inspect evaluated settings per vault, and persist updates. Broadcast setting changes over WebSocket so frontend components and plugins react in real time.
- **Frontend Settings Panel UI**: Add a clean, accessible Settings Modal/Panel in the Svelte frontend allowing users to view and edit both Global Settings and Vault-Specific Overrides with clear inheritance indicators (`Inherited from Global` vs `Custom Override`).
- **Plugin JavaScript Runtime API**: Expose `newtbook.getSetting(key)` and `newtbook.onSettingChange(key, callback)` so plugins can easily query evaluated settings and react dynamically to changes.

## Capabilities

### New Capabilities
- `settings-management`: Manages declarative setting schemas, evaluates scoped settings hierarchy (global, override, and project-only), persists configuration to disk, broadcasts live setting updates over WebSocket, and provides a user-facing settings panel.

### Modified Capabilities
<!-- None: No existing specs are modified. -->

## Impact

- **Backend**:
  - `src/config.rs`: Expand `GlobalConfig` and `VaultLocalConfig` to persist typed setting dictionaries (`settings: { [namespace]: { [key]: value } }`).
  - `src/plugin.rs`: Parse declarative `"settings"` arrays from plugin `manifest.json` files.
  - `src/server.rs`: Add `/api/settings` endpoints and wire setting modification events into the WebSocket broadcaster.
- **Frontend**:
  - Svelte components: Add `SettingsModal.svelte` and a Settings trigger button in the sidebar.
  - Svelte stores: Add reactive `$settings` store.
  - Plugin registry (`frontend/src/lib/plugins/registry.ts`): Implement `getSetting` and `onSettingChange` on `window.newtbook`.
  - Editor (`frontend/src/lib/components/Editor.svelte`): Dynamically bind font size, line wrapping, and line numbers to reactive settings.
