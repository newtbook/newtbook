# Settings Management Specification

## Purpose

Provides a unified configuration management capability for Newtbook that defines declarative setting schemas, evaluates scoped inheritance (global, notebook override, and project-only), persists settings, broadcasts live updates in real time, and renders a user-friendly settings panel.

## Requirements

### Requirement: Declarative Setting Schema Definition
The system SHALL support declarative setting schemas for both core Newtbook options and installed plugins. Each schema MUST declare a unique namespace, key, human-readable label, description, data type (`string`, `number`, `boolean`, `select`, or `string_list`), default value, and scope policy (`global_only`, `global_with_override`, or `project_only`).

#### Scenario: Core and plugin schema registration
- **WHEN** Newtbook initializes or discovers installed plugins
- **THEN** it validates and registers all setting schemas from core definitions and plugin manifests into the global schema registry.

### Requirement: Scoped Settings Resolution
The system SHALL evaluate setting values based on their declared scope policy when queried in the context of an active notebook.

#### Scenario: Resolving project_only setting
- **WHEN** querying a setting defined with scope `project_only` for a given notebook
- **THEN** the system returns the value configured in the notebook's `.newtbook/config.yaml`, or the schema default if unset in the notebook.

#### Scenario: Resolving global_with_override setting with active override
- **WHEN** querying a setting with scope `global_with_override` where the notebook defines an override in `.newtbook/config.yaml`
- **THEN** the system returns the notebook override value.

#### Scenario: Resolving global_with_override setting falling back to global
- **WHEN** querying a setting with scope `global_with_override` where the notebook has no override configured
- **THEN** the system returns the global value from the user's `config.yaml`, or the schema default if unset globally.

#### Scenario: Resolving global_only setting
- **WHEN** querying a setting defined with scope `global_only`
- **THEN** the system returns the global configuration value or schema default, ignoring any project-level configurations.

### Requirement: Settings REST Endpoints
The system SHALL expose HTTP endpoints to retrieve setting schemas, retrieve evaluated setting values for a notebook, and update configuration values.

#### Scenario: Fetching evaluated settings for active notebook
- **WHEN** a client sends `GET /api/settings?notebook_id=<id>`
- **THEN** the server returns a JSON response containing all registered schemas, current global values, notebook override values, and the evaluated value for each setting.

#### Scenario: Updating a global or notebook setting
- **WHEN** a client sends `PATCH /api/settings` with a target scope, namespace, key, and new value
- **THEN** the server validates the value against the schema, writes the update to the corresponding YAML configuration file on disk, and returns HTTP 200 with the evaluated setting.

### Requirement: Real-Time WebSocket Synchronization
The system SHALL broadcast setting changes over WebSocket when a setting is updated.

#### Scenario: Broadcasting setting changes to connected clients
- **WHEN** a global or notebook setting is modified via the API
- **THEN** the server immediately publishes a `setting_changed` WebSocket message containing the namespace, key, target scope, and evaluated value to all connected clients.

### Requirement: Frontend Settings Panel Interface
The system SHALL provide a settings panel in the web interface allowing users to view and edit global and notebook-scoped settings with clear inheritance indicators.

#### Scenario: Inspecting and modifying settings in the panel
- **WHEN** the user opens the settings panel
- **THEN** the UI displays setting categories, input controls corresponding to setting data types, and status badges indicating whether values are inherited from global or overridden locally.

#### Scenario: Resetting notebook override to global
- **WHEN** the user clicks "Reset to Global" on an overridden setting
- **THEN** the notebook override is removed from the notebook configuration and the setting immediately reverts to the global value.

### Requirement: Plugin Settings Access and Reactivity
The system SHALL provide a JavaScript runtime API on `window.newtbook` allowing plugins to synchronously or asynchronously read evaluated settings and listen for setting change events.

#### Scenario: Plugin reads evaluated setting
- **WHEN** a plugin script invokes `newtbook.getSetting(key, namespace)`
- **THEN** it receives the evaluated value according to the current active notebook context.

#### Scenario: Plugin reacts to live setting change
- **WHEN** a setting value changes and a plugin has subscribed via `newtbook.onSettingChange(key, callback)`
- **THEN** the callback is immediately invoked with the new evaluated value without requiring a page reload.
