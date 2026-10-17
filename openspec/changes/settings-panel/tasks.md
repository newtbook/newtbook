# Tasks

## 1. Backend Settings Schema, Models, and Evaluation

- [x] 1.1 Define setting schema structs (`SettingType`, `SettingScope`, `SettingDefinition`) and settings storage dictionaries in `src/config.rs`, verifying with unit tests
- [x] 1.2 Implement the core setting schema definitions (`editor_font_size`, `line_wrapping`, `vim_mode`, `git_auto_pull_interval`, `default_note`, `show_line_numbers`) in `src/config.rs` and verify default instantiation
- [x] 1.3 Extend `PluginManifest` in `src/plugin.rs` to parse declarative `"settings"` arrays from `manifest.json`, verifying with plugin manifest deserialization tests
- [x] 1.4 Implement the scoped settings resolution algorithm (`project_only`, `global_with_override`, `global_only`) in `src/config.rs` and verify with unit tests covering all 3 scope paths

## 2. Server API and WebSocket Live Broadcast

- [x] 2.1 Implement `GET /api/settings` in `src/server.rs` returning registered schemas, global settings, notebook overrides, and evaluated values for the active notebook, verifying with an API test
- [x] 2.2 Implement `PATCH /api/settings` in `src/server.rs` with input validation against schemas, persistent YAML write, and returning HTTP 200 with the evaluated setting, verifying with unit tests
- [x] 2.3 Wire setting updates in `src/server.rs` into the WebSocket broadcast channel with event kind `setting_changed`, verifying with a WebSocket integration test

## 3. Plugin Settings Integration and Sample Plugin

- [x] 3.1 Update sample plugin `config/plugins/youtube-embed/manifest.json` to declare sample settings (`default_width`, `autoplay`, `channel_tag`) with various scopes and data types
- [x] 3.2 Update `config/plugins/youtube-embed/client.js` to read evaluated `default_width` via the plugin runtime API and listen to live changes, verifying with automated plugin test

## 4. Frontend Settings Panel and Live Reactivity

- [x] 4.1 Create Svelte settings store (`frontend/src/lib/stores/settings.ts`) and API client methods in `frontend/src/lib/api.ts` to fetch and patch settings
- [x] 4.2 Expose `window.newtbook.getSetting` and `window.newtbook.onSettingChange` in `frontend/src/lib/plugins/registry.ts` backed by the reactive settings store
- [x] 4.3 Create `frontend/src/lib/components/SettingsModal.svelte` supporting Global view, Notebook Overrides view, typed inputs (number, boolean, string, select), and "Reset to Global" actions
- [x] 4.4 Add settings trigger button (gear icon) in `frontend/src/lib/components/Sidebar.svelte` and wire modal opening in `frontend/src/App.svelte`
- [x] 4.5 Bind editor styling (font size, line wrapping) in `frontend/src/lib/components/Editor.svelte` directly to `$settings.core` for live updates without page reload
- [x] 4.6 Verify live in the browser that updating settings immediately updates the editor appearance, updates plugin behavior, and persists to disk
