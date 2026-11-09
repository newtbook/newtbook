# Proposal

## Why

Technical notebooks often rely on diagrams and visual models to communicate architectures, data flows, and metrics alongside prose. Currently, Newtbook only renders standard code blocks and raw text. Adding pure client-side, offline-capable diagram engines (Mermaid, Graphviz DOT, Chart.js, and Excalidraw) enables users to create rich visual notes without violating Newtbook's strict offline-first, zero-external-CDN policy.

## What Changes

- Add client-side diagram rendering within the CodeMirror 6 live preview editor for:
  - **Mermaid** (` ```mermaid `) for flowcharts, sequence diagrams, state machines, ER diagrams, class diagrams, and git graphs.
  - **Graphviz** (` ```dot ` / ` ```graphviz `) for network topologies, algorithmic trees, and state machine graphs via WebAssembly.
  - **Chart.js** (` ```chart `) for bar, line, pie, and metric charts using clean YAML or JSON configuration.
  - **Excalidraw** (` ```excalidraw `) for hand-drawn sketchy diagrams, with an interactive whiteboard modal editor to sketch and save diagram JSON directly back into notes.
- Implement an interactive diagram container in live preview with:
  - Header actions: Diagram badge, Lightbox/Zoom view for wide diagrams, Copy SVG/PNG, and Edit Source.
  - Non-blocking syntax error fallback banner showing line-level diagnostics when diagram syntax is invalid.
  - Dynamic code-splitting (Vite lazy imports) so diagram engines are loaded only when rendered.
  - Automatic light/dark theme adaptation matching Newtbook's current theme.
- Add rich working examples for all diagram engines in the Showcase vault (`07 - Diagrams & Visualizations.md`) and cross-reference them in the showcase start guide.

## Capabilities

### New Capabilities
<!-- None -->

### Modified Capabilities
- `editor-workspace`: Add requirements for client-side diagram rendering widgets (Mermaid, Graphviz, Chart.js, Excalidraw), interactive diagram container header actions (lightbox zoom, copy, edit), theme synchronization, and non-blocking error handling.
- `example-notebook`: Add requirements for showcase demonstration of diagrams and visualizations covering Mermaid, Graphviz, Chart.js, and Excalidraw examples.

## Impact

- **Frontend Dependencies**: Adds `mermaid`, `@hpcc-js/wasm-graphviz` (or WASM-compatible equivalent), `chart.js`, `@excalidraw/excalidraw`, and `@excalidraw/utils`.
- **Editor Pipeline**: Extends `livePreview.ts` with custom diagram widgets and lazy-loaded rendering modules.
- **Showcase Content**: Adds `notebooks/Showcase/07 - Diagrams & Visualizations.md` and updates `notebooks/Showcase/00 - Start Here.md`.
- **Offline / Deployment**: All assets (including WASM binaries) are bundled locally by Vite and served through Rust Axum; no runtime network calls.
